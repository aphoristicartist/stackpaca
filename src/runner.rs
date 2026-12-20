//! Running provider CLIs: interactive passthrough and bounded, captured, non-interactive runs.
//! Captured output is untrusted provider data.
use serde::Serialize;
use std::{
    env,
    ffi::OsStr,
    io::Read,
    path::PathBuf,
    process::{Command, ExitCode, Stdio},
    thread,
    time::Duration,
};
use wait_timeout::ChildExt;

/// Maximum bytes kept from each of stdout and stderr.
pub const OUTPUT_LIMIT: usize = 1024 * 1024;

/// Find an executable on PATH.
pub fn which(program: &str) -> Option<PathBuf> {
    env::split_paths(&env::var_os("PATH").unwrap_or_default()).find_map(|dir| {
        let candidates = if cfg!(windows) {
            vec![
                dir.join(format!("{program}.exe")),
                dir.join(format!("{program}.cmd")),
                dir.join(program),
            ]
        } else {
            vec![dir.join(program)]
        };
        candidates.into_iter().find(|p| is_executable(p))
    })
}

fn is_executable(path: &std::path::Path) -> bool {
    if !path.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        path.metadata()
            .is_ok_and(|m| m.permissions().mode() & 0o111 != 0)
    }
    #[cfg(not(unix))]
    {
        true
    }
}

pub fn exit_code(code: Option<i32>) -> ExitCode {
    ExitCode::from(code.unwrap_or(1).clamp(0, 255) as u8)
}

/// Run with inherited stdio so prompts and browser logins work. No shell is involved.
pub fn interactive<S: AsRef<OsStr>>(
    program: &str,
    args: &[S],
    vars: &[(String, String)],
) -> Result<ExitCode, String> {
    let mut command = Command::new(program);
    command.args(args);
    crate::config::apply_env(&mut command, vars);
    let status = command
        .status()
        .map_err(|e| format!("Could not start {program}: {e}"))?;
    Ok(exit_code(status.code()))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RunStatus {
    Ok,
    Failed,
    Timeout,
    Unavailable,
}

impl RunStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            RunStatus::Ok => "ok",
            RunStatus::Failed => "failed",
            RunStatus::Timeout => "timeout",
            RunStatus::Unavailable => "unavailable",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Captured {
    pub status: RunStatus,
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub truncated: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

fn read_limited(mut reader: impl Read) -> (Vec<u8>, bool) {
    let mut kept = Vec::new();
    let mut truncated = false;
    let mut buffer = [0; 8192];
    while let Ok(n) = reader.read(&mut buffer) {
        if n == 0 {
            break;
        }
        let remaining = OUTPUT_LIMIT.saturating_sub(kept.len());
        kept.extend_from_slice(&buffer[..n.min(remaining)]);
        truncated |= n > remaining;
    }
    (kept, truncated)
}

/// Run without a terminal: stdin is closed, CI/NO_COLOR are set, and the whole process
/// group is killed on timeout, so prompts and stuck child processes cannot hang the caller.
pub fn capture<S: AsRef<OsStr>>(
    program: &str,
    args: &[S],
    vars: &[(String, String)],
    timeout: Duration,
) -> Captured {
    capture_in(program, args, vars, timeout, None)
}

pub fn capture_in<S: AsRef<OsStr>>(
    program: &str,
    args: &[S],
    vars: &[(String, String)],
    timeout: Duration,
    cwd: Option<&std::path::Path>,
) -> Captured {
    let mut result = Captured {
        status: RunStatus::Failed,
        exit_code: None,
        stdout: String::new(),
        stderr: String::new(),
        truncated: false,
        error: None,
    };
    let mut command = Command::new(program);
    if let Some(dir) = cwd {
        command.current_dir(dir);
    }
    // Exclude unrelated cloud credentials from captured subprocesses.
    for (key, _) in env::vars_os() {
        let Some(name) = key.to_str() else { continue };
        let names = [
            ("AWS_", "aws"),
            ("CLOUDFLARE_", "wrangler"),
            ("NEON_", "neon"),
            ("ANTHROPIC_", "ant"),
            ("HCLOUD_", "hcloud"),
            ("GITHUB_", "gh"),
            ("OPENAI_", "openai"),
            ("SUPABASE_", "supabase"),
        ];
        if names
            .iter()
            .any(|(prefix, bin)| name.starts_with(prefix) && program != *bin)
            && crate::config::looks_secret(name)
        {
            command.env_remove(name);
        }
    }
    command
        .args(args)
        .env("CI", "1")
        .env("NO_COLOR", "1")
        .env("TERM", "dumb")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    crate::config::apply_env(&mut command, vars);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(e) => {
            result.status = RunStatus::Unavailable;
            result.error = Some(format!("Cannot start {program}: {e}"));
            return result;
        }
    };
    let out = child.stdout.take().expect("piped stdout");
    let err = child.stderr.take().expect("piped stderr");
    let out_reader = thread::spawn(move || read_limited(out));
    let err_reader = thread::spawn(move || read_limited(err));
    let timed_out = match child.wait_timeout(timeout) {
        Ok(Some(status)) => {
            result.exit_code = status.code();
            false
        }
        Ok(None) => {
            terminate(&mut child);
            let _ = child.wait();
            true
        }
        Err(e) => {
            terminate(&mut child);
            let _ = child.wait();
            result.error = Some(format!("Process wait failed: {e}"));
            false
        }
    };
    let (out, out_truncated) = out_reader.join().unwrap_or_default();
    let (err, err_truncated) = err_reader.join().unwrap_or_default();
    result.truncated = out_truncated || err_truncated;
    result.stdout = String::from_utf8_lossy(&out).trim().to_owned();
    result.stderr = String::from_utf8_lossy(&err).trim().to_owned();
    if timed_out {
        result.status = RunStatus::Timeout;
        result.error = Some(format!("Exceeded {} seconds", timeout.as_secs()));
    } else if result.exit_code == Some(0) {
        result.status = RunStatus::Ok;
    }
    result
}

fn terminate(child: &mut std::process::Child) {
    #[cfg(unix)]
    {
        // SAFETY: the child was started as a process-group leader by `capture`.
        unsafe {
            libc::kill(-(child.id() as libc::pid_t), libc::SIGKILL);
        }
    }
    let _ = child.kill();
}

/// Open a URL in the default browser.
pub fn open_url(url: &str) -> Result<ExitCode, String> {
    #[cfg(target_os = "macos")]
    let program = "open";
    #[cfg(target_os = "windows")]
    let program = "explorer";
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    let program = "xdg-open";
    let status = Command::new(program)
        .arg(url)
        .status()
        .map_err(|e| format!("Could not open browser: {e}"))?;
    Ok(exit_code(status.code()))
}

/// First non-empty line, trimmed to `max` characters, for compact diagnostics.
pub fn first_line(text: &str, max: usize) -> String {
    let line = text
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("");
    if line.chars().count() > max {
        format!("{}…", line.chars().take(max).collect::<String>())
    } else {
        line.to_string()
    }
}
