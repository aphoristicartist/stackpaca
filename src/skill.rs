//! The installer and the CLI guide use the same versioned files.
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
};
const DOCUMENT: &str = include_str!("../skills/stackpaca/SKILL.md");
const METADATA: &str = include_str!("../skills/stackpaca/agents/openai.yaml");

macro_rules! guides {
    ($($name:literal),+) => { &[$(($name, include_str!(concat!("../skills/stackpaca/references/", $name, ".md")))),+] };
}
const GUIDES: &[(&str, &str)] = guides!(
    "setup",
    "compose",
    "deploy",
    "extensions",
    "planning",
    "operations"
);

pub fn topics() -> Vec<&'static str> {
    GUIDES.iter().map(|(name, _)| *name).collect()
}

pub fn guide(topic: Option<&str>) -> Result<Value, String> {
    let body = match topic {
        None => DOCUMENT,
        Some(t) => {
            GUIDES
                .iter()
                .find(|g| g.0 == t)
                .ok_or_else(|| format!("Unknown topic. Choose {}.", topics().join(", ")))?
                .1
        }
    };
    Ok(
        json!({"schema_version":1,"topic":topic.unwrap_or("index"),"topics":topics(),"markdown":body}),
    )
}

pub fn home(var: &str, default: &str) -> Result<PathBuf, String> {
    env::var_os(var)
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .or_else(|| dirs::home_dir().map(|p| p.join(default)))
        .ok_or_else(|| format!("Set {var} first"))
}
pub fn root(claude: bool) -> Result<PathBuf, String> {
    if claude {
        return Ok(home("CLAUDE_CONFIG_DIR", ".claude")?.join("skills/stackpaca"));
    }
    let legacy = home("CODEX_HOME", ".codex")?.join("skills/stackpaca");
    if legacy.exists() || env::var_os("CODEX_HOME").is_some_and(|p| !p.is_empty()) {
        Ok(legacy)
    } else {
        Ok(dirs::home_dir()
            .ok_or("Set CODEX_HOME")?
            .join(".agents/skills/stackpaca"))
    }
}
pub fn show_or_install(install: bool, force: bool) -> Result<(), String> {
    if !install {
        print!("{DOCUMENT}");
        return Ok(());
    }
    let path = root(false)?;
    install_at(&path, false, force)?;
    println!(
        "Installed Stackpaca {} at {}",
        env!("CARGO_PKG_VERSION"),
        path.display()
    );
    Ok(())
}

fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
pub fn install_at(root: &Path, dry: bool, force: bool) -> Result<&'static str, String> {
    let files = [
        ("SKILL.md".into(), DOCUMENT),
        ("agents/openai.yaml".into(), METADATA),
    ]
    .into_iter()
    .chain(
        GUIDES
            .iter()
            .map(|(topic, text)| (format!("references/{topic}.md"), *text)),
    )
    .collect::<Vec<_>>();
    for dir in [
        root.parent().ok_or("No skill directory")?,
        root,
        &root.join("agents"),
        &root.join("references"),
    ] {
        if dir.is_symlink() {
            return Err("Refusing to install through a symlink in the skill directory".into());
        }
    }
    let manifest = root.join(".stackpaca.json");
    if manifest.is_symlink() {
        return Err("Refusing to overwrite a linked skill manifest".into());
    }
    let old = if manifest.exists() {
        serde_json::from_slice(&fs::read(&manifest).map_err(|e| e.to_string())?)
            .map_err(|_| "Cannot read skill manifest")?
    } else {
        // Without a Stackpaca manifest, differing files belong to the user.
        json!({})
    };
    let mut next = json!({});
    let mut changed = vec![];
    for (name, body) in &files {
        let dest = root.join(name);
        if dest.is_symlink() {
            return Err("Refusing to overwrite a linked skill file".into());
        }
        next[name] = json!(hash(body.as_bytes()));
        let exists = dest.try_exists().map_err(|e| e.to_string())?;
        if exists {
            let bytes = fs::read(&dest).map_err(|e| e.to_string())?;
            if bytes == body.as_bytes() {
                continue;
            }
            if !force && old[name] != hash(&bytes) {
                return Err(format!(
                    "Existing {} differs. Back up local edits before replacing it.",
                    dest.display()
                ));
            }
        }
        changed.push((dest, *body, exists));
    }
    if changed.is_empty() && old == next {
        return Ok("current");
    }
    if dry {
        return Ok("would_install");
    }
    for dir in ["agents", "references"] {
        fs::create_dir_all(root.join(dir)).map_err(|e| e.to_string())?;
    }
    for (path, body, exists) in changed {
        write(&path, body, exists)?;
    }
    write(&manifest, &next.to_string(), manifest.exists())?;
    Ok("installed")
}

fn write(path: &Path, body: &str, replace: bool) -> Result<(), String> {
    let mut temp = tempfile::NamedTempFile::new_in(path.parent().ok_or("No skill directory")?)
        .map_err(|e| e.to_string())?;
    temp.write_all(body.as_bytes())
        .and_then(|_| temp.as_file().sync_all())
        .map_err(|e| e.to_string())?;
    if replace {
        temp.persist(path)
    } else {
        temp.persist_noclobber(path)
    }
    .map_err(|e| e.to_string())?;
    Ok(())
}
