//! Install, login and verification steps for a provider's official CLI.
use crate::{catalog::Provider, runner};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Plan {
    pub provider: String,
    pub name: String,
    pub signup: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub docs: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cli: Option<String>,
    pub installed: bool,
    /// The install command stackpaca would run with `setup --run`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub install: Option<Vec<String>>,
    /// Every documented install method, for display.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub install_options: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub login: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verify: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key_env: Option<String>,
    pub notes: Vec<String>,
}

fn has(tool: &str) -> bool {
    runner::which(tool).is_some()
}

/// Turn one catalog install entry into argv, if the needed package manager exists.
fn command_for(method: &str, package: &str) -> Option<Vec<String>> {
    let v = |parts: &[&str]| Some(parts.iter().map(|s| s.to_string()).collect());
    match method {
        "brew" if has("brew") => v(&["brew", "install", package]),
        "cask" if has("brew") => v(&["brew", "install", "--cask", package]),
        "pip" if has("uv") => v(&["uv", "tool", "install", package]),
        "pip" if has("pipx") => v(&["pipx", "install", package]),
        "pip" if has("python3") => v(&["python3", "-m", "pip", "install", "--user", package]),
        "npm" if has("npm") => v(&["npm", "install", "-g", package]),
        "cargo" if has("cargo") => v(&["cargo", "install", "--locked", package]),
        "go" if has("go") => v(&["go", "install", &format!("{package}@latest")]),
        // Official install scripts are run with `sh` only after the user sees the URL.
        "script"
            if package.starts_with("https://")
                && !package.contains(['\'', '"', ' ', '`', '$', ';', '|', '&'])
                && has("curl")
                && has("sh") =>
        {
            v(&["sh", "-c", &format!("curl -fsSL '{package}' | sh")])
        }
        _ => None,
    }
}

fn describe(method: &str, package: &str) -> String {
    match method {
        "brew" => format!("brew install {package}"),
        "cask" => format!("brew install --cask {package}"),
        "pip" => format!("pipx install {package}  (or uv tool install / pip install)"),
        "npm" => format!("npm install -g {package}"),
        "cargo" => format!("cargo install --locked {package}"),
        "go" => format!("go install {package}@latest"),
        "script" => format!("curl -fsSL {package} | sh"),
        other => format!("{other}: {package}"),
    }
}

const PREFERENCE: &[&str] = &["brew", "cask", "pip", "npm", "cargo", "go", "script"];

pub fn plan(p: &Provider) -> Plan {
    let mut plan = Plan {
        provider: p.id.clone(),
        name: p.name.clone(),
        signup: p.signup.clone(),
        docs: p.docs.clone(),
        cli: None,
        installed: false,
        install: None,
        install_options: Vec::new(),
        login: None,
        verify: None,
        api_key_env: p.api.as_ref().and_then(|a| a.key_env.clone()),
        notes: Vec::new(),
    };
    if let Some(cli) = &p.cli {
        plan.cli = Some(cli.bin.clone());
        plan.installed = runner::which(&cli.bin).is_some();
        let mut methods: Vec<(&String, &String)> = cli.install.iter().collect();
        methods.sort_by_key(|(m, _)| PREFERENCE.iter().position(|x| x == m).unwrap_or(99));
        plan.install_options = methods.iter().map(|(m, pkg)| describe(m, pkg)).collect();
        if !plan.installed {
            plan.install = methods.iter().find_map(|(m, pkg)| command_for(m, pkg));
            if plan.install.is_none() {
                plan.notes.push(format!(
                    "No supported installer found for {}; follow the provider documentation.",
                    cli.bin
                ));
            }
        }
        let with_bin = |args: &[String]| {
            let mut v = vec![cli.bin.clone()];
            v.extend(args.iter().cloned());
            v
        };
        if !cli.login.is_empty() {
            plan.login = Some(with_bin(&cli.login));
        }
        if !cli.whoami.is_empty() {
            plan.verify = Some(with_bin(&cli.whoami));
        }
    } else {
        plan.notes
            .push("No CLI adapter: use the web console.".into());
    }
    if let Some(var) = &plan.api_key_env {
        plan.notes.push(format!(
            "If API access is needed, use a secret manager to supply {var}. Prefer interactive login where supported. Never paste keys into chat or commit them."
        ));
    }
    if p.cli.as_ref().is_some_and(|c| c.login.is_empty()) {
        plan.notes.push(
            "No login command is catalogued; authenticate as described in the provider's CLI documentation."
                .into(),
        );
    }
    plan
}

pub fn print(plan: &Plan) {
    println!("{} ({})", plan.name, plan.provider);
    println!("  1. Account:  {}", plan.signup);
    match (&plan.cli, plan.installed) {
        (Some(bin), true) => println!("  2. CLI:      {bin} is installed"),
        (Some(bin), false) => {
            println!("  2. Install:  {bin}");
            for option in &plan.install_options {
                println!("               {option}");
            }
        }
        (None, _) => println!("  2. CLI:      none (console only)"),
    }
    if let Some(login) = &plan.login {
        println!("  3. Login:    {}", login.join(" "));
    }
    if let Some(verify) = &plan.verify {
        println!("  4. Verify:   {}", verify.join(" "));
    }
    if let Some(docs) = &plan.docs {
        println!("  Docs:        {docs}");
    }
    for note in &plan.notes {
        println!("  Note: {note}");
    }
}
