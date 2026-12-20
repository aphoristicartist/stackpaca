//! End-to-end tests of the stackpaca binary with temporary config and fake provider CLIs.
//! Nothing here contacts a cloud provider or the real Claude API.
use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    path::Path,
    process::{Command, Stdio},
    sync::{Arc, Mutex},
    thread,
};
use tempfile::TempDir;

fn bin() -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_stackpaca"));
    // Never inherit the operator's approval, credentials or configuration.
    cmd.env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default());
    cmd
}

fn run(dir: &TempDir, args: &[&str]) -> std::process::Output {
    bin()
        .env("STACKPACA_CONFIG", dir.path().join("config.toml"))
        .args(args)
        .output()
        .unwrap()
}

/// Run with PATH limited to the temp dir, so only fake CLIs are found.
fn run_isolated(dir: &TempDir, args: &[&str]) -> std::process::Output {
    bin()
        .env("STACKPACA_CONFIG", dir.path().join("config.toml"))
        .env("PATH", dir.path())
        .env("STACKPACA_TEST_ARGS", dir.path().join("args.txt"))
        .args(args)
        .output()
        .unwrap()
}

fn stdout(output: &std::process::Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn json_out(output: &std::process::Output) -> Value {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|e| {
        panic!(
            "invalid JSON ({e}): {}\nstderr: {}",
            stdout(output),
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

#[cfg(unix)]
fn fake(dir: &Path, name: &str, script: &str) {
    use std::os::unix::fs::PermissionsExt;
    let path = dir.join(name);
    fs::write(&path, format!("#!/bin/sh\n{script}\n")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn cli_identity_and_machine_errors_support_automated_callers() {
    let d = TempDir::new().unwrap();
    assert_eq!(
        stdout(&run_isolated(&d, &["--version"])).trim(),
        concat!("stackpaca ", env!("CARGO_PKG_VERSION"))
    );
    assert!(stdout(&run_isolated(&d, &[])).contains("Stackpaca"));
    for args in [
        &["plan", "--json"][..],
        &["systems", "plan", "--load", "invalid-input", "--json"],
        &["deploy", "--json"],
        &["start", "web", "--bad-option", "--json"],
    ] {
        let output = run_isolated(&d, args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        let reply = json_out(&output);
        assert_eq!(reply["error"]["code"], "invalid_arguments");
        assert!(
            reply["error"]["message"]
                .as_str()
                .unwrap()
                .contains("--help")
        );
        assert!(output.stderr.is_empty());
        assert!(!stdout(&output).contains("invalid-input"));
    }
    assert!(stdout(&run_isolated(&d, &["deploy", "--json", "--help"])).contains("Usage:"));
    assert!(!run_isolated(&d, &["deploy"]).stderr.is_empty());
}

#[test]
fn config_override_precedence_preserves_existing_accounts() {
    let d = TempDir::new().unwrap();
    let old = d.path().join("freecloud/config.toml");
    let new = d.path().join("stackpaca/config.toml");
    let accounts = |prefer_new: bool| {
        let mut cmd = bin();
        cmd.env("FREECLOUD_CONFIG", &old);
        if prefer_new {
            cmd.env("STACKPACA_CONFIG", &new);
        }
        json_out(&cmd.args(["account", "list", "--json"]).output().unwrap())
    };
    assert!(
        bin()
            .env("FREECLOUD_CONFIG", &old)
            .args(["account", "set", "neon", "have"])
            .status()
            .unwrap()
            .success()
    );
    assert_eq!(accounts(false)["accounts"][0]["provider"], "neon");
    assert!(
        old.parent()
            .unwrap()
            .join(".freecloud-config.lock")
            .exists()
    );
    assert_eq!(accounts(true)["accounts"], json!([]));
    assert!(!new.exists());
}

#[test]
fn recurring_directory_filters_match_the_public_catalog() {
    let d = TempDir::new().unwrap();
    let list = |args: &[&str]| {
        let mut input = vec!["providers", "--json"];
        input.extend(args);
        let out = run_isolated(&d, &input);
        assert!(out.status.success());
        json_out(&out)["providers"].as_array().unwrap().clone()
    };
    let all = list(&[]);
    let free = |p: &&Value| {
        matches!(
            p["offer"].as_str(),
            Some("always-free" | "monthly-free" | "free-plan")
        )
    };
    let expected = all
        .iter()
        .filter(free)
        .filter(|p| p["card_required"] == false)
        .cloned()
        .collect::<Vec<_>>();
    assert!(!expected.is_empty());
    assert_eq!(list(&["--free", "--no-card"]), expected);
    let expected = expected
        .into_iter()
        .filter(|p| {
            p["confidence"] == "verified"
                && (p["id"] == "cloudflare" || p["parent"] == "cloudflare")
        })
        .collect::<Vec<_>>();
    assert!(expected.len() > 1);
    assert_eq!(
        list(&[
            "--free",
            "--no-card",
            "--verified",
            "--provider",
            "cloudflare"
        ]),
        expected
    );
    assert!(
        !run_isolated(
            &d,
            &["providers", "--provider", "not-a-real-cloud", "--json"]
        )
        .status
        .success()
    );
}

#[test]
fn signup_and_account_states_persist() {
    let dir = TempDir::new().unwrap();
    let list = stdout(&run(&dir, &["signup"]));
    assert!(list.contains("neon"));
    assert!(list.contains("https://console.neon.tech/signup"));
    // Local tools are not accounts.
    assert!(!list.contains("https://docs.skypilot.ai/en/latest/getting-started/installation.html"));
    assert!(
        run(&dir, &["account", "set", "neon", "have"])
            .status
            .success()
    );
    assert!(!stdout(&run(&dir, &["signup"])).contains("https://console.neon.tech/signup"));
    assert!(stdout(&run(&dir, &["signup", "--all"])).contains("https://console.neon.tech/signup"));
    assert!(
        run(&dir, &["account", "set", "neon", "need"])
            .status
            .success()
    );
    assert!(stdout(&run(&dir, &["signup"])).contains("https://console.neon.tech/signup"));
    let accounts = json_out(&run(&dir, &["account", "list", "--json"]));
    assert!(
        accounts["accounts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a["provider"] == "neon" && a["state"] == "need")
    );
}

#[test]
fn invalid_config_is_not_overwritten() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("config.toml");
    fs::write(&path, "not [valid").unwrap();
    let output = run(&dir, &["account", "set", "neon", "have"]);
    assert!(!output.status.success());
    assert_eq!(fs::read_to_string(path).unwrap(), "not [valid");
}

#[test]
fn estimate_and_invalid_operations_have_correct_exit_codes() {
    let dir = TempDir::new().unwrap();
    let ok = run(
        &dir,
        &[
            "estimate", "--rate", "0.50", "--hours", "20", "--extras", "5",
        ],
    );
    assert!(ok.status.success());
    assert!(stdout(&ok).contains("$15.00"));
    let over = run(&dir, &["estimate", "--rate", "10", "--hours", "11"]);
    assert_eq!(over.status.code(), Some(2));
    assert!(
        !run(&dir, &["estimate", "--rate", "NaN", "--hours", "1"])
            .status
            .success()
    );
    assert!(!run(&dir, &["signup", "--open"]).status.success());
    assert!(!run(&dir, &["signup", "no-such-provider"]).status.success());
    assert!(
        !run(&dir, &["exec", "colab", "--", "status"])
            .status
            .success()
    );
    assert!(
        !run(&dir, &["providers", "--category", "nope"])
            .status
            .success()
    );
    assert!(!run(&dir, &["no-such-provider", "--", "x"]).status.success());
}

#[test]
fn ranked_pages_cover_every_recurring_offer_once_and_match_the_cli() {
    let d = TempDir::new().unwrap();
    let directory = json_out(&run_isolated(&d, &["providers", "--free", "--json"]));
    let mut expected = directory["providers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["id"].as_str().unwrap())
        .collect::<Vec<_>>();
    expected.sort_unstable();
    let mut seen = Vec::new();
    let mut offset = 0;
    loop {
        let page = json_out(&run_isolated(
            &d,
            &[
                "find",
                "--free",
                "--limit",
                "80",
                "--offset",
                &offset.to_string(),
                "--json",
            ],
        ));
        let reply = mcp_session(
            &d,
            &["--catalog-only"],
            &[tool_call(
                1,
                "search_providers",
                json!({"free_only":true,"limit":80,"offset":offset}),
            )],
        );
        assert_eq!(reply[0]["result"]["structuredContent"], page);
        assert_eq!(page["total"], expected.len());
        for p in page["results"].as_array().unwrap() {
            seen.push(p["id"].as_str().unwrap().to_owned());
        }
        let Some(next) = page["next_offset"].as_u64() else {
            break;
        };
        assert_eq!(next, offset + 80);
        assert!(next < expected.len() as u64);
        offset = next;
    }
    seen.sort_unstable();
    assert_eq!(seen, expected);
    let past = json_out(&run_isolated(
        &d,
        &["find", "--free", "--offset", "100000", "--json"],
    ));
    assert_eq!(past["count"], 0);
    assert!(past["next_offset"].is_null());
}

#[test]
fn catalog_lists_filters_and_ranks_providers() {
    let dir = TempDir::new().unwrap();
    let all = json_out(&run(&dir, &["providers", "--json"]));
    let count = all["count"].as_u64().unwrap();
    assert!(count >= 50, "{count}");
    let gpu = json_out(&run(&dir, &["providers", "--category", "gpu", "--json"]));
    let gpu_list = gpu["providers"].as_array().unwrap();
    assert!(!gpu_list.is_empty());
    assert!(
        gpu_list
            .iter()
            .all(|p| p["categories"].as_array().unwrap().contains(&json!("gpu")))
    );
    let free = json_out(&run(&dir, &["providers", "--free", "--json"]));
    assert!(free["providers"].as_array().unwrap().iter().all(|p| {
        ["always-free", "monthly-free", "free-plan", "local-tool"]
            .contains(&p["offer"].as_str().unwrap())
    }));
    let found = json_out(&run(&dir, &["find", "free", "postgres", "--json"]));
    let first = &found["results"][0];
    assert!(
        first["categories"]
            .as_array()
            .unwrap()
            .contains(&json!("postgres")),
        "{first}"
    );
    let text = stdout(&run(&dir, &["find", "gpu", "notebook"]));
    assert!(text.contains("kaggle") || text.contains("colab"), "{text}");
    let categories = json_out(&run(&dir, &["categories", "--json"]));
    assert!(
        categories["categories"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["category"] == "gpu" && c["providers"].as_u64().unwrap() > 0)
    );
}

#[test]
fn info_shows_details_and_setup_steps() {
    let dir = TempDir::new().unwrap();
    let details = json_out(&run(&dir, &["info", "hetzner", "--json"]));
    assert_eq!(details["id"], "hetzner");
    assert_eq!(details["cli"]["bin"], "hcloud");
    assert_eq!(details["setup"]["login"][0], "hcloud");
    // CLI names resolve to their provider.
    let by_bin = json_out(&run(&dir, &["info", "wrangler", "--json"]));
    assert_eq!(by_bin["id"], "cloudflare");
    let text = stdout(&run(&dir, &["info", "neon"]));
    assert!(
        text.contains("Signup:") && text.contains("Login:"),
        "{text}"
    );
}

#[test]
fn user_provider_files_extend_the_catalog() {
    let dir = TempDir::new().unwrap();
    let extra = dir.path().join("providers.d");
    fs::create_dir_all(&extra).unwrap();
    fs::write(
        extra.join("mine.toml"),
        r#"[[provider]]
id = "my-homelab"
name = "My homelab"
categories = ["vps", "gpu"]
offer = "always-free"
free_tier = ["RTX 3090 under my desk"]
signup = "https://example.com/"

[provider.cli]
bin = "homelabctl"
"#,
    )
    .unwrap();
    let found = json_out(&run(&dir, &["find", "homelab", "--json"]));
    assert_eq!(found["results"][0]["id"], "my-homelab");
    #[cfg(unix)]
    {
        fake(
            dir.path(),
            "homelabctl",
            r#"echo invoked > "$PATH/invoked""#,
        );
        let invoke = |key| {
            bin()
                .env(key, "1")
                .env("STACKPACA_CONFIG", dir.path().join("config.toml"))
                .env("PATH", dir.path())
                .args(["my-homelab", "--", "list"])
                .output()
                .unwrap()
        };
        assert!(!invoke("FREECLOUD_TRUST_EXTENSIONS").status.success());
        assert!(!dir.path().join("invoked").exists());
        assert!(invoke("STACKPACA_TRUST_EXTENSIONS").status.success());
        assert!(dir.path().join("invoked").exists());
    }
    fs::write(extra.join("bad.toml"), "[[provider]]\nid = \"BAD ID\"\n").unwrap();
    assert!(!run(&dir, &["providers"]).status.success());
}

#[cfg(unix)]
#[test]
fn passthrough_preserves_arguments_and_exit_code() {
    let dir = TempDir::new().unwrap();
    fake(
        dir.path(),
        "kaggle",
        "printf '%s\\n' \"$@\" > \"$STACKPACA_TEST_ARGS\"\nexit 23",
    );
    let args_file = dir.path().join("args.txt");
    let output = run_isolated(
        &dir,
        &["kaggle", "--", "spaces here", "$(touch should-not-exist)"],
    );
    assert_eq!(output.status.code(), Some(23));
    assert_eq!(
        fs::read_to_string(&args_file).unwrap(),
        "spaces here\n$(touch should-not-exist)\n"
    );
    assert!(!dir.path().join("should-not-exist").exists());
    assert_eq!(
        run_isolated(&dir, &["inspect", "kaggle-quota"])
            .status
            .code(),
        Some(23)
    );
    assert_eq!(fs::read_to_string(&args_file).unwrap(), "quota\n");
    // `exec` and the provider's CLI name work too, and `--` is optional.
    assert_eq!(
        run_isolated(&dir, &["exec", "kaggle", "--", "a"])
            .status
            .code(),
        Some(23)
    );
    assert_eq!(fs::read_to_string(&args_file).unwrap(), "a\n");
    fake(
        dir.path(),
        "hcloud",
        "printf '%s\\n' \"$@\" > \"$STACKPACA_TEST_ARGS\"",
    );
    assert!(
        run_isolated(&dir, &["hetzner", "server", "list"])
            .status
            .success()
    );
    assert_eq!(fs::read_to_string(&args_file).unwrap(), "server\nlist\n");
}

#[cfg(unix)]
#[test]
fn inventory_reports_json_resources_and_partial_failures() {
    let dir = TempDir::new().unwrap();
    fake(
        dir.path(),
        "neon",
        "case \"$1\" in orgs) printf '[{\"id\":\"org1\"}]' ;; projects) printf '[{\"name\":\"project1\"}]' ;; esac",
    );
    let output = run_isolated(
        &dir,
        &[
            "inventory",
            "--provider",
            "neon",
            "--provider",
            "oracle",
            "--json",
        ],
    );
    assert_eq!(output.status.code(), Some(2));
    let report = json_out(&output);
    assert_eq!(report["complete"], false);
    let results = report["results"].as_array().unwrap();
    assert!(
        results
            .iter()
            .any(|e| e["resource"] == "projects:org1" && e["data"][0]["name"] == "project1")
    );
    assert!(
        results
            .iter()
            .any(|e| e["provider"] == "oracle" && e["status"] == "unavailable")
    );
    assert!(
        !run_isolated(&dir, &["inventory", "--provider", "colab"])
            .status
            .success()
    );
}

#[cfg(unix)]
#[test]
fn inventory_does_not_treat_interactive_prompt_as_success() {
    let dir = TempDir::new().unwrap();
    fake(dir.path(), "neon", "printf 'Select organization:'\nexit 0");
    let output = run_isolated(&dir, &["inventory", "--provider", "neon", "--json"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(json_out(&output)["results"][0]["status"], "failed");
}

#[cfg(unix)]
#[test]
fn inventory_timeout_stops_child_process_group() {
    use std::time::{Duration, Instant};
    let dir = TempDir::new().unwrap();
    fake(dir.path(), "neon", "/bin/sleep 15 &\nwait");
    let start = Instant::now();
    let output = run_isolated(
        &dir,
        &[
            "inventory",
            "--provider",
            "neon",
            "--timeout",
            "1",
            "--json",
        ],
    );
    assert!(start.elapsed() < Duration::from_secs(8));
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(json_out(&output)["results"][0]["status"], "timeout");
}

#[cfg(unix)]
#[test]
fn scoped_inventory_keeps_old_compartment_settings_and_prefers_new_ones() {
    let dir = TempDir::new().unwrap();
    let config = dir.path().join("config.toml");
    fs::write(
        &config,
        "[env.oracle]\nFREECLOUD_OCI_COMPARTMENT_ID='ocid1.compartment.config'\n",
    )
    .unwrap();
    fake(dir.path(), "oci", r#"printf '{"scope":"%s"}' "$5""#);
    let scope = |env: &[(&str, &str)]| {
        let out = bin()
            .env("PATH", dir.path())
            .env("STACKPACA_CONFIG", &config)
            .envs(env.iter().copied())
            .args(["inventory", "--provider", "oracle-compute", "--json"])
            .output()
            .unwrap();
        json_out(&out)["results"][0]["data"]["scope"].clone()
    };
    assert_eq!(scope(&[]), "ocid1.compartment.config");
    let legacy = ("FREECLOUD_OCI_COMPARTMENT_ID", "ocid1.compartment.legacy");
    let current = ("STACKPACA_OCI_COMPARTMENT_ID", "ocid1.compartment.current");
    assert_eq!(scope(&[legacy]), legacy.1);
    assert_eq!(scope(&[legacy, current]), current.1);
}

#[cfg(unix)]
#[test]
fn oracle_connection_passes_profile_and_auth_without_secrets() {
    let dir = TempDir::new().unwrap();
    let config = dir.path().join("config.toml");
    assert!(
        run(
            &dir,
            &[
                "connect",
                "oracle",
                "--profile",
                "TEST",
                "--auth",
                "security-token",
                "--region",
                "us-ashburn-1"
            ]
        )
        .status
        .success()
    );
    fake(
        dir.path(),
        "oci",
        "printf '{\"profile\":\"%s\",\"auth\":\"%s\",\"region\":\"%s\"}' \"$OCI_CLI_PROFILE\" \"$OCI_CLI_AUTH\" \"$OCI_CLI_REGION\"",
    );
    let output = bin()
        .env("STACKPACA_CONFIG", &config)
        .env("PATH", dir.path())
        .env_remove("OCI_CLI_PROFILE")
        .env_remove("OCI_CLI_AUTH")
        .env_remove("OCI_CLI_REGION")
        .args(["inventory", "--provider", "oracle", "--json"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let data = &json_out(&output)["results"][0]["data"];
    assert_eq!(data["profile"], "TEST");
    assert_eq!(data["auth"], "security_token");
    assert_eq!(data["region"], "us-ashburn-1");
    let text = fs::read_to_string(config).unwrap();
    assert!(!text.contains("key_file"));
    assert!(!text.contains("security_token_file"));
}

#[cfg(unix)]
#[test]
fn connect_saves_non_secret_settings_for_any_provider() {
    let dir = TempDir::new().unwrap();
    assert!(
        run(
            &dir,
            &["connect", "hetzner", "--set", "HCLOUD_CONTEXT=research"]
        )
        .status
        .success()
    );
    // Credentials are refused.
    let refused = run(&dir, &["connect", "hetzner", "--set", "HCLOUD_TOKEN=abc"]);
    assert!(!refused.status.success());
    assert!(
        !fs::read_to_string(dir.path().join("config.toml"))
            .unwrap()
            .contains("abc")
    );
    fake(
        dir.path(),
        "hcloud",
        "printf '%s' \"$HCLOUD_CONTEXT\" > \"$STACKPACA_TEST_ARGS\"",
    );
    assert!(
        run_isolated(&dir, &["hetzner", "--", "server", "list"])
            .status
            .success()
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("args.txt")).unwrap(),
        "research"
    );
    assert!(
        run(&dir, &["connect", "hetzner", "--unset", "HCLOUD_CONTEXT"])
            .status
            .success()
    );
    assert!(
        !fs::read_to_string(dir.path().join("config.toml"))
            .unwrap()
            .contains("research")
    );
}

#[cfg(unix)]
#[test]
fn provider_inventory_uses_read_only_commands() {
    let dir = TempDir::new().unwrap();
    let cases = [
        ("b2", "b2", "bucket list --json"),
        ("thunder", "tnr", "status --no-wait --json"),
        ("vast", "vastai", "show instances --raw"),
        ("runpod", "runpodctl", "pod list --all --output json"),
        ("hetzner", "hcloud", "server list --output json"),
        ("freestyle", "freestyle", "vm list"),
        ("vercel-sandbox", "vercel", "sandbox list"),
        ("tensorlake", "tl", "sbx ls"),
        ("browserbase", "browse", "cloud projects list"),
        ("ably", "ably", "apps list --json"),
        ("contentful", "contentful", "space list"),
        ("sanity", "sanity", "projects list"),
        ("livekit", "lk", "agent list --json"),
    ];
    for (provider, program, expected) in cases {
        fake(
            dir.path(),
            program,
            "printf '%s' \"$*\" > \"$STACKPACA_TEST_ARGS\"\nprintf '[]'",
        );
        let output = run_isolated(&dir, &["inventory", "--provider", provider, "--json"]);
        assert!(output.status.success(), "{provider}");
        assert_eq!(
            fs::read_to_string(dir.path().join("args.txt")).unwrap(),
            expected
        );
        assert_eq!(json_out(&output)["results"][0]["provider"], provider);
    }
}

#[cfg(unix)]
#[test]
fn status_checks_logins_and_records_working_accounts() {
    let dir = TempDir::new().unwrap();
    fake(dir.path(), "hcloud", "printf '[]'");
    fake(
        dir.path(),
        "wrangler",
        "echo 'You are not authenticated. Please run wrangler login.'",
    );
    fake(dir.path(), "gh", "echo 'not logged in' >&2\nexit 1");
    let output = run_isolated(
        &dir,
        &[
            "status",
            "--provider",
            "hetzner",
            "--provider",
            "cloudflare",
            "--provider",
            "github",
            "--json",
            "--record",
        ],
    );
    assert!(output.status.success());
    let report = json_out(&output);
    let by_id = |id: &str| {
        report["results"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["provider"] == id)
            .cloned()
            .unwrap()
    };
    assert_eq!(by_id("hetzner")["auth"], "ok");
    assert_eq!(by_id("cloudflare")["auth"], "failed");
    assert_eq!(by_id("github")["auth"], "failed");
    assert_eq!(report["recorded"], json!(["hetzner"]));
    let config = fs::read_to_string(dir.path().join("config.toml")).unwrap();
    assert!(config.contains("hetzner = \"have\""));
    assert!(!config.contains("cloudflare"));
    // Default selection: recorded accounts and installed CLIs only.
    let default = json_out(&run_isolated(&dir, &["status", "--json"]));
    let ids: Vec<&str> = default["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["provider"].as_str().unwrap())
        .collect();
    assert!(
        ids.contains(&"hetzner") && ids.contains(&"github"),
        "{ids:?}"
    );
    assert!(!ids.contains(&"kaggle"), "{ids:?}");
}

#[test]
fn setup_prints_a_plan_without_running_anything() {
    let dir = TempDir::new().unwrap();
    let plan = json_out(&run_isolated(&dir, &["setup", "neon", "--json"]));
    assert_eq!(plan["provider"], "neon");
    assert_eq!(plan["installed"], false);
    assert_eq!(plan["login"], json!(["neon", "login"]));
    assert!(!plan["install_options"].as_array().unwrap().is_empty());
}

/// Drive `stackpaca mcp` over stdio and collect one response per request id.
fn mcp_session(dir: &TempDir, extra: &[&str], requests: &[Value]) -> Vec<Value> {
    mcp_process(bin(), dir, extra, requests)
}

fn tool_call(id: usize, name: &str, arguments: Value) -> Value {
    json!({"jsonrpc":"2.0","id":id,"method":"tools/call","params":{"name":name,"arguments":arguments}})
}

#[test]
fn every_provider_has_consistent_offline_discovery_across_cli_and_mcp() {
    let d = TempDir::new().unwrap();
    let listed = json_out(&run_isolated(&d, &["providers", "--json"]));
    let providers = listed["providers"].as_array().unwrap();
    assert!(!providers.is_empty());
    for batch in providers.chunks(50) {
        let mut calls = Vec::new();
        for provider in batch {
            let id = provider["id"].as_str().unwrap();
            for tool in [
                "get_provider",
                "setup_steps",
                "get_usage",
                "get_capabilities",
            ] {
                calls.push(tool_call(calls.len(), tool, json!({"provider":id})));
            }
            calls.push(tool_call(
                calls.len(),
                "start_goal",
                json!({"goal":format!("provider/{id}")}),
            ));
        }
        let replies = mcp_session(&d, &["--read-only"], &calls);
        assert_eq!(replies.len(), calls.len() + 1);
        for (call, reply) in calls.iter().zip(&replies) {
            assert_eq!(reply["id"], call["id"]);
            assert_eq!(reply["result"]["isError"], false, "{call} {reply}");
        }
        for (p, results) in batch.iter().zip(replies.as_chunks::<5>().0) {
            let [details, setup, usage, capabilities, start] =
                std::array::from_fn(|i| &results[i]["result"]["structuredContent"]);
            assert_eq!(details["id"], p["id"]);
            assert_eq!(details["setup"], *setup);
            assert_eq!(usage["provider"], p["id"]);
            assert_eq!(usage["source"], "catalog");
            assert_eq!(usage["limits"], capabilities["meters"]);
            assert_eq!(capabilities["provider"], p["id"]);
            assert_eq!(start["providers"][0]["provider"], p["id"]);
            assert_eq!(start["can_apply"], false);
            assert_eq!(start["access_verified"], false);
        }
    }
    assert!(!d.path().join("config.toml").exists());
}

#[test]
fn mcp_rejects_invalid_lists_and_ambiguous_workloads() {
    let d = TempDir::new().unwrap();
    let replies = mcp_session(
        &d,
        &["--catalog-only"],
        &[
            tool_call(1, "plan_systems", json!({"systems":[]})),
            tool_call(
                2,
                "compare_systems",
                json!({"systems":["webhook","webhook"]}),
            ),
            tool_call(
                3,
                "plan_systems",
                json!({"systems":["a","b","c","d","e","f","g","h","i"]}),
            ),
            tool_call(
                4,
                "plan_workload",
                json!({"components":[{"category":"postgres","provider":"neon","demand":{"storage_mb":5}}]}),
            ),
            tool_call(5, "plan_workload", json!({"components":[{"demand":{}}]})),
            tool_call(6, "plan_workload", json!({"components":[]})),
        ],
    );
    assert_eq!(replies.len(), 7);
    for reply in &replies[..6] {
        assert_eq!(reply["result"]["isError"], true, "{reply}");
        assert_eq!(
            reply["result"]["structuredContent"]["error"]["code"],
            "tool_error"
        );
    }
}

fn mcp_process(mut cmd: Command, dir: &TempDir, extra: &[&str], requests: &[Value]) -> Vec<Value> {
    let mut child = cmd
        .env("STACKPACA_CONFIG", dir.path().join("config.toml"))
        .env("STACKPACA_TEST_ARGS", dir.path().join("args.txt"))
        .env("PATH", dir.path())
        .arg("mcp")
        .args(extra)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    // Read concurrently so long discovery sessions cannot fill either pipe.
    let lines = thread::scope(|s| {
        let mut stdin = child.stdin.take().unwrap();
        s.spawn(move || {
            for r in requests {
                writeln!(stdin, "{r}").unwrap();
            }
            writeln!(stdin, "not json").unwrap();
        });
        BufReader::new(child.stdout.take().unwrap())
            .lines()
            .map(|l| serde_json::from_str(&l.unwrap()).unwrap())
            .collect()
    });
    assert!(child.wait().unwrap().success());
    lines
}

#[test]
fn mcp_server_speaks_json_rpc_and_exposes_tools() {
    let dir = TempDir::new().unwrap();
    let replies = mcp_session(
        &dir,
        &[],
        &[
            json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "test", "version": "1"}}}),
            json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
            json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}),
            json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": "search_providers", "arguments": {"query": "postgres", "free_only": true, "limit": 3}}}),
            json!({"jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": {"name": "get_provider", "arguments": {"provider": "no-such"}}}),
            json!({"jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": {"name": "estimate_cost", "arguments": {"rate_per_hour": 0.5, "hours": 10}}}),
            json!({"jsonrpc": "2.0", "id": 6, "method": "unknown/method"}),
            json!({"jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": {"name": "run_provider_cli", "arguments": {"provider": "neon", "args": ["me"]}}}),
        ],
    );
    // The notification gets no reply; the bad line gets a parse error.
    assert_eq!(replies.len(), 8);
    assert_eq!(replies[0]["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(replies[0]["result"]["serverInfo"]["name"], "stackpaca");
    assert_eq!(replies[0]["result"]["serverInfo"]["title"], "Stackpaca");
    let tools = replies[1]["result"]["tools"].as_array().unwrap();
    let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    for expected in [
        "search_providers",
        "check_auth",
        "get_inventory",
        "run_provider_cli",
    ] {
        assert!(names.contains(&expected), "{names:?}");
    }
    let exec = tools
        .iter()
        .find(|t| t["name"] == "run_provider_cli")
        .unwrap();
    assert_eq!(exec["annotations"]["destructiveHint"], true);
    let search = &replies[2]["result"];
    assert_eq!(search["isError"], false);
    assert!(search["structuredContent"]["count"].as_u64().unwrap() >= 1);
    assert_eq!(replies[3]["result"]["isError"], true);
    assert_eq!(replies[4]["result"]["structuredContent"]["total"], 5.0);
    assert_eq!(replies[5]["error"]["code"], -32601);
    // neon is not installed in the isolated PATH: a tool error, not a crash.
    assert_eq!(replies[6]["result"]["isError"], true);
    assert_eq!(replies[7]["error"]["code"], -32700);
}

#[test]
fn mcp_guidance_matches_the_available_tools() {
    let d = TempDir::new().unwrap();
    for flags in [
        &["--catalog-only"][..],
        &["--read-only"],
        &["--approved-only"],
        &[],
    ] {
        let replies = mcp_session(
            &d,
            flags,
            &[
                json!({"jsonrpc":"2.0","id":1,"method":"initialize"}),
                json!({"jsonrpc":"2.0","id":2,"method":"server/discover"}),
                json!({"jsonrpc":"2.0","id":3,"method":"tools/list"}),
            ],
        );
        let instructions = &replies[0]["result"]["instructions"];
        assert_eq!(instructions, &replies[1]["result"]["instructions"]);
        let tools = replies[2]["result"]["tools"].as_array().unwrap();
        for name in [
            "check_auth",
            "get_inventory",
            "plan_resource",
            "get_operation",
            "verify_workload",
            "apply_plan",
            "run_provider_cli",
        ] {
            assert_eq!(
                instructions.as_str().unwrap().contains(name),
                tools.iter().any(|t| t["name"] == name),
                "{flags:?} {name}"
            );
        }
    }
}

#[test]
fn guide_topics_resolve_from_the_skill_cli_and_mcp() {
    let d = TempDir::new().unwrap();
    let index = json_out(&run_isolated(&d, &["guide", "--json"]));
    let topics = index["topics"].as_array().unwrap();
    let help = stdout(&run_isolated(&d, &["guide", "--help"]));
    let mut requests = vec![json!({"jsonrpc":"2.0","id":0,"method":"tools/list"})];
    for (i, topic) in topics.iter().enumerate() {
        requests.push(json!({"jsonrpc":"2.0","id":i+1,"method":"tools/call",
            "params":{"name":"get_guide","arguments":{"topic":topic}}}));
    }
    let replies = mcp_session(&d, &["--catalog-only"], &requests);
    let guide = replies[0]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "get_guide")
        .unwrap();
    assert_eq!(
        guide["inputSchema"]["properties"]["topic"]["enum"],
        index["topics"]
    );
    for (topic, reply) in topics.iter().zip(&replies[1..]) {
        let name = topic.as_str().unwrap();
        assert!(help.contains(name), "missing guide topic {name} in help");
        assert!(
            index["markdown"]
                .as_str()
                .unwrap()
                .contains(&format!("(references/{name}.md)"))
        );
        let cli = json_out(&run_isolated(&d, &["guide", name, "--json"]));
        assert_eq!(cli["topic"], *topic);
        assert_eq!(reply["result"]["structuredContent"], cli);
    }
}

#[test]
fn mcp_read_only_mode_hides_exec_tools() {
    let dir = TempDir::new().unwrap();
    let replies = mcp_session(
        &dir,
        &["--read-only"],
        &[
            json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}),
            json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {"name": "run_provider_cli", "arguments": {"provider": "neon", "args": ["me"]}}}),
        ],
    );
    let names: Vec<&str> = replies[0]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert!(!names.contains(&"run_provider_cli") && !names.contains(&"install_cli"));
    assert!(
        replies[1]["error"]["message"]
            .as_str()
            .unwrap()
            .contains("Unknown tool")
    );
}

/// A minimal mock of the Claude Messages API that replays canned responses in order
/// and records each request's headers and body.
struct MockApi {
    url: String,
    requests: Arc<Mutex<Vec<(String, Value)>>>,
}

fn read_request(stream: &mut BufReader<TcpStream>) -> Option<(String, Value)> {
    let mut head = String::new();
    loop {
        let mut line = String::new();
        if stream.read_line(&mut line).ok()? == 0 {
            return None;
        }
        if line == "\r\n" {
            break;
        }
        head.push_str(&line);
    }
    let length = head
        .lines()
        .find_map(|l| {
            let (k, v) = l.split_once(':')?;
            k.eq_ignore_ascii_case("content-length")
                .then(|| v.trim().parse::<usize>().ok())?
        })
        .unwrap_or(0);
    let mut body = vec![0; length];
    stream.read_exact(&mut body).ok()?;
    Some((head, serde_json::from_slice(&body).unwrap_or(Value::Null)))
}

fn mock_api(responses: Vec<Value>) -> MockApi {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let requests = Arc::new(Mutex::new(Vec::new()));
    let log = requests.clone();
    thread::spawn(move || {
        let mut responses = responses.into_iter();
        for stream in listener.incoming() {
            let Ok(stream) = stream else { break };
            let mut writer = stream.try_clone().unwrap();
            let mut reader = BufReader::new(stream);
            while let Some(request) = read_request(&mut reader) {
                log.lock().unwrap().push(request);
                let body = responses
                    .next()
                    .unwrap_or(json!({"error": {"message": "no more responses"}}))
                    .to_string();
                let reply = format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{body}",
                    body.len()
                );
                if writer.write_all(reply.as_bytes()).is_err() {
                    break;
                }
            }
        }
    });
    MockApi { url, requests }
}

fn message(content: Value, stop: &str) -> Value {
    json!({
        "id": "msg_test", "type": "message", "role": "assistant", "model": "claude-opus-5-5",
        "content": content, "stop_reason": stop,
        "usage": {"input_tokens": 10, "output_tokens": 5, "cache_read_input_tokens": 0}
    })
}

fn run_agent(dir: &TempDir, api: &MockApi, args: &[&str]) -> std::process::Output {
    bin()
        .env("STACKPACA_CONFIG", dir.path().join("config.toml"))
        .env("PATH", dir.path())
        .env("STACKPACA_TEST_ARGS", dir.path().join("args.txt"))
        .env("ANTHROPIC_API_KEY", "test-key")
        .env_remove("ANTHROPIC_AUTH_TOKEN")
        .env("ANTHROPIC_BASE_URL", &api.url)
        .args(["agent", "--engine", "api", "--once"])
        .args(args)
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

#[test]
fn agent_runs_read_only_tools_and_returns_results_to_the_model() {
    let dir = TempDir::new().unwrap();
    let api = mock_api(vec![
        message(
            json!([
                {"type": "text", "text": "Searching."},
                {"type": "tool_use", "id": "toolu_1", "name": "search_providers", "input": {"query": "postgres", "limit": 2}},
                {"type": "tool_use", "id": "toolu_2", "name": "list_categories", "input": {}}
            ]),
            "tool_use",
        ),
        message(json!([{"type": "text", "text": "Use Neon."}]), "end_turn"),
    ]);
    let output = run_agent(&dir, &api, &["find", "a", "free", "postgres"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(stdout(&output).contains("Use Neon."));
    let requests = api.requests.lock().unwrap();
    assert_eq!(requests.len(), 2);
    let (head, first) = &requests[0];
    assert!(head.to_ascii_lowercase().contains("x-api-key: test-key"));
    assert!(head.contains("anthropic-version: 2026-10-21"));
    assert_eq!(first["model"], "claude-opus-5-5");
    assert_eq!(first["fallbacks"], "default");
    assert!(
        first["messages"][0]["content"]
            .as_str()
            .unwrap()
            .contains("find a free postgres")
    );
    let tools: Vec<&str> = first["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert!(tools.contains(&"run_provider_cli"));
    let (_, second) = &requests[1];
    assert_eq!(first["system"], second["system"]);
    assert_eq!(first["tools"], second["tools"]);
    let messages = second["messages"].as_array().unwrap();
    // The assistant turn is echoed back unchanged, followed by both results in one message.
    assert_eq!(messages[1]["content"][1]["id"], "toolu_1");
    let results = messages[2]["content"].as_array().unwrap();
    assert_eq!(results.len(), 2);
    assert_eq!(results[0]["tool_use_id"], "toolu_1");
    assert!(results[0]["content"].as_str().unwrap().contains("postgres"));
    assert!(results[0].get("is_error").is_none());
}

#[cfg(unix)]
#[test]
fn agent_declines_mutating_tools_without_confirmation() {
    let dir = TempDir::new().unwrap();
    fake(
        dir.path(),
        "hcloud",
        "printf ran > \"$STACKPACA_TEST_ARGS\"",
    );
    let api = mock_api(vec![
        message(
            json!([{"type": "tool_use", "id": "toolu_1", "name": "run_provider_cli", "input": {"provider": "hetzner", "args": ["server", "create", "--name", "x"]}}]),
            "tool_use",
        ),
        message(json!([{"type": "text", "text": "Okay."}]), "end_turn"),
    ]);
    let output = run_agent(&dir, &api, &["create a server"]);
    assert!(output.status.success());
    assert!(
        !dir.path().join("args.txt").exists(),
        "command ran without approval"
    );
    let requests = api.requests.lock().unwrap();
    let result = &requests[1].1["messages"][2]["content"][0];
    assert_eq!(result["is_error"], true);
    assert!(result["content"].as_str().unwrap().contains("declined"));

    // With --yes the same command runs.
    let api = mock_api(vec![
        message(
            json!([{"type": "tool_use", "id": "toolu_1", "name": "run_provider_cli", "input": {"provider": "hetzner", "args": ["server", "list"]}}]),
            "tool_use",
        ),
        message(json!([{"type": "text", "text": "Done."}]), "end_turn"),
    ]);
    let output = run_agent(&dir, &api, &["--yes", "list servers"]);
    assert!(output.status.success());
    assert_eq!(
        fs::read_to_string(dir.path().join("args.txt")).unwrap(),
        "ran"
    );
}

#[test]
fn agent_stops_on_refusal_and_read_only_hides_exec() {
    let dir = TempDir::new().unwrap();
    let mut refusal = message(json!([]), "refusal");
    refusal["stop_details"] = json!({"type": "refusal", "category": "cyber"});
    let api = mock_api(vec![refusal]);
    let output = run_agent(&dir, &api, &["--read-only", "do something"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("declined"));
    let requests = api.requests.lock().unwrap();
    assert!(
        !requests[0].1["system"]
            .as_str()
            .unwrap()
            .contains("run_provider_cli")
    );
    let tools: Vec<&str> = requests[0].1["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert!(!tools.contains(&"run_provider_cli"));
}

#[cfg(unix)]
#[test]
fn inventory_masks_credentials_in_provider_output() {
    let dir = TempDir::new().unwrap();
    fake(
        dir.path(),
        "neon",
        "case \"$1\" in orgs) printf '[{\"id\":\"org1\"}]' ;; projects) printf '[{\"name\":\"p\",\"password\":\"hunter2\",\"uri\":\"postgres://u:hunter2@h/db\"}]' ;; esac",
    );
    let output = run_isolated(&dir, &["inventory", "--provider", "neon", "--json"]);
    assert!(output.status.success());
    let text = stdout(&output);
    assert!(!text.contains("hunter2"), "{text}");
    assert!(text.contains("postgres://u:[redacted]@h/db"), "{text}");
}

#[cfg(unix)]
#[test]
fn claude_code_read_only_removes_builtin_and_other_mcp_tools() {
    let dir = TempDir::new().unwrap();
    fake(
        dir.path(),
        "claude",
        "printf '%s\\n' \"$@\" > \"$STACKPACA_TEST_ARGS\"",
    );
    let args = |extra: &[&str]| {
        let mut all = vec!["agent", "--engine", "claude-code"];
        all.extend_from_slice(extra);
        all.push("what is running?");
        let output = run_isolated(&dir, &all);
        assert!(output.status.success(), "{output:?}");
        fs::read_to_string(dir.path().join("args.txt")).unwrap()
    };
    let read_only = args(&["--read-only"]);
    let lines: Vec<&str> = read_only.lines().collect();
    let after = |flag: &str| lines[lines.iter().position(|l| *l == flag).unwrap() + 1];
    assert_eq!(after("--tools"), "Read,Glob,Grep");
    assert_eq!(after("--permission-mode"), "dontAsk");
    assert!(lines.contains(&"--strict-mcp-config"));
    assert!(lines.contains(&"-p"));
    assert!(!after("--allowedTools").contains("run_provider_cli"));
    assert!(!read_only.contains("run_provider_cli"));
    assert!(after("--mcp-config").contains("--read-only"));

    let normal = args(&[]);
    assert!(!normal.contains("--tools\n"));
    assert!(!normal.contains("dontAsk"));
    // Without --yes only read-only stackpaca tools are pre-approved.
    let lines: Vec<&str> = normal.lines().collect();
    let allowed = lines[lines.iter().position(|l| *l == "--allowedTools").unwrap() + 1];
    assert!(allowed.contains("mcp__stackpaca__check_auth"));
    assert!(!allowed.contains("run_provider_cli"));
}

#[test]
fn read_only_blocks_local_writes_and_rejects_misspelled_filters() {
    let dir = TempDir::new().unwrap();
    let replies = mcp_session(
        &dir,
        &["--read-only"],
        &[
            json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}),
            json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"set_account_state","arguments":{"provider":"neon","state":"have"}}}),
            json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"get_inventory","arguments":{"provider":"neon"}}}),
            json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"estimate_cost","arguments":{"rate_per_hour":0.1,"hours":3,"available":0.3}}}),
            json!({"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"plan_workload","arguments":{"components":[{"provider":"cloudflare-d1","demand":{"max_database_mb":501}}]}}}),
        ],
    );
    assert!(
        replies[0]["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .all(|t| t["annotations"]["readOnlyHint"] == true)
    );
    assert!(replies[1].get("error").is_some());
    assert!(!dir.path().join("config.toml").exists());
    assert_eq!(replies[2]["result"]["isError"], true);
    assert_eq!(
        replies[3]["result"]["structuredContent"]["over_budget"],
        false
    );
    assert_eq!(
        replies[4]["result"]["structuredContent"]["decision"],
        "blocked"
    );
}
#[test]
fn discovery_separates_expiry_components_and_real_vpcs() {
    let d = TempDir::new().unwrap();
    let find = |query: &str| {
        json_out(&run_isolated(
            &d,
            &["find", query, "--free", "--json", "--limit", "100"],
        ))
    };
    let pg = find("render postgres");
    assert!(
        pg["results"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["id"] != "render" && r["id"] != "render-postgres")
    );
    let vpc = find("vpc private subnet");
    let results = vpc["results"].as_array().unwrap();
    assert!(results.len() >= 4);
    assert!(
        results
            .iter()
            .all(|r| r["categories"].as_array().unwrap().contains(&json!("vpc")))
    );
    assert_eq!(
        json_out(&run_isolated(&d, &["info", "cloudflare-r2", "--json"]))["parent"],
        "cloudflare"
    );
    assert_eq!(
        json_out(&run_isolated(&d, &["info", "gcp-gke", "--json"]))["offer"],
        "component"
    );
}
#[cfg(unix)]
#[test]
fn inherited_auth_verifies_identity_and_missing_fanout_is_partial() {
    let d = TempDir::new().unwrap();
    fake(d.path(), "wrangler", "[ \"$1\" = whoami ]");
    let auth = json_out(&run_isolated(
        &d,
        &["status", "--provider", "cloudflare-d1", "--json"],
    ));
    assert_eq!(auth["results"][0]["auth"], "ok");
    assert_eq!(auth["results"][0]["checked_via"], "cloudflare");
    fake(
        d.path(),
        "neon",
        r#"if [ "$1" = orgs ]; then echo '[{"name":"missing ID"}]'; else exit 7; fi"#,
    );
    let res = run_isolated(&d, &["inventory", "--provider", "neon", "--json"]);
    assert_eq!(res.status.code(), Some(2));
    assert_eq!(json_out(&res)["coverage"]["gaps"], 1);
    let matches = json_out(&run_isolated(
        &d,
        &["find", "postgres", "--ready", "--json"],
    ));
    assert_eq!(matches["count"], 0);
    let replies = mcp_session(
        &d,
        &[],
        &[
            json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"run_provider_cli","arguments":{"provider":"neon","args":["me"]}}}),
        ],
    );
    let result = &replies[0]["result"];
    assert_eq!(result["isError"], true);
    assert_eq!(result["structuredContent"]["exit_code"], 7);
}
#[test]
fn decimal_estimate_and_workload_quota_boundaries() {
    let d = TempDir::new().unwrap();
    let price = run_isolated(
        &d,
        &[
            "estimate",
            "--rate",
            "0.1",
            "--hours",
            "3",
            "--available",
            "0.30",
            "--json",
        ],
    );
    assert!(price.status.success());
    assert_eq!(json_out(&price)["total_exact"], "0.3");
    let path = d.path().join("workload.json");
    let plan = |input: Value| {
        fs::write(&path, input.to_string()).unwrap();
        run_isolated(&d, &["plan", "--file", path.to_str().unwrap(), "--json"])
    };
    let ok = plan(
        json!({"budget_usd":0,"components":[{"provider":"cloudflare-d1","used":{"total_storage_mb":4800},"demand":{"max_database_mb":200}}]}),
    );
    assert_eq!(json_out(&ok)["decision"], "fits_declared_meters");
    for input in [
        json!({"components":[{"provider":"cloudflare-d1","demand":{"max_database_mb":700}}]}),
        json!({"components":[{"provider":"render-postgres","demand":{"max_hours":1}}]}),
        json!({"components":[{"provider":"cloudflare","demand":{"worker_requests_day":90000}},{"provider":"cloudflare-workflows","demand":{"worker_requests_day":20000}}]}),
        json!({"components":[{"provider":"gcs","demand":{"standard_gb_month":1}}],"region":"eu"}),
        json!({"components":[{"provider":"cloudflare-r2","demand":{"standard_gb_month":1}}],"budget_usd":0}),
        json!({"components":[{"provider":"neon","demand":{"storage_mb":800},"used":{"organization_storage_mb":19500}}]}),
    ] {
        let out = plan(input);
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        assert_eq!(json_out(&out)["decision"], "blocked");
    }
    assert!(
        !plan(json!({"components":[{"provider":"neon","demand":{"storage_myb":1}}]}))
            .status
            .success()
    );
}
#[cfg(unix)]
#[test]
fn live_free_tier_usage_preserves_unknowns_and_handles_failures() {
    let d = TempDir::new().unwrap();
    fake(
        d.path(),
        "aws",
        r#"[ "$1 $2" = "freetier get-free-tier-usage" ] || exit 1
echo '{"freeTierUsages":[{"service":"test","limit":20,"actualUsageAmount":3,"forecastedUsageAmount":5,"unit":"GB"}]}'"#,
    );
    let local = json_out(&run_isolated(&d, &["usage", "--provider", "aws", "--json"]));
    assert!(local["remaining"].is_null());
    let live = json_out(&run_isolated(
        &d,
        &["usage", "--provider", "aws", "--live", "--json"],
    ));
    assert_eq!(live["meters"][0]["remaining"], 17.0);
    assert_eq!(live["meters"][0]["forecast"], 5);
}
#[cfg(unix)]
fn fake_d1(d: &TempDir) {
    fake(
        d.path(),
        "wrangler",
        r#"
[ "$CLOUDFLARE_ACCOUNT_ID" = 0123456789abcdef0123456789abcdef ] || exit 1
case "$1 $2" in
 "d1 list") if [ -f "$STACKPACA_TEST_ARGS" ]; then read -r id < "$STACKPACA_TEST_ARGS"; printf '[{"name":"preview","uuid":"%s"}]' "$id"; else echo '[]'; fi ;;
 "d1 create") echo created >> "$STACKPACA_TEST_ARGS.log"; echo db-1 > "$STACKPACA_TEST_ARGS"; echo '{"uuid":"db-1"}' ;;
 "versions list") echo 'not found [code: 10007]' >&2; exit 1 ;;
 "deploy --config") [ "$5" = "--dry-run" ] || exit 4 ;;
 "d1 delete") [ "$3" = preview ] && [ "$4" = --skip-confirmation ] || exit 3; /bin/rm "$STACKPACA_TEST_ARGS" ;;
 *) exit 2;;
esac"#,
    );
}

#[cfg(unix)]
#[test]
fn mcp_approval_is_specific_to_stackpaca_and_one_managed_change() {
    let d = TempDir::new().unwrap();
    fake_d1(&d);
    let plan = tool_call(
        1,
        "plan_resource",
        json!({"provider":"cloudflare-d1","name":"preview","scope":"0123456789abcdef0123456789abcdef"}),
    );
    let preview = mcp_session(&d, &["--read-only"], &[plan]);
    let plan = &preview[0]["result"]["structuredContent"];
    let id = plan["digest"].as_str().unwrap();
    let apply = tool_call(2, "apply_plan", json!({"plan":plan}));
    let approved = |key: &str, value: &str, requests: &[Value]| {
        let mut cmd = bin();
        cmd.env(key, value);
        mcp_process(cmd, &d, &["--approved-only"], requests)
    };
    for (key, value) in [
        ("FREECLOUD_APPROVED_PLAN", id),
        ("STACKPACA_APPROVED_PLAN", "wrong"),
    ] {
        let denied = approved(key, value, std::slice::from_ref(&apply));
        assert_eq!(denied[0]["result"]["isError"], true);
        assert!(!d.path().join("args.txt.log").exists());
    }
    let changes = approved(
        "STACKPACA_APPROVED_PLAN",
        id,
        &[
            apply.clone(),
            apply,
            tool_call(3, "verify_workload", json!({"operation_id":id})),
            tool_call(4, "plan_teardown", json!({"operation_id":id})),
        ],
    );
    assert_eq!(
        changes[0]["result"]["structuredContent"]["status"],
        "created"
    );
    assert_eq!(changes[1]["result"]["structuredContent"]["replay"], true);
    assert_eq!(
        changes[2]["result"]["structuredContent"]["status"],
        "present"
    );
    assert_eq!(
        fs::read_to_string(d.path().join("args.txt.log")).unwrap(),
        "created\n"
    );
    let removal = &changes[3]["result"]["structuredContent"];
    let remove = tool_call(5, "apply_plan", json!({"plan":removal}));
    let remove_with = |digest| {
        approved(
            "STACKPACA_APPROVED_PLAN",
            digest,
            std::slice::from_ref(&remove),
        )
    };
    assert_eq!(remove_with(id)[0]["result"]["isError"], true);
    assert!(d.path().join("args.txt").exists());
    assert_eq!(
        remove_with(removal["digest"].as_str().unwrap())[0]["result"]["structuredContent"]["status"],
        "deleted"
    );
    assert!(!d.path().join("args.txt").exists());
}

#[cfg(unix)]
#[test]
fn managed_create_replay_verify_and_guarded_teardown() {
    let d = TempDir::new().unwrap();
    fake_d1(&d);
    let run = |args: &[&str]| run_isolated(&d, args);
    let plan = json_out(&run(&[
        "plan",
        "--provider",
        "cloudflare-d1",
        "--scope",
        "0123456789abcdef0123456789abcdef",
        "--name",
        "preview",
        "--json",
    ]));
    let id = plan["digest"].as_str().unwrap();
    let path = d.path().join("plan.json");
    let apply = |value: &Value, approval: &str| {
        fs::write(&path, value.to_string()).unwrap();
        run(&[
            "apply",
            "--plan",
            path.to_str().unwrap(),
            "--approve",
            approval,
            "--json",
        ])
    };
    let mut drift = plan.clone();
    drift["target"]["name"] = json!("changed");
    assert!(!apply(&drift, id).status.success());
    assert!(!d.path().join("args.txt").exists());
    let receipt = json_out(&apply(&plan, id));
    assert_eq!(receipt["status"], "created");
    assert_eq!(json_out(&apply(&plan, id))["replay"], true);
    assert_eq!(
        fs::read_to_string(d.path().join("args.txt.log")).unwrap(),
        "created\n"
    );
    let verify = || json_out(&run(&["verify", id, "--json"]));
    assert_eq!(verify()["status"], "present");
    assert_eq!(
        verify()["binding"]["d1_databases"][0]["database_id"],
        "db-1"
    );
    let js = d.path().join("api.mjs");
    fs::write(&js, "export default {fetch(){return new Response('ok')}}").unwrap();
    let preview = |account: &str| {
        run(&[
            "deploy",
            js.to_str().unwrap(),
            "--name",
            "tracker",
            "--account",
            account,
            "--d1",
            id,
            "--json",
        ])
    };
    let binding = json_out(&preview("0123456789abcdef0123456789abcdef"));
    assert_eq!(
        binding["plan"]["config"]["d1_databases"][0]["database_id"], "db-1",
        "{binding}"
    );
    assert!(!preview("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").status.success());
    let teardown = || run(&["destroy", id, "--plan", "--json"]);
    let deletion = json_out(&teardown());
    fs::write(d.path().join("args.txt"), "replacement\n").unwrap();
    assert_eq!(verify()["status"], "conflict");
    assert!(verify()["binding"].is_null());
    assert!(!teardown().status.success());
    assert!(
        !apply(&deletion, deletion["digest"].as_str().unwrap())
            .status
            .success()
    );
    fs::write(d.path().join("args.txt"), "db-1\n").unwrap();
    assert_eq!(
        json_out(&apply(&deletion, deletion["digest"].as_str().unwrap()))["status"],
        "deleted"
    );
    assert_eq!(verify()["status"], "absent");
    assert!(!run(&["operation", "get", "../other"]).status.success());
}
#[cfg(unix)]
#[test]
fn uncertain_create_is_not_repeated_or_adopted_by_name() {
    let d = TempDir::new().unwrap();
    fake(
        d.path(),
        "wrangler",
        r#"if [ "$2" = list ]; then echo '[]'; else echo create >> "$STACKPACA_TEST_ARGS"; exit 7; fi"#,
    );
    let args = [
        "plan",
        "--provider",
        "cloudflare-d1",
        "--scope",
        "0123456789abcdef0123456789abcdef",
        "--name",
        "uncertain",
    ];
    let plan = json_out(&run_isolated(&d, &args));
    let f = d.path().join("change.json");
    fs::write(&f, plan.to_string()).unwrap();
    let id = plan["digest"].as_str().unwrap();
    for _ in 0..2 {
        let r = run_isolated(
            &d,
            &["apply", "--approve", id, "--plan", f.to_str().unwrap()],
        );
        assert_eq!(r.status.code(), Some(2));
        assert_eq!(json_out(&r)["status"], "unknown");
    }
    assert!(!run_isolated(&d, &args).status.success());
    assert_eq!(
        fs::read_to_string(d.path().join("args.txt")).unwrap(),
        "create\n"
    );
    assert_eq!(
        json_out(&run_isolated(&d, &["cleanup"]))["operations"][0]["operation_id"],
        id
    );
}

#[test]
fn compare_real_candidates_and_fail_closed_at_zero() {
    let d = TempDir::new().unwrap();
    let path = d.path().join("workload.json");
    let plan = |v: Value| {
        fs::write(&path, v.to_string()).unwrap();
        run_isolated(&d, &["plan", "--file", path.to_str().unwrap(), "--json"])
    };
    let mut request = json!({"components":[{"category":"postgres","demand":{"storage_mb":700}}]});
    let report = json_out(&plan(request.clone()));
    assert_eq!(report["decision"], "conditional");
    assert!(report["candidate"].is_string());
    let alternatives = report["alternatives"].as_array().unwrap();
    assert!(
        alternatives
            .iter()
            .any(|v| v["provider"] == "neon" && v["decision"] == "conditional")
    );
    assert!(
        alternatives
            .iter()
            .any(|v| v["provider"] == "supabase" && v["decision"] == "blocked")
    );
    request["budget_usd"] = json!(0);
    let strict = plan(request.clone());
    assert_eq!(strict.status.code(), Some(2));
    assert!(json_out(&strict)["candidate"].is_null());
    request["components"][0]["used"] = json!({"storage_mb":0});
    let invalid = plan(request);
    assert_eq!(invalid.status.code(), Some(1));
    assert_eq!(json_out(&invalid)["status"], "failed");
}
#[test]
fn modern_mcp_and_approved_only_do_not_allow_other_mutations() {
    let d = TempDir::new().unwrap();
    let replies = mcp_session(
        &d,
        &["--approved-only"],
        &[
            json!({"jsonrpc":"2.0","id":1,"method":"server/discover","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28"}}}),
            json!({"jsonrpc":"2.0","id":2,"method":"tools/list","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28"}}}),
            json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"set_account_state","arguments":{"provider":"aws","state":"need"}}}),
            json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"apply_plan","arguments":{"plan":{}}}}),
            json!({"jsonrpc":"2.0","id":5,"method":"tools/list","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2099-01-01"}}}),
            json!({"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"setup_steps","arguments":{"provider":"cloudflare-d1"}}}),
            json!({"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"plan_workload","arguments":{"components":[{"category":"postgres","demand":{"storage_mb":700}}]}}}),
        ],
    );
    assert_eq!(replies[0]["result"]["supportedVersions"][0], "2026-07-28");
    assert_eq!(replies[1]["result"]["resultType"], "complete");
    let names = replies[1]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|v| v["annotations"]["readOnlyHint"] == false)
        .map(|v| v["name"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(names, vec!["apply_plan"]);
    assert_eq!(replies[2]["error"]["code"], -32602);
    assert_eq!(replies[3]["result"]["isError"], true);
    assert_eq!(replies[4]["error"]["code"], -32022);
    assert_eq!(replies[5]["result"]["isError"], false);
    assert_eq!(
        replies[5]["result"]["structuredContent"]["provider"],
        "cloudflare"
    );
    assert!(replies[6]["result"]["structuredContent"]["candidate"].is_string());
    assert!(!d.path().join("config.toml").exists());
}
#[cfg(unix)]
#[test]
fn scoped_expiring_neon_branch_and_usage() {
    let d = TempDir::new().unwrap();
    fake(
        d.path(),
        "neon",
        r#"
[ "$1" = branches ] || exit 1
case "$*" in *"--project-id project-test --output json --no-color") ;; *) exit 2 ;; esac
case "$2" in
 list)
   printf '[{"id":"br-parent","name":"main","default":true,"project_id":"project-test"}'
   if [ -f "$STACKPACA_TEST_ARGS" ]; then
     read -r expiry < "$STACKPACA_TEST_ARGS"
     printf ',{"id":"br-child","name":"test","expires_at":"%s","project_id":"project-test"}' "$expiry"
   fi
   printf ']'
   ;;
 create)
   case "$*" in *"--name test --parent br-parent --schema-only --no-secrets --expires-at "*) ;; *) exit 3 ;; esac
   while [ "$1" != --expires-at ]; do shift; done
   printf '%s\n' "$2" > "$STACKPACA_TEST_ARGS"
   echo '{"branch":{"id":"br-child"}}'
   ;;
 delete)
   [ "$3" = br-child ] || exit 4
   /bin/rm "$STACKPACA_TEST_ARGS"
   ;;
 *) exit 5 ;;
esac"#,
    );
    let run = |args: &[&str]| run_isolated(&d, args);
    let usage = || {
        json_out(&run(&[
            "usage",
            "--provider",
            "neon",
            "--scope",
            "project-test",
            "--live",
            "--json",
        ]))
    };
    assert_eq!(usage()["meters"][0]["used"], 1);
    assert!(
        !run(&["usage", "--provider", "neon", "--live", "--json"])
            .status
            .success()
    );
    let plan = json_out(&run(&[
        "plan",
        "--provider",
        "neon",
        "--name",
        "test",
        "--scope",
        "project-test",
        "--parent-branch",
        "br-parent",
        "--ttl-hours",
        "2",
        "--json",
    ]));
    let id = plan["digest"].as_str().unwrap();
    let apply = |v: &Value| {
        let f = d.path().join("p.json");
        fs::write(&f, v.to_string()).unwrap();
        json_out(&run(&[
            "apply",
            "--approve",
            v["digest"].as_str().unwrap(),
            "--plan",
            f.to_str().unwrap(),
            "--json",
        ]))
    };
    assert_eq!(apply(&plan)["status"], "created");
    assert_eq!(usage()["meters"][0]["used"], 2);
    let verification = json_out(&run(&["verify", id, "--json"]));
    assert_eq!(verification["resource"]["id"], "br-child");
    assert_eq!(verification["resource"]["expires"], plan["expires_at"]);
    let deletion = json_out(&run(&["destroy", id, "--plan", "--json"]));
    assert_eq!(apply(&deletion)["status"], "deleted");
    assert_eq!(usage()["meters"][0]["used"], 1);
}
#[test]
fn concurrent_records_preserve_each_other() {
    let d = TempDir::new().unwrap();
    let ids = ["aws", "neon", "oracle", "cloudflare", "gcp", "hetzner"];
    let mut children = ids
        .iter()
        .map(|id| {
            bin()
                .env("STACKPACA_CONFIG", d.path().join("config.toml"))
                .args(["account", "set", id, "have"])
                .stdout(std::process::Stdio::null())
                .spawn()
                .unwrap()
        })
        .collect::<Vec<_>>();
    for child in &mut children {
        assert!(child.wait().unwrap().success());
    }
    let records = json_out(&run_isolated(&d, &["account", "list", "--json"]));
    assert_eq!(records["accounts"].as_array().unwrap().len(), ids.len());
}

#[test]
fn bundled_skill_installs_idempotently_and_preserves_edits() {
    let d = TempDir::new().unwrap();
    let invoke = |args: &[&str]| {
        bin()
            .env("CODEX_HOME", d.path())
            .env("STACKPACA_CONFIG", d.path().join("config.toml"))
            .args(args)
            .output()
            .unwrap()
    };
    let install = || invoke(&["skill", "--install"]);
    assert!(install().status.success() && install().status.success());
    let file = d.path().join("skills/stackpaca/SKILL.md");
    assert_eq!(fs::read(&file).unwrap(), invoke(&["skill"]).stdout);
    fs::write(&file, "local edits").unwrap();
    assert!(!install().status.success());
    assert_eq!(fs::read_to_string(&file).unwrap(), "local edits");
    assert!(invoke(&["skill", "--install", "--force"]).status.success());
    assert_eq!(fs::read(&file).unwrap(), invoke(&["skill"]).stdout);
    assert!(
        d.path()
            .join("skills/stackpaca/agents/openai.yaml")
            .is_file()
    );
}

#[test]
fn catalog_only_blocks_network_tools_and_ready_search() {
    let d = TempDir::new().unwrap();
    let replies = mcp_session(
        &d,
        &["--catalog-only"],
        &[
            json!({"id":1,"jsonrpc":"2.0","method":"tools/call","params":{"name":"get_capabilities"}}),
            json!({"id":2,"jsonrpc":"2.0","method":"tools/call","params":{"name":"get_inventory"}}),
            json!({"id":3,"jsonrpc":"2.0","method":"tools/call","params":{"name":"search_providers","arguments":{"query":"postgres","ready_only":true}}}),
        ],
    );
    assert_eq!(
        replies[0]["result"]["structuredContent"]["access"],
        "catalog_only"
    );
    assert_eq!(
        replies[0]["result"]["structuredContent"]["writes_enabled"],
        false
    );
    assert_eq!(replies[1]["error"]["code"], -32602);
    assert_eq!(replies[2]["result"]["isError"], true);
}
#[test]
fn published_workloads_parse_and_never_authorize_spending() {
    let d = TempDir::new().unwrap();
    let mut count = 0;
    for file in fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/examples")).unwrap() {
        let path = file.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "json") {
            continue;
        }
        count += 1;
        let output = run_isolated(&d, &["plan", "--file", path.to_str().unwrap(), "--json"]);
        let report = json_out(&output);
        assert_eq!(report["can_apply"], false, "{report}");
        assert_eq!(
            output.status.code(),
            Some(if report["decision"] == "blocked" {
                2
            } else {
                0
            })
        );
        match path.file_stem().unwrap().to_str().unwrap() {
            "member-portal" | "paid-job" => assert_eq!(report["decision"], "conditional"),
            "postgres" | "private-vm" | "storage" => assert_eq!(report["decision"], "blocked"),
            _ => assert!(report["decision"].is_string()),
        }
    }
    assert!(count >= 6);
}

#[test]
fn paid_subtotals_include_minimums_increments_and_extras() {
    let d = TempDir::new().unwrap();
    let mut input: Value = serde_json::from_str(include_str!("../examples/paid-job.json")).unwrap();
    let plan = |v: &Value| {
        let f = d.path().join("job.json");
        fs::write(&f, v.to_string()).unwrap();
        json_out(&run_isolated(
            &d,
            &["plan", "--file", f.to_str().unwrap(), "--json"],
        ))
    };
    let equal = plan(&input);
    assert_eq!(equal["known_subtotal_exact"], "1");
    assert_eq!(equal["decision"], "conditional");
    input["components"][0]["quote"]["minimum_units"] = json!(2.5);
    let over = plan(&input);
    assert_eq!(over["decision"], "blocked");
    assert_eq!(over["known_subtotal_exact"], "1.2");
    input["components"][0]["quote"]["increment"] = json!(0);
    assert_eq!(plan(&input)["status"], "failed");
}

#[test]
fn system_search_and_pair_comparison_work_in_catalog_only_mode() {
    let d = TempDir::new().unwrap();
    let run = |args: &[&str]| run_isolated(&d, args);
    let list = json_out(&run(&[
        "systems",
        "list",
        "portal",
        "--provider",
        "neon",
        "--no-card",
        "--free",
        "--json",
    ]));
    assert_eq!(list["total"], 1);
    assert_eq!(list["results"][0]["id"], "file-portal/edge/neon/tigris");
    let rpc = |id: u32, name: &str, args: Value| json!({"jsonrpc":"2.0","id":id,"method":"tools/call","params":{"name":name,"arguments":args}});
    let responses = mcp_session(
        &d,
        &["--catalog-only"],
        &[
            rpc(
                1,
                "search_systems",
                json!({"query":"portal","providers":["neon"],"no_card":true,"free_only":true}),
            ),
            rpc(
                2,
                "compare_systems",
                json!({"systems":["file-portal","agent-memory"],"limit":3,"no_card":true,"assume_empty":true}),
            ),
            rpc(3, "get_system", json!({"id":"postgres-preview/branch"})),
            rpc(
                4,
                "plan_systems",
                json!({"systems":["agent-memory/d1","agent-runner"],"load":2,"assume_empty":true}),
            ),
            rpc(5, "plan_systems", json!({"systems":["webhook"],"loads":2})),
        ],
    );
    let report = |i: usize| &responses[i]["result"]["structuredContent"];
    assert_eq!(*report(0), list);
    let compared = json_out(&run(&[
        "systems",
        "compare",
        "file-portal",
        "agent-memory",
        "--no-card",
        "--assume-empty",
        "--limit",
        "3",
        "--json",
    ]));
    assert_eq!(*report(1), compared);
    assert_eq!(compared["total"], 24);
    assert_eq!(compared["next_offset"], 3);
    assert_eq!(compared["counts"]["blocked"], 18);
    assert!(report(2)["roles"][0]["managed_resource"].is_string());
    let plan = run(&[
        "systems",
        "plan",
        "agent-memory/d1",
        "agent-runner",
        "--load",
        "2",
        "--assume-empty",
        "--json",
    ]);
    assert_eq!(plan.status.code(), Some(2));
    assert_eq!(*report(3), json_out(&plan));
    assert!(report(3)["rejected"].to_string().contains("neurons_day"));
    assert_eq!(responses[4]["result"]["isError"], true);
    assert!(!d.path().join("config.toml").exists());
}

#[test]
fn system_load_separates_fixed_capacity_and_shared_traffic() {
    let d = TempDir::new().unwrap();
    let plan = |load: &str| {
        json_out(&run_isolated(
            &d,
            &[
                "systems",
                "plan",
                "webhook",
                "--assume-empty",
                "--load",
                load,
                "--json",
            ],
        ))
    };
    let base = plan("1");
    let peak = plan("4");
    assert_eq!(
        base["first_traffic_limit"]["meter"],
        "cloudflare-queues.operations_day"
    );
    assert_eq!(peak["first_traffic_limit"]["max_whole_load"], 3);
    assert_eq!(peak["decision"], "blocked");
    assert_eq!(peak["usage_basis"], "synthetic_empty");
    let read = |report: &Value, id: &str| {
        report["meters"]
            .as_array()
            .unwrap()
            .iter()
            .find(|m| m["meter"] == id)
            .unwrap()["demand"]
            .as_f64()
            .unwrap()
    };
    assert_eq!(read(&peak, "cloudflare-queues.operations_day"), 12000.0);
    assert_eq!(
        read(&base, "cloudflare-d1.databases"),
        read(&peak, "cloudflare-d1.databases")
    );
    let joint = json_out(&run_isolated(
        &d,
        &[
            "systems",
            "plan",
            "edge-api",
            "agent-runner",
            "--assume-empty",
            "--json",
        ],
    ));
    assert_eq!(read(&joint, "cloudflare.worker_requests_day"), 10700.0);
    assert_eq!(read(&joint, "cloudflare-d1.total_storage_mb"), 280.0);
    assert_eq!(read(&joint, "cloudflare-d1.max_database_mb"), 200.0);
    let shared = json_out(&run_isolated(
        &d,
        &[
            "systems",
            "plan",
            "neon-library",
            "--assume-empty",
            "--load",
            "2",
            "--json",
        ],
    ));
    assert_eq!(read(&shared, "neon.transfer_gb_month"), 8.0);
    assert_eq!(shared["decision"], "blocked");
}

#[test]
fn usage_snapshot_deducts_reserved_capacity_once_and_exports_a_valid_workload() {
    let d = TempDir::new().unwrap();
    let f = d.path().join("usage.json");
    fs::write(&f,r#"{"cloudflare":{"used":{"worker_requests_day":80000},"reserved":{"worker_requests_day":5000}}}"#).unwrap();
    let system = |cmd: &str| {
        run_isolated(
            &d,
            &[
                "systems",
                cmd,
                "edge-api",
                "agent-runner",
                "--usage-file",
                f.to_str().unwrap(),
                "--json",
            ],
        )
    };
    let report = json_out(&system("plan"));
    let meter = report["meters"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["meter"] == "cloudflare.worker_requests_day")
        .unwrap();
    assert_eq!(meter["remaining_after"], 4300.0);
    assert_eq!(report["usage_basis"], "caller_supplied");
    let exported = json_out(&system("export"));
    assert_eq!(exported, report["workload"]);
    let w = d.path().join("workload.json");
    fs::write(&w, exported.to_string()).unwrap();
    let back = json_out(&run_isolated(
        &d,
        &["plan", "--file", w.to_str().unwrap(), "--json"],
    ));
    assert_eq!(report["meters"], back["meters"]);
    fs::write(&f, r#"{"wrong-scope":{"used":{}}}"#).unwrap();
    assert_eq!(system("plan").status.code(), Some(1));
}

#[test]
fn systems_refuse_ambiguous_ids_mixed_lifetimes_and_unknown_eligibility() {
    let d = TempDir::new().unwrap();
    for words in [
        &["plan", "file-portal"][..],
        &["plan", "edge-api", "web-preview"],
        &["plan", "webhook", "webhook"],
        &["plan", "webhook", "--load", "0"],
        &["compare", "file-portal", "saas", "postgres-api"],
    ] {
        let mut args = vec!["systems"];
        args.extend_from_slice(words);
        args.push("--json");
        assert!(!run_isolated(&d, &args).status.success(), "{args:?}");
    }
    for id in [
        "web-preview",
        "build-box",
        "postgres-preview/temp-prisma",
        "edge-api",
    ] {
        let out = run_isolated(&d, &["systems", "plan", id, "--budget-usd", "0", "--json"]);
        assert_eq!(out.status.code(), Some(2), "{id}");
        assert_eq!(json_out(&out)["decision"], "blocked");
    }
    let no_fit = json_out(&run_isolated(
        &d,
        &[
            "systems",
            "compare",
            "file-portal",
            "--budget-usd",
            "0",
            "--json",
        ],
    ));
    assert!(no_fit["candidate"].is_null());
}

#[test]
fn explorer_contains_only_built_in_data() {
    let d = TempDir::new().unwrap();
    let before = run_isolated(&d, &["systems", "explore"]);
    assert!(before.status.success());
    assert!(stdout(&before).contains("agent-memory/neon"));
    assert!(!stdout(&before).contains("__OFFLINE_DATA__"));
    fs::write(
        d.path().join("config.toml"),
        "[env.neon]\nPROJECT = 'private-test-reference'\n",
    )
    .unwrap();
    fs::create_dir(d.path().join("providers.d")).unwrap();
    fs::write(d.path().join("providers.d/local.toml"),"[[provider]]\nid='neon'\nname='private-test-reference'\ncategories=['postgres']\noffer='free-plan'\nsignup='https://example.com/'\n").unwrap();
    let after = run_isolated(&d, &["systems", "explore"]);
    assert_eq!(before.stdout, after.stdout);
    assert!(
        !run_isolated(&d, &["systems", "plan", "agent-memory/neon"])
            .status
            .success()
    );
}

#[cfg(unix)]
fn host_cmd(d: &TempDir, args: &[&str]) -> std::process::Output {
    bin()
        .env("HOME", d.path())
        .env("CODEX_HOME", d.path().join("c"))
        .env("CLAUDE_CONFIG_DIR", d.path().join("a"))
        .env("STACKPACA_CONFIG", d.path().join("config.toml"))
        .env("PATH", d.path())
        .args(args)
        .output()
        .unwrap()
}
#[cfg(unix)]
#[test]
fn missing_host_explains_how_to_continue_without_registration() {
    let d = TempDir::new().unwrap();
    let output = host_cmd(&d, &["init", "--host", "codex", "--dry-run", "--json"]);
    assert_eq!(output.status.code(), Some(2));
    let init = json_out(&output);
    assert_eq!(init["hosts"][0]["mcp"], "missing_host");
    assert!(init["next_action"].as_str().unwrap().contains("--no-mcp"));
    let ext = json_out(&host_cmd(
        &d,
        &["extend", "docs", "--host", "claude", "--json"],
    ));
    assert_eq!(ext["registration"], "missing_host");
    assert!(ext["next_action"].as_str().unwrap().contains("PATH"));
    assert!(!d.path().join("c").exists());
    assert!(!d.path().join("a").exists());
}

#[cfg(unix)]
#[test]
fn init_installs_versioned_guides_in_both_hosts_and_preserves_conflicts() {
    let d = TempDir::new().unwrap();
    fake(
        d.path(),
        "codex",
        r#"
[ "$1 $2 $3 $4 $6 $7" = "mcp add stackpaca -- mcp --read-only" ] || exit 1
printf '[mcp_servers.stackpaca]\ncommand = "%s"\nargs = ["mcp", "--read-only"]\n' "$5" > "$CODEX_HOME/config.toml"
echo 1 >> "$HOME/calls"
"#,
    );
    fake(
        d.path(),
        "claude",
        r#"
[ "$1 $2 $3 $4 $5 $6 $7 $8" = "mcp add --scope user --transport stdio stackpaca --" ] || exit 1
printf '{"mcpServers":{"stackpaca":{"command":"%s","args":["mcp","--read-only"]}}}' "$9" > "$CLAUDE_CONFIG_DIR/.claude.json"
echo 1 >> "$HOME/calls"
"#,
    );
    let preview = json_out(&host_cmd(&d, &["init", "--dry-run", "--json"]));
    assert_eq!(preview["hosts"].as_array().unwrap().len(), 2);
    assert!(!d.path().join("c").exists());
    let init = || json_out(&host_cmd(&d, &["init", "--json"]));
    let report = init();
    assert_eq!(report["complete"], true, "{report}");
    assert_eq!(report["hosts"][0]["invoke"], "$stackpaca");
    assert_eq!(report["hosts"][1]["invoke"], "/stackpaca");
    for file in fs::read_dir("skills/stackpaca/references").unwrap() {
        let path = file.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "md") {
            continue;
        }
        let expected = fs::read(&path).unwrap();
        let topic = path.file_stem().unwrap().to_str().unwrap();
        assert_eq!(run_isolated(&d, &["guide", topic]).stdout, expected);
        for host in ["c", "a"] {
            let installed = d.path().join(host).join(&path);
            assert_eq!(fs::read(installed).unwrap(), expected);
        }
    }
    assert_eq!(init()["hosts"][1]["mcp"], "current");
    let existing = d.path().join("c/config.toml");
    fs::write(
        &existing,
        "[mcp_servers.stackpaca]\ncommand='private-value'\n",
    )
    .unwrap();
    let report = init();
    assert_eq!(report["hosts"][0]["mcp"], "conflict");
    assert!(!report.to_string().contains("private-value"));
    assert_eq!(
        fs::read_to_string(d.path().join("calls")).unwrap(),
        "1\n1\n"
    );
    let custom = d.path().join("a/skills/stackpaca/references/deploy.md");
    fs::write(&custom, "local edits").unwrap();
    assert!(!host_cmd(&d, &["init", "--json"]).status.success());
    assert_eq!(fs::read_to_string(custom).unwrap(), "local edits");
}

#[cfg(unix)]
#[test]
fn opt_in_extension_registration_is_fixed_and_project_scoped() {
    let d = TempDir::new().unwrap();
    let args = [
        "extend",
        "database",
        "--project",
        "abcdefghijklmnopqrst",
        "--host",
        "claude",
        "--json",
    ];
    fs::create_dir(d.path().join("a")).unwrap();
    fake(
        d.path(),
        "claude",
        r#"
[ "$1 $2 $3 $4 $5 $6" = "mcp add --scope user --transport http" ] || exit 1
printf '{"mcpServers":{"%s":{"type":"http","url":"%s"}}}' "$7" "$8" > "$CLAUDE_CONFIG_DIR/.claude.json"
"#,
    );
    let p = json_out(&host_cmd(&d, &args));
    assert_eq!(p["registration"], "would_register");
    assert!(!d.path().join("a/.claude.json").exists());
    let mut invalid = args;
    invalid[3] = "x&read_only=false";
    assert!(!host_cmd(&d, &invalid).status.success());
    assert!(
        !host_cmd(&d, &["extend", "database", "--json"])
            .status
            .success()
    );
    let mut args = args.to_vec();
    args.push("--run");
    let p = json_out(&host_cmd(&d, &args));
    assert_eq!(p["registration"], "registered");
    assert_eq!(p["auth_verified"], false);
    assert_eq!(
        p["extension"]["url"],
        "https://mcp.supabase.com/mcp?project_ref=abcdefghijklmnopqrst&read_only=true&features=database"
    );
    assert_eq!(json_out(&host_cmd(&d, &args))["registration"], "current");
}

#[cfg(unix)]
#[test]
fn failed_install_never_runs_a_partial_executable() {
    for surface in ["setup", "start", "mcp"] {
        let d = TempDir::new().unwrap();
        fake(
            d.path(),
            "npm",
            r#"
[ "$*" = "install -g wrangler" ] || exit 2
printf '#!/bin/sh\necho invoked >> "$PATH/calls"\n' > "$PATH/wrangler"
/bin/chmod +x "$PATH/wrangler"
exit 17
"#,
        );
        match surface {
            "setup" => {
                let out = run_isolated(&d, &["setup", "cloudflare", "--run"]);
                assert_eq!(out.status.code(), Some(17));
            }
            "start" => {
                let out = run_isolated(
                    &d,
                    &["start", "web", "api", "--install", "--check", "--json"],
                );
                assert_eq!(out.status.code(), Some(2));
                let v = json_out(&out);
                assert_eq!(v["access_verified"], false);
                assert_eq!(v["steps"][0]["auth"], "install_failed");
                assert!(v["steps"][0]["login"].is_null());
                assert!(v["composition"]["check_command"].is_null());
            }
            _ => {
                let replies = mcp_session(
                    &d,
                    &[],
                    &[tool_call(
                        1,
                        "install_cli",
                        json!({"provider":"cloudflare"}),
                    )],
                );
                let res = &replies[0]["result"];
                assert_eq!(res["isError"], true);
                assert_eq!(res["structuredContent"]["exit_code"], 17);
                assert_eq!(res["structuredContent"]["installed"], false);
            }
        }
        assert!(d.path().join("wrangler").is_file(), "{surface}");
        assert!(!d.path().join("calls").exists(), "{surface}");
        assert!(!d.path().join("config.toml").exists());
    }
}

#[cfg(unix)]
#[test]
fn setup_verifies_the_login_and_doctor_reports_the_selected_config() {
    let d = TempDir::new().unwrap();
    fake(d.path(), "codex", "exit 1");
    fake(
        d.path(),
        "wrangler",
        r#"
echo "$*" >> "$STACKPACA_TEST_ARGS"
case "$*" in
  login) exit 0 ;;
  whoami) echo private-identity ;;
  *) exit 2 ;;
esac"#,
    );
    let doctor = json_out(&run_isolated(&d, &["doctor", "--json"]));
    assert_eq!(
        doctor["config"],
        d.path().join("config.toml").to_str().unwrap()
    );
    assert_eq!(doctor["local_tools"]["codex"], true);
    let out = run_isolated(&d, &["setup", "cloudflare", "--run"]);
    assert!(out.status.success(), "{}", stdout(&out));
    assert!(!stdout(&out).contains("private-identity"));
    assert_eq!(
        fs::read_to_string(d.path().join("args.txt")).unwrap(),
        "login\nwhoami\n"
    );
    let accounts = json_out(&run_isolated(&d, &["account", "list", "--json"]));
    assert_eq!(accounts["accounts"][0]["provider"], "cloudflare");
    assert_eq!(accounts["accounts"][0]["state"], "have");
}

#[cfg(unix)]
#[test]
fn start_guides_signup_deduplicates_and_recovers_login() {
    let d = TempDir::new().unwrap();
    fake(
        d.path(),
        "npm",
        r#"
[ "$*" = "install -g wrangler" ] || exit 2
echo installed >> "$STACKPACA_TEST_ARGS"
printf '#!/bin/sh\necho "not authenticated"\n' > "$PATH/wrangler"
/bin/chmod +x "$PATH/wrangler"
"#,
    );
    let plan = json_out(&run_isolated(&d, &["start", "agent-memory/d1", "--json"]));
    assert_eq!(plan["steps"].as_array().unwrap().len(), 1);
    assert_eq!(
        plan["steps"][0]["signup"],
        "https://dash.cloudflare.com/sign-up"
    );
    assert_eq!(
        plan["steps"][0]["package"],
        json!(["npm", "install", "-g", "wrangler"])
    );
    assert!(!d.path().join("args.txt").exists());
    let cmd = || {
        run_isolated(
            &d,
            &["start", "agent-memory/d1", "--install", "--check", "--json"],
        )
    };
    let login = cmd();
    assert_eq!(login.status.code(), Some(2));
    assert_eq!(
        json_out(&login)["next_action"],
        "stackpaca login cloudflare"
    );
    fake(
        d.path(),
        "wrangler",
        r#"[ "$*" = "whoami" ] || exit 1
echo private-identity"#,
    );
    let result = json_out(&cmd());
    assert_eq!(result["access_verified"], true);
    assert!(!result.to_string().contains("private-identity"));
    assert_eq!(
        fs::read_to_string(d.path().join("args.txt")).unwrap(),
        "installed\n"
    );
}

#[test]
fn onboarding_is_read_only_through_mcp() {
    let d = TempDir::new().unwrap();
    let call = |id: u8, name: &str, arguments: Value| json!({"jsonrpc":"2.0","id":id,"method":"tools/call","params":{"name":name,"arguments":arguments}});
    let replies = mcp_session(
        &d,
        &["--catalog-only"],
        &[
            call(1, "start_goal", json!({"goal":"pipeline"})),
            call(2, "get_guide", json!({"topic":"deploy"})),
            call(3, "list_extensions", json!({})),
            call(4, "start_goal", json!({"goal":"pipeline","install":true})),
            call(5, "deploy", json!({})),
        ],
    );
    assert_eq!(
        replies[0]["result"]["structuredContent"]["steps"][0]["auth"],
        "missing_cli"
    );
    assert!(
        replies[1]["result"]["structuredContent"]["markdown"]
            .as_str()
            .unwrap()
            .contains("--schedule")
    );
    let extensions = replies[2]["result"]["structuredContent"]["extensions"]
        .as_array()
        .unwrap();
    assert_eq!(extensions.len(), 6);
    for (id, provider) in [("search", "tavily"), ("extract", "firecrawl")] {
        assert!(
            extensions
                .iter()
                .any(|e| e["id"] == id && e["provider"] == provider)
        );
    }
    assert_eq!(replies[3]["result"]["isError"], true);
    assert!(replies[4]["error"].is_object());
}

#[test]
fn offline_starters_check_routing_without_auth_or_publication() {
    let d = TempDir::new().unwrap();
    for kind in ["web", "api", "pipeline"] {
        let dir = d.path().join(kind);
        let args = ["new", kind, dir.to_str().unwrap(), "--json"];
        let res = json_out(&run_isolated(&d, &args));
        assert_eq!(res["preview_argv"][0], "stackpaca");
        assert!(!run_isolated(&d, &args).status.success());
        let mut preview = res["preview_argv"]
            .as_array()
            .unwrap()
            .iter()
            .skip(1)
            .map(|v| v.as_str().unwrap())
            .collect::<Vec<_>>();
        preview.extend(["--local", "--json"]);
        let checked = json_out(&run_isolated(&d, &preview));
        assert_eq!(checked["status"], "local", "{checked}");
        assert_eq!(checked["config"]["workers_dev"], kind != "pipeline");
        assert!(checked["approve"].is_null());
    }
}
#[cfg(unix)]
#[test]
fn upload_requires_absence_fresh_approval_and_exact_content() {
    let d = TempDir::new().unwrap();
    let dir = d.path().join("dist");
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("index.html"), "hello").unwrap();
    let mark = d.path().join("args.txt");
    fake(
        d.path(),
        "wrangler",
        r#"
[ "$CLOUDFLARE_ACCOUNT_ID" = aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa ] || exit 1
case "$1 $2" in
  "versions list") if [ -e "$STACKPACA_TEST_ARGS.taken" ]; then echo '[]';exit 0;fi
    if [ -e "$STACKPACA_TEST_ARGS.denied" ]; then echo 'denied' >&2;exit 1;fi
    echo 'not found [code: 10007]' >&2; exit 1 ;;
  "deploy --config") [ -f public/index.html ] && [ -f wrangler.json ] || exit 2
    [ "$4" = "--dry-run" ] && exit 0
    echo upload >> "$STACKPACA_TEST_ARGS"
    echo https://other.evil.workers.dev
    echo https://sample.test.workers.dev
    echo 'Current Version ID: 00000000-0000-4000-a000-000000000001' ;;
  "deployments list") echo '[{"created_on":"2026-09-01T00:00:00Z","versions":[{"version_id":"00000000-0000-4000-a000-000000000001","percentage":100}]}]' ;;
  *) exit 3 ;;
esac"#,
    );
    let deploy = |extra: &[&str]| {
        let mut args = vec![
            "deploy",
            dir.to_str().unwrap(),
            "--account",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "--name",
            "sample",
            "--json",
        ];
        args.extend(extra);
        run_isolated(&d, &args)
    };
    for f in [".env", "main.js.map", "package.json", "private.pem"] {
        fs::write(dir.join(f), "unsafe").unwrap();
        assert!(!deploy(&[]).status.success());
        fs::remove_file(dir.join(f)).unwrap();
    }
    std::os::unix::fs::symlink(dir.join("index.html"), dir.join("linked.html")).unwrap();
    assert!(!deploy(&[]).status.success());
    fs::remove_file(dir.join("linked.html")).unwrap();
    fs::write(dir.join("public.js"), "const x = 'sk-proj-sensitive'").unwrap();
    let blocked = deploy(&[]);
    assert!(!blocked.status.success() && !stdout(&blocked).contains("sensitive"));
    fs::remove_file(dir.join("public.js")).unwrap();
    let result = json_out(&deploy(&[]));
    assert_eq!(result["status"], "review", "{result}");
    let approve = ["--approve", result["approve"].as_str().unwrap()];
    assert!(!deploy(&["--approve", "1-expired"]).status.success());
    fs::write(dir.join("index.html"), "changed").unwrap();
    assert!(!deploy(&approve).status.success());
    fs::write(dir.join("index.html"), "hello").unwrap();
    for state in ["taken", "denied"] {
        let flag = d.path().join(format!("args.txt.{state}"));
        fs::write(&flag, "").unwrap();
        assert!(!deploy(&approve).status.success());
        fs::remove_file(flag).unwrap();
    }
    assert!(!mark.exists());
    let applied = json_out(&deploy(&approve));
    assert_eq!(applied["verified"], true, "{applied}");
    assert_eq!(applied["url"], "https://sample.test.workers.dev");
    assert_eq!(json_out(&deploy(&approve))["verified"], true);
    assert_eq!(fs::read_to_string(mark).unwrap(), "upload\n");
    let verified = json_out(&run_isolated(
        &d,
        &[
            "deploy",
            "--verify",
            applied["deployment_id"].as_str().unwrap(),
            "--json",
        ],
    ));
    assert_eq!(verified["status"], "active");
}
#[cfg(unix)]
#[test]
fn failed_scheduled_upload_records_uncertainty_without_retry_or_raw_output() {
    let d = TempDir::new().unwrap();
    let file = d.path().join("worker.mjs");
    fs::write(&file, "export default {scheduled(){}}").unwrap();
    fake(
        d.path(),
        "wrangler",
        r#"case "$1" in
versions) echo 'not found [code: 10007]' >&2;exit 1;;
deploy) [ "$5" = "--dry-run" ] && exit 0;echo once >> "$STACKPACA_TEST_ARGS";echo private-output;exit 1;;
*) exit 2;;
esac"#,
    );
    let mut args = vec![
        "deploy",
        file.to_str().unwrap(),
        "--name",
        "task",
        "--schedule",
        "0 * * * *",
        "--account",
        "0123456789abcdef0123456789abcdef",
        "--json",
    ];
    let review = json_out(&run_isolated(&d, &args));
    assert_eq!(review["plan"]["config"]["workers_dev"], false, "{review}");
    assert_eq!(
        review["plan"]["config"]["triggers"]["crons"],
        json!(["0 * * * *"])
    );
    args.extend(["--approve", review["approve"].as_str().unwrap()]);
    for _ in 0..2 {
        let res = run_isolated(&d, &args);
        assert_eq!(res.status.code(), Some(2));
        assert_eq!(json_out(&res)["status"], "unknown");
        assert!(!stdout(&res).contains("private-output"));
    }
    assert_eq!(
        fs::read_to_string(d.path().join("args.txt")).unwrap(),
        "once\n"
    );
}

#[test]
fn source_date_and_sandbox_filters_distinguish_recurring_offers() {
    let dir = TempDir::new().unwrap();
    let run = |args: &[&str]| run_isolated(&dir, args);
    let free = json_out(&run(&["providers", "--free", "--json"]));
    let items = free["providers"].as_array().unwrap();
    let date = items.iter().find(|p| p["id"] == "modal").unwrap()["verified"]
        .as_str()
        .unwrap();
    let on_date = json_out(&run(&[
        "providers",
        "--free",
        "--checked-on",
        date,
        "--json",
    ]));
    let expected: Vec<_> = items.iter().filter(|p| p["verified"] == date).collect();
    assert_eq!(on_date["providers"], json!(expected));
    for id in [
        "tailscale",
        "modal",
        "freestyle",
        "tensorlake",
        "firezone",
        "vercel-sandbox",
    ] {
        assert!(items.iter().any(|p| p["id"] == id), "{id}");
    }
    assert!(
        !items
            .iter()
            .any(|p| p["id"] == "azure-bastion" || p["id"] == "gcp-iap")
    );
    assert!(
        !run(&["providers", "--checked-on", "2026-02-29"])
            .status
            .success()
    );
    let found = json_out(&run(&["find", "sandbox", "--free", "--json"]));
    let ids = found["results"].as_array().unwrap();
    assert!(ids.iter().any(|p| p["id"] == "modal"));
    assert!(ids.iter().all(|p| {
        p["categories"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c == "sandbox")
    }));
    assert!(!ids.iter().any(|p| p["id"] == "daytona" || p["id"] == "e2b"));
    let steps = json_out(&run(&["start", "provider/vercel-sandbox", "--json"]));
    assert_eq!(steps["steps"][0]["provider"], "vercel");
    assert!(
        steps["providers"][0]["caveats"]
            .as_str()
            .unwrap()
            .contains("personal")
    );
    assert_eq!(steps["access_verified"], false);
}

#[test]
fn personal_plans_and_shared_compute_are_enforced() {
    let d = TempDir::new().unwrap();
    for id in ["private-app/tailscale", "code-check/vercel-sandbox"] {
        let out = run_isolated(
            &d,
            &[
                "systems",
                "plan",
                id,
                "--commercial",
                "--assume-empty",
                "--json",
            ],
        );
        assert_eq!(out.status.code(), Some(2));
        assert!(
            json_out(&out)["rejected"]
                .to_string()
                .contains("personal use only")
        );
    }
    let out = run_isolated(
        &d,
        &[
            "systems",
            "plan",
            "inference-job/modal/r2",
            "code-check/modal-check",
            "--assume-empty",
            "--load",
            "2",
            "--json",
        ],
    );
    let result = json_out(&out);
    let meter = result["meters"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["meter"] == "modal.eligible_compute_usd_month")
        .unwrap();
    assert_eq!(meter["demand"], 36.0);
    assert_eq!(meter["limit"], 30);
    assert!(
        result["rejected"]
            .to_string()
            .contains("modal.eligible_compute_usd_month")
    );
    assert_eq!(result["can_apply"], false);
}

#[cfg(unix)]
#[test]
fn web_tool_previews_leave_both_hosts_unchanged() {
    let d = TempDir::new().unwrap();
    for host in ["claude", "codex"] {
        fake(d.path(), host, r#"echo invoked > "$HOME/invoked"; exit 1"#);
    }
    for (id, url) in [
        ("search", "https://mcp.tavily.com/mcp/"),
        ("extract", "https://mcp.firecrawl.dev/v2/mcp-oauth"),
    ] {
        for host in ["codex", "claude"] {
            let out = host_cmd(&d, &["extend", id, "--host", host, "--json"]);
            let preview = json_out(&out);
            assert_eq!(preview["extension"]["url"], url);
            assert_eq!(preview["registration"], "would_register");
            assert_eq!(preview["auth_verified"], false);
        }
    }
    assert!(!d.path().join("a/.claude.json").exists());
    assert!(!d.path().join("c/config.toml").exists());
    assert!(!d.path().join("invoked").exists());
}

#[cfg(unix)]
#[test]
fn apify_inventory_only_lists_owned_actors_and_datasets() {
    let d = TempDir::new().unwrap();
    fake(
        d.path(),
        "apify",
        r#"
case "$*" in
  "actors ls --my --json"|"datasets ls --json") printf '[]' ;;
  *) exit 1 ;;
esac
"#,
    );
    let out = run_isolated(&d, &["inventory", "--provider", "apify", "--json"]);
    assert!(out.status.success());
    assert_eq!(json_out(&out)["results"].as_array().unwrap().len(), 2);
}

#[test]
fn mixed_start_matches_mcp_shares_accounts_and_replays_choices() {
    let dir = TempDir::new().unwrap();
    let args = [
        "start",
        "web",
        "postgres",
        "auth",
        "files",
        "--no-card",
        "--json",
    ];
    let plan = json_out(&run_isolated(&dir, &args));
    let c = &plan["composition"];
    assert!(c["compared"].as_u64().unwrap() > 1);
    assert_eq!(c["can_apply"], false);
    assert_eq!(plan["access_verified"], false);
    assert_eq!(plan["steps"].as_array().unwrap().len(), 2);
    assert!(
        plan["providers"]
            .as_array()
            .unwrap()
            .iter()
            .all(|p| p["card_required"] == false)
    );
    let meters = c["meters"].as_array().unwrap();
    for (key, n) in [
        ("supabase.active_projects", 1.0),
        ("supabase.transfer_gb_month", 2.0),
    ] {
        let meter = meters.iter().find(|m| m["meter"] == key).unwrap();
        assert_eq!(meter["demand"], n);
        assert!(meter["used"].is_null());
    }
    let rpc = |id, arguments| json!({"jsonrpc":"2.0","id":id,"method":"tools/call","params":{"name":"start_goal","arguments":arguments}});
    let replies = mcp_session(
        &dir,
        &["--catalog-only"],
        &[
            rpc(
                1,
                json!({"goal":"web + postgres, auth files","no_card":true}),
            ),
            rpc(2, json!({"goal":"web auth","check":true})),
            rpc(3, json!({"goal":"web auth","load":0})),
        ],
    );
    assert_eq!(replies[0]["result"]["structuredContent"], plan);
    assert_eq!(replies[1]["result"]["isError"], true);
    assert_eq!(replies[2]["result"]["isError"], true);

    for goal in [
        "file-portal",
        "voice-assistant flags",
        "web postgres auth files --no-card",
        "pipeline queue postgres=neon --load 2 --commercial",
    ] {
        let start = |command: &str| {
            json_out(&run_isolated(
                &dir,
                &command.split_whitespace().collect::<Vec<_>>(),
            ))
        };
        let result = start(&format!("start {goal} --json"));
        let pinned = &result["composition"];
        let preview = pinned["preview"]
            .as_str()
            .unwrap()
            .strip_prefix("stackpaca ")
            .unwrap();
        let again = start(preview);
        assert_eq!(again["composition"]["compared"], 1);
        assert_eq!(again["composition"]["workload"], pinned["workload"]);
        assert_eq!(again["composition"]["roles"], pinned["roles"]);
        assert_eq!(again["steps"], result["steps"]);
        let replay = mcp_session(
            &dir,
            &["--catalog-only"],
            &[rpc(1, pinned["start_goal_args"].clone())],
        );
        assert_eq!(replay[0]["result"]["structuredContent"], again, "{goal}");
    }
}

#[test]
fn start_excludes_ineligible_or_ambiguous_selections_before_setup() {
    let dir = TempDir::new().unwrap();
    for args in [
        "web provider/daytona",
        "web provider/gcp-iap",
        "web web-preview",
        "web storage=cloudflare-r2 --no-card",
        "api gpu --no-card",
        "api vpn=tailscale --commercial",
        "web maps --commercial",
        "web postgres=unknown",
        "auth login",
        "web system/neon",
        "web pipeline --load 1001",
        "api provider/unknown-id",
    ] {
        let cmd = format!("start {args} --json");
        let out = run_isolated(&dir, &cmd.split_whitespace().collect::<Vec<_>>());
        assert_eq!(out.status.code(), Some(1), "{cmd}");
        assert!(json_out(&out)["error"]["message"].is_string());
    }
    let large = json_out(&run_isolated(
        &dir,
        &[
            "start",
            "web postgres auth storage queue flags cms live",
            "--json",
        ],
    ));
    assert_eq!(large["composition"]["exhaustive"], false);
    assert!(
        large["composition"]["eligible_combinations"]
            .as_u64()
            .unwrap()
            > 512
    );
    assert_eq!(large["composition"]["roles"].as_array().unwrap().len(), 8);
    fs::create_dir(dir.path().join("providers.d")).unwrap();
    fs::write(dir.path().join("providers.d/local.toml"),"[[provider]]\nid='neon'\nname='custom'\ncategories=['postgres']\noffer='free-plan'\nsignup='https://example.com/'\n").unwrap();
    let out = run_isolated(&dir, &["start", "api", "postgres=neon", "--json"]);
    assert!(!out.status.success());
    let caps = json_out(&run_isolated(
        &dir,
        &["capabilities", "--provider", "neon", "--json"],
    ));
    assert_eq!(caps["managed"], false);
    assert_eq!(caps["live_usage"], false);
    let all = json_out(&run_isolated(&dir, &["capabilities", "--json"]));
    assert_eq!(all["managed"], json!(["cloudflare-d1"]));
    assert_eq!(all["live_usage"], json!(["aws", "cloudflare-d1"]));
    let fallback = json_out(&run_isolated(&dir, &["start", "web", "postgres", "--json"]));
    assert!(!fallback["goal"].as_str().unwrap().contains("=neon"));
    assert!(
        fallback["composition"]["excluded"]
            .to_string()
            .contains("local override")
    );
}

#[cfg(unix)]
#[test]
fn over_quota_mix_never_installs_or_contacts_a_provider() {
    let dir = TempDir::new().unwrap();
    for bin in ["npm", "wrangler", "brew"] {
        fake(
            dir.path(),
            bin,
            r#"echo unexpected >> "$STACKPACA_TEST_ARGS"; exit 1"#,
        );
    }
    let out = run_isolated(
        &dir,
        &[
            "start",
            "web",
            "postgres=neon",
            "storage=neon-object-storage",
            "--load",
            "2",
            "--install",
            "--check",
            "--json",
        ],
    );
    assert_eq!(out.status.code(), Some(2));
    let plan = json_out(&out);
    assert_eq!(plan["complete"], false);
    assert_eq!(plan["access_verified"], false);
    assert_eq!(plan["composition"]["decision"], "blocked");
    assert!(
        plan["composition"]["rejected"]
            .to_string()
            .contains("neon.transfer_gb_month")
    );
    assert!(plan["composition"]["install_command"].is_null());
    assert!(!dir.path().join("args.txt").exists());
}

#[cfg(unix)]
#[test]
fn mixed_start_installs_shared_cli_once_and_keeps_manual_gaps() {
    let d = TempDir::new().unwrap();
    fake(
        d.path(),
        "npm",
        r#"
[ "$*" = 'install -g wrangler' ] || exit 1
echo install >> "$STACKPACA_TEST_ARGS"
printf '#!/bin/sh\n[ "$*" = "whoami" ] || exit 1\necho check >> "$STACKPACA_TEST_ARGS"\n' > "$PATH/wrangler"
/bin/chmod +x "$PATH/wrangler"
"#,
    );
    let preview = json_out(&run_isolated(
        &d,
        &[
            "start",
            "pipeline",
            "queue=cloudflare-queues",
            "provider/novu",
            "--json",
        ],
    ));
    assert!(!d.path().join("args.txt").exists());
    let command = preview["composition"]["install_command"]
        .as_str()
        .unwrap()
        .split_whitespace()
        .skip(1)
        .collect::<Vec<_>>();
    let out = run_isolated(&d, &command);
    let result = json_out(&out);
    assert_eq!(result["steps"].as_array().unwrap().len(), 2);
    assert_eq!(result["steps"][0]["auth"], "ok");
    assert_eq!(result["steps"][1]["auth"], "manual");
    assert_eq!(result["access_verified"], false);
    assert!(
        result["composition"]["manual_inventory"]
            .to_string()
            .contains("novu")
    );
    assert_eq!(
        fs::read_to_string(d.path().join("args.txt")).unwrap(),
        "install\ncheck\n"
    );
    assert_eq!(out.status.code(), Some(2));
}
