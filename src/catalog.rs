//! Provider catalog: an embedded TOML file plus optional user files in `providers.d/`.
//!
//! The catalog describes offers, links and how to drive each provider's official CLI.
//! It is data, not proof of an account, an authenticated connection or a current price.
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

const BUILTIN: &str = include_str!("../catalog/providers.toml");

/// Allowed category tags with a short description, used for validation and `categories`.
pub const CATEGORIES: &[(&str, &str)] = &[
    ("gpu", "GPU or TPU compute"),
    ("cpu", "General CPU compute"),
    ("vps", "Virtual machines and VPS"),
    ("notebook", "Hosted Jupyter-style notebooks"),
    ("serverless", "Functions and serverless compute"),
    ("paas", "Application platforms"),
    ("static", "Static site hosting"),
    ("edge", "Edge compute"),
    ("container", "Container hosting"),
    ("kubernetes", "Managed Kubernetes"),
    ("database", "Managed databases (any kind)"),
    ("postgres", "PostgreSQL"),
    ("mysql", "MySQL-compatible"),
    ("sqlite", "SQLite-compatible"),
    ("redis", "Redis and Valkey"),
    ("nosql", "Document and wide-column databases"),
    ("vector", "Vector databases"),
    ("graph", "Graph databases"),
    ("timeseries", "Time-series databases"),
    ("analytics", "Analytics, warehouses and OLAP"),
    ("storage", "Storage (any kind)"),
    ("object-storage", "S3-style object storage"),
    ("drive", "Personal cloud drives (rclone-compatible)"),
    ("cdn", "CDN, image and media delivery"),
    ("dataset", "Dataset and artifact hosting"),
    ("ai-api", "AI inference APIs"),
    ("ml", "Machine-learning platforms and tooling"),
    ("tracking", "Experiment tracking and LLM observability"),
    ("vpc", "Virtual networks (VPC, VNet or VCN)"),
    ("private-endpoint", "Private service connectivity"),
    ("load-balancer", "Load balancing"),
    ("block-storage", "Persistent disks and block volumes"),
    ("registry", "Container and artifact registries"),
    ("workflow", "Durable execution and workflows"),
    ("preview", "Temporary development environments"),
    ("billing", "Usage, quota and cost reporting"),
    ("network", "Networking"),
    ("dns", "DNS hosting"),
    ("tunnel", "Tunnels to local services"),
    ("vpn", "Mesh VPN and zero trust"),
    ("monitoring", "Metrics and monitoring"),
    ("logging", "Log management"),
    ("errors", "Error tracking"),
    ("uptime", "Uptime and cron monitoring"),
    ("ci", "CI/CD"),
    ("email", "Transactional email and SMS"),
    ("auth", "Authentication"),
    ("queue", "Queues and messaging"),
    ("cron", "Scheduled jobs and workflows"),
    ("secrets", "Secrets management"),
    ("domain", "Free domains and subdomains"),
    ("sandbox", "Isolated code execution environments"),
    ("browser", "Remote browsers and browser automation"),
    ("devenv", "Cloud development environments and shells"),
    ("orchestration", "Multi-cloud orchestration tools"),
    ("search", "Search engines"),
    ("backup", "Backup storage"),
    ("streaming", "Streaming and event platforms"),
    ("realtime", "Live updates, chat and presence"),
    ("mqtt", "MQTT messaging for devices"),
    ("video", "WebRTC audio, video and voice agents"),
    ("cms", "Headless content management"),
    ("feature-flags", "Remote configuration and feature rollout"),
    ("notifications", "Multichannel product notifications"),
    ("maps", "Maps, tiles and location search"),
    ("bot-protection", "Bot checks for public forms"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Offer {
    /// Permanent free resources.
    AlwaysFree,
    /// A recurring weekly or monthly free quota.
    MonthlyFree,
    /// A free plan with limits.
    FreePlan,
    /// Free through an application, grant or research program.
    Application,
    /// Free for verified students.
    Student,
    /// No free tier, but low prices.
    CheapPaid,
    /// Usage-based billing.
    PayAsYouGo,
    /// One-time trial credits only; never counted as recurring capacity.
    Credits,
    /// A local tool that needs no cloud account.
    LocalTool,
    /// Temporary resources with automatic expiry.
    Ephemeral,
    /// A free component whose enclosing workload may still cost money.
    Component,
    /// Time-limited beta pricing.
    Beta,
}

impl Offer {
    pub const ALL: [Offer; 12] = [
        Offer::AlwaysFree,
        Offer::MonthlyFree,
        Offer::FreePlan,
        Offer::Application,
        Offer::Student,
        Offer::CheapPaid,
        Offer::PayAsYouGo,
        Offer::Credits,
        Offer::LocalTool,
        Offer::Ephemeral,
        Offer::Component,
        Offer::Beta,
    ];
    pub fn as_str(self) -> &'static str {
        match self {
            Offer::AlwaysFree => "always-free",
            Offer::MonthlyFree => "monthly-free",
            Offer::FreePlan => "free-plan",
            Offer::Application => "application",
            Offer::Student => "student",
            Offer::CheapPaid => "cheap-paid",
            Offer::PayAsYouGo => "pay-as-you-go",
            Offer::Credits => "credits",
            Offer::LocalTool => "local-tool",
            Offer::Ephemeral => "ephemeral",
            Offer::Component => "component",
            Offer::Beta => "beta",
        }
    }
    pub fn parse(value: &str) -> Option<Offer> {
        Offer::ALL
            .into_iter()
            .find(|o| o.as_str().eq_ignore_ascii_case(value))
    }
    /// A recurring free allowance that does not depend on trial credits.
    pub fn is_free(self) -> bool {
        matches!(
            self,
            Offer::AlwaysFree | Offer::MonthlyFree | Offer::FreePlan
        )
    }
    /// Ranking weight used by `find`: recurring free offers first, trial credits last.
    pub fn weight(self) -> i32 {
        match self {
            Offer::AlwaysFree | Offer::MonthlyFree => 6,
            Offer::FreePlan | Offer::LocalTool => 5,
            Offer::Application | Offer::Student => 2,
            Offer::CheapPaid => 2,
            Offer::PayAsYouGo => 1,
            Offer::Credits | Offer::Ephemeral | Offer::Component | Offer::Beta => 0,
        }
    }
}

impl std::fmt::Display for Offer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Provider {
    pub id: String,
    pub name: String,
    pub categories: Vec<String>,
    pub offer: Offer,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub free_tier: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price_from: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub caveats: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_required: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hq: Option<String>,
    pub signup: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pricing: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub docs: Option<String>,
    /// Account owner for product entries, e.g. `cloudflare` for `cloudflare-r2`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    /// rclone backend type for storage services.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rclone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api: Option<Api>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cli: Option<Cli>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confidence: Option<String>,
    /// Date the offer was last checked against the provider's own pages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verified: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Api {
    pub base_url: String,
    #[serde(default)]
    pub openai_compatible: bool,
    /// Environment variable that conventionally holds the key. stackpaca never stores it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_env: Option<String>,
    /// Read-only GET path used to check that a key works, e.g. `/models`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub models_path: Option<String>,
    /// How to send the key: `bearer` (default) or `x-api-key`, `x-goog-api-key`, etc.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auth_header: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cli {
    pub bin: String,
    /// Installation methods: brew, cask, pip, npm, script, cargo, go.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub install: BTreeMap<String, String>,
    /// Arguments of the interactive login command.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub login: Vec<String>,
    /// Arguments of a read-only command that succeeds only when authenticated.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub whoami: Vec<String>,
    /// Output text that means "not authenticated" even when the exit status is 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub whoami_fail: Option<String>,
    /// Read-only list queries used by `inventory`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inventory: Vec<Query>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Query {
    pub resource: String,
    pub args: Vec<String>,
    /// The output must be JSON; anything else (such as a prompt) counts as a failure.
    #[serde(default)]
    pub json: bool,
    #[serde(default)]
    pub expect_array: bool,
    /// Run once per item of an earlier query's JSON array, substituting `{item}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub each: Option<Each>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Each {
    pub from: String,
    pub field: String,
}

#[derive(Deserialize)]
struct File {
    #[serde(default)]
    provider: Vec<Provider>,
}

pub struct Catalog {
    pub providers: Vec<Provider>,
    /// User files that were loaded, for `doctor`.
    pub user_files: Vec<String>,
    pub overrides: BTreeSet<String>,
}

impl Catalog {
    /// Load the built-in catalog and merge `*.toml` files from `extra_dir`, if it exists.
    /// A user entry with an existing id replaces the built-in one.
    pub fn load(extra_dir: Option<&Path>) -> Result<Catalog, String> {
        let builtin: File =
            toml::from_str(BUILTIN).map_err(|e| format!("Built-in catalog is invalid: {e}"))?;
        let mut providers = builtin.provider;
        let mut user_files = Vec::new();
        let mut overrides = BTreeSet::new();
        if let Some(dir) = extra_dir
            && let Ok(entries) = fs::read_dir(dir)
        {
            let mut paths: Vec<_> = entries
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.extension().is_some_and(|x| x == "toml"))
                .collect();
            paths.sort();
            for path in paths {
                let text = fs::read_to_string(&path)
                    .map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
                let file: File = toml::from_str(&text)
                    .map_err(|e| format!("Invalid provider file {}: {e}", path.display()))?;
                for p in file.provider {
                    overrides.insert(p.id.clone());
                    match providers.iter_mut().find(|x| x.id == p.id) {
                        Some(existing) => *existing = p,
                        None => providers.push(p),
                    }
                }
                user_files.push(path.display().to_string());
            }
        }
        let catalog = Catalog {
            providers,
            user_files,
            overrides,
        };
        let problems = catalog.validate();
        if !problems.is_empty() {
            return Err(format!("Catalog problems:\n  {}", problems.join("\n  ")));
        }
        Ok(catalog)
    }

    pub fn trusted(&self, p: &Provider) -> bool {
        !self.overrides.contains(&p.id)
            || std::env::var("STACKPACA_TRUST_EXTENSIONS").as_deref() == Ok("1")
    }
    pub fn setup_provider<'a>(&'a self, p: &'a Provider) -> &'a Provider {
        self.auth_provider(p)
            .filter(|a| {
                a.cli.is_some()
                    && (p.cli.is_none()
                        || p.cli.as_ref().map(|c| &c.bin) == a.cli.as_ref().map(|c| &c.bin))
            })
            .unwrap_or(p)
    }
    pub fn auth_provider<'a>(&'a self, p: &'a Provider) -> Option<&'a Provider> {
        if crate::inventory::has_auth_check(p) {
            Some(p)
        } else {
            p.parent
                .as_deref()
                .and_then(|id| self.find(id))
                .filter(|a| crate::inventory::has_auth_check(a))
        }
    }
    /// Find by id, then by CLI executable name (so `stackpaca wrangler` also works).
    pub fn find(&self, id: &str) -> Option<&Provider> {
        self.providers
            .iter()
            .find(|p| p.id.eq_ignore_ascii_case(id))
            .or_else(|| {
                self.providers
                    .iter()
                    .find(|p| p.cli.as_ref().is_some_and(|c| c.bin == id))
            })
    }

    pub fn get(&self, id: &str) -> Result<&Provider, String> {
        self.find(id).ok_or_else(|| {
            let mut near: Vec<&str> = self
                .providers
                .iter()
                .filter(|p| p.id.contains(&id.to_ascii_lowercase()) || id.contains(&p.id))
                .map(|p| p.id.as_str())
                .take(5)
                .collect();
            near.sort();
            if near.is_empty() {
                format!("Unknown provider '{id}'. Run `stackpaca find <words>` or `stackpaca providers`.")
            } else {
                format!("Unknown provider '{id}'. Did you mean: {}?", near.join(", "))
            }
        })
    }

    pub fn validate(&self) -> Vec<String> {
        let mut problems = Vec::new();
        let known: BTreeSet<&str> = CATEGORIES.iter().map(|(c, _)| *c).collect();
        let mut ids = BTreeSet::new();
        for p in &self.providers {
            if !ids.insert(p.id.as_str()) {
                problems.push(format!("duplicate id '{}'", p.id));
            }
            if p.id.is_empty()
                || p.id.starts_with('-')
                || p.id.ends_with('-')
                || p.id.contains("--")
                || !p
                    .id
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            {
                problems.push(format!("id '{}' must be lowercase kebab-case", p.id));
            }
            if RESERVED.contains(&p.id.as_str()) {
                problems.push(format!("id '{}' collides with a stackpaca command", p.id));
            }
            if p.categories.is_empty() {
                problems.push(format!("{}: no categories", p.id));
            }
            for c in &p.categories {
                if !known.contains(c.as_str()) {
                    problems.push(format!("{}: unknown category '{c}'", p.id));
                }
            }
            // Merged research can repeat a limit with different wording or punctuation.
            let mut lines = BTreeSet::new();
            for line in &p.free_tier {
                let key: String = line
                    .chars()
                    .filter(|c| c.is_alphanumeric())
                    .flat_map(char::to_lowercase)
                    .collect();
                if !lines.insert(key) {
                    problems.push(format!("{}: duplicate free_tier line '{line}'", p.id));
                }
            }
            for url in [Some(&p.signup), p.pricing.as_ref(), p.docs.as_ref()]
                .into_iter()
                .flatten()
                .chain(p.sources.iter())
                .chain(p.api.iter().map(|a| &a.base_url))
            {
                if !url.starts_with("https://") {
                    problems.push(format!("{}: URL must use https: {url}", p.id));
                }
            }
            if let Some(cli) = &p.cli {
                if cli.bin.is_empty() || cli.bin.contains(['/', ' ']) {
                    problems.push(format!("{}: invalid CLI executable '{}'", p.id, cli.bin));
                }
                let mut prior = BTreeSet::new();
                for q in &cli.inventory {
                    if let Some(each) = &q.each
                        && (!prior.contains(&each.from)
                            || each.field.is_empty()
                            || !q.args.iter().any(|arg| arg.contains("{item}")))
                    {
                        problems.push(format!(
                            "{}: invalid inventory dependency for {}",
                            p.id, q.resource
                        ));
                    }
                    if !prior.insert(q.resource.clone()) || q.resource.is_empty() {
                        problems.push(format!(
                            "{}: duplicate or empty inventory resource {}",
                            p.id, q.resource
                        ));
                    }
                    if q.args.is_empty() {
                        problems.push(format!("{}: inventory '{}' has no args", p.id, q.resource));
                    }
                }
            }
        }
        for p in &self.providers {
            if let Some(parent) = &p.parent
                && (!ids.contains(parent.as_str())
                    || self.find(parent).is_some_and(|a| a.parent.is_some()))
            {
                problems.push(format!("{}: unknown parent '{parent}'", p.id));
            }
        }
        problems
    }

    /// The id whose account state applies to this entry.
    pub fn account_id<'a>(&'a self, p: &'a Provider) -> &'a str {
        p.parent.as_deref().unwrap_or(&p.id)
    }
}

/// Subcommand names that a provider id must not shadow.
pub const RESERVED: &[&str] = &[
    "providers",
    "catalog",
    "ls",
    "find",
    "info",
    "categories",
    "signup",
    "account",
    "connect",
    "doctor",
    "status",
    "setup",
    "login",
    "inventory",
    "exec",
    "inspect",
    "estimate",
    "mcp",
    "agent",
    "help",
    "plan",
    "capabilities",
    "usage",
    "apply",
    "destroy",
    "verify",
    "operation",
    "cleanup",
    "skill",
    "systems",
    "init",
    "guide",
    "start",
    "extend",
    "deploy",
    "new",
];

/// Words that expand to category tags in `find` queries.
const SYNONYMS: &[(&str, &[&str])] = &[
    ("vnet", &["vpc"]),
    ("vcn", &["vpc"]),
    ("subnet", &["vpc"]),
    ("subnets", &["vpc"]),
    ("volume", &["block-storage"]),
    ("disks", &["block-storage"]),
    ("disksnapshot", &["backup"]),
    ("db", &["database"]),
    ("databases", &["database"]),
    ("sql", &["postgres", "mysql", "sqlite"]),
    ("pg", &["postgres"]),
    ("postgresql", &["postgres"]),
    ("kv", &["redis", "nosql"]),
    ("valkey", &["redis"]),
    ("mongo", &["nosql"]),
    ("document", &["nosql"]),
    ("vm", &["vps"]),
    ("vms", &["vps"]),
    ("server", &["vps"]),
    ("servers", &["vps"]),
    ("machine", &["vps", "cpu"]),
    ("hosting", &["paas", "static", "serverless", "container"]),
    ("host", &["paas", "static", "serverless", "container"]),
    ("website", &["static", "paas"]),
    ("site", &["static"]),
    ("app", &["paas", "container"]),
    ("functions", &["serverless"]),
    ("lambda", &["serverless"]),
    ("docker", &["container"]),
    ("k8s", &["kubernetes"]),
    ("s3", &["object-storage"]),
    ("bucket", &["object-storage"]),
    ("buckets", &["object-storage"]),
    ("files", &["storage", "drive"]),
    ("disk", &["storage"]),
    ("llm", &["ai-api"]),
    ("llms", &["ai-api"]),
    ("inference", &["ai-api"]),
    ("api", &["ai-api"]),
    ("embeddings", &["ai-api"]),
    ("chat", &["ai-api"]),
    ("training", &["gpu", "notebook"]),
    ("finetune", &["gpu"]),
    ("fine-tune", &["gpu"]),
    ("fine-tuning", &["gpu"]),
    ("cuda", &["gpu"]),
    ("tpu", &["gpu"]),
    ("jupyter", &["notebook"]),
    ("colab", &["notebook"]),
    ("experiments", &["tracking"]),
    ("observability", &["monitoring", "logging", "tracking"]),
    ("logs", &["logging"]),
    ("metrics", &["monitoring"]),
    ("alerts", &["uptime", "monitoring"]),
    ("smtp", &["email"]),
    ("mail", &["email"]),
    ("login", &["auth"]),
    ("oauth", &["auth"]),
    ("scheduler", &["cron"]),
    ("jobs", &["cron", "queue"]),
    ("vpn", &["vpn"]),
    ("tailnet", &["vpn"]),
    ("sandboxes", &["sandbox"]),
    ("browsers", &["browser"]),
    ("websocket", &["realtime"]),
    ("websockets", &["realtime"]),
    ("webrtc", &["video"]),
    ("iot", &["mqtt"]),
    ("flags", &["feature-flags"]),
    ("headless", &["browser"]),
    ("ide", &["devenv"]),
    ("shell", &["devenv"]),
    ("codespaces", &["devenv"]),
    ("warehouse", &["analytics"]),
    ("olap", &["analytics"]),
];

const LLM_HINTS: &[&str] = &[
    "llm",
    "gpt",
    "llama",
    "qwen",
    "gemma",
    "deepseek",
    "glm",
    "mistral",
    "kimi",
    "token",
    "rpm",
    "rpd",
    "chat",
    "completion",
];

/// Query words whose synonym tag is broad, and free-tier words that show a real match.
const HINTS: &[(&str, &[&str])] = &[
    ("llm", LLM_HINTS),
    ("llms", LLM_HINTS),
    ("api", LLM_HINTS),
    ("inference", LLM_HINTS),
    ("chat", LLM_HINTS),
];

/// Words ignored by `find` because nearly every entry matches them.
const STOPWORDS: &[&str] = &[
    "free",
    "cheap",
    "a",
    "an",
    "the",
    "for",
    "to",
    "of",
    "with",
    "and",
    "or",
    "my",
    "me",
    "i",
    "need",
    "want",
    "best",
    "good",
    "find",
    "some",
    "on",
    "in",
    "tier",
    "plan",
    "service",
    "services",
    "cloud",
    "provider",
    "providers",
    "hosted",
    "managed",
    "online",
];

pub struct Match<'a> {
    pub provider: &'a Provider,
    pub score: i32,
}

/// Rank providers for a free-text query. `boost` adds per-provider readiness bonuses.
pub fn search<'a>(
    catalog: &'a Catalog,
    query: &str,
    boost: impl Fn(&Provider) -> i32,
) -> Vec<Match<'a>> {
    let words: Vec<String> = query
        .split(|c: char| c.is_whitespace() || c == ',')
        .map(|w| w.trim().to_ascii_lowercase())
        .filter(|w| !w.is_empty() && !STOPWORDS.contains(&w.as_str()))
        .collect();
    // "object storage" and "ai api" name hyphenated categories.
    let mut merged: Vec<String> = Vec::new();
    for word in words {
        if let Some(last) = merged.last_mut() {
            let joined = format!("{last}-{word}");
            if CATEGORIES.iter().any(|(c, _)| *c == joined) {
                *last = joined;
                continue;
            }
        }
        merged.push(word);
    }
    let words = merged;
    let mut matches = Vec::new();
    for p in &catalog.providers {
        let name = p.name.to_ascii_lowercase();
        let text = format!(
            "{} {} {} {}",
            p.free_tier.join(" "),
            p.caveats,
            p.price_from.as_deref().unwrap_or(""),
            p.hq.as_deref().unwrap_or("")
        )
        .to_ascii_lowercase();
        let free = p.free_tier.join(" ").to_ascii_lowercase();
        let mut relevance = 0;
        for word in &words {
            let mut best = 0;
            if p.id == *word || name == *word {
                best = best.max(12);
            } else if p.id.contains(word.as_str()) || name.contains(word.as_str()) {
                best = best.max(7);
            }
            if p.categories.iter().any(|c| c == word) {
                best = best.max(8);
            }
            let synonym = SYNONYMS.iter().any(|(w, tags)| {
                w == word && p.categories.iter().any(|c| tags.contains(&c.as_str()))
            });
            if synonym {
                best = best.max(6);
            }
            let direct = p.categories.iter().any(|c| c == word);
            let in_name = p.id.contains(word.as_str()) || name.contains(word.as_str());
            let mentioned = text.contains(word.as_str());
            if best == 0 && mentioned {
                best = 2;
            } else if direct && best < 12 && in_name {
                // A tag match the product is named for ("Redis Cloud" vs any key-value store).
                best += 3;
            } else if direct && best < 12 && mentioned {
                best += 2;
            } else if synonym
                && best < 12
                && let Some((_, hints)) = HINTS.iter().find(|(w, _)| w == word)
                && hints.iter().any(|h| free.contains(h))
            {
                // "llm" matches every AI API; prefer free tiers that actually name LLMs.
                best += 3;
            }
            relevance += best;
        }
        if relevance == 0 && !words.is_empty() {
            continue;
        }
        // Offers only seen in secondary sources rank below confirmed ones.
        let doubt = if p.confidence.as_deref() == Some("unverified") {
            2
        } else {
            0
        };
        let score = relevance + p.offer.weight() + boost(p) - doubt;
        matches.push(Match { provider: p, score });
    }
    matches.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| a.provider.id.cmp(&b.provider.id))
    });
    matches
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_catalog_is_valid() {
        let catalog = Catalog::load(None).unwrap();
        assert!(catalog.providers.len() >= 50, "{}", catalog.providers.len());
        assert!(catalog.validate().is_empty());
    }

    #[test]
    fn search_prefers_matching_free_offers() {
        let catalog = Catalog::load(None).unwrap();
        let results = search(&catalog, "free postgres", |_| 0);
        assert!(!results.is_empty());
        assert!(
            results[0]
                .provider
                .categories
                .iter()
                .any(|c| c == "postgres")
        );
        let gpu = search(&catalog, "gpu", |_| 0);
        assert!(gpu.iter().all(|m| {
            m.provider.categories.iter().any(|c| c == "gpu")
                || m.provider.name.to_ascii_lowercase().contains("gpu")
                || m.provider
                    .free_tier
                    .join(" ")
                    .to_ascii_lowercase()
                    .contains("gpu")
                || m.provider.caveats.to_ascii_lowercase().contains("gpu")
                || m.provider
                    .price_from
                    .as_deref()
                    .unwrap_or("")
                    .to_ascii_lowercase()
                    .contains("gpu")
        }));
    }

    #[test]
    fn find_accepts_cli_names() {
        let catalog = Catalog::load(None).unwrap();
        assert_eq!(catalog.find("wrangler").unwrap().id, "cloudflare");
        assert_eq!(catalog.find("hcloud").unwrap().id, "hetzner");
    }

    fn top(catalog: &Catalog, query: &str, n: usize) -> Vec<String> {
        search(catalog, query, |_| 0)
            .into_iter()
            .take(n)
            .map(|m| m.provider.id.clone())
            .collect()
    }

    #[test]
    fn search_ranks_specific_matches_first() {
        let catalog = Catalog::load(None).unwrap();
        // Named products beat generic tag matches.
        assert_eq!(top(&catalog, "redis", 1), ["redis-cloud"]);
        // Multi-word categories are recognised.
        assert!(top(&catalog, "object storage", 5).contains(&"b2".to_string()));
        // LLM queries prefer free tiers that name models over other AI APIs.
        let llm = top(&catalog, "free llm api", 6);
        for id in ["google-ai-studio", "groq"] {
            assert!(llm.contains(&id.to_string()), "{llm:?}");
        }
    }
}
