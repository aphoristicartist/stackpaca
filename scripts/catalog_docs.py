"""Refresh the Markdown and interactive directories from catalog/providers.toml.

Usage (from the repository root): python3 scripts/catalog_docs.py
"""
import collections
import json
import math
import re
import tomllib
from pathlib import Path
from urllib.parse import urlsplit

root = Path(__file__).resolve().parent.parent
providers = tomllib.load(open(root / "catalog" / "providers.toml", "rb"))["provider"]
out = root / "research"

# Primary section for each entry: its first category mapped onto a short list of groups.
GROUPS = [
    ("GPU and ML compute", {"gpu", "notebook"}),
    ("AI inference APIs", {"ai-api"}),
    ("VPS and virtual machines", {"vps", "cpu"}),
    ("App hosting, serverless and containers", {"paas", "serverless", "container", "kubernetes", "edge", "static"}),
    ("Code sandboxes and remote browsers", {"sandbox", "browser"}),
    ("Databases", {"database", "postgres", "mysql", "sqlite", "redis", "nosql", "vector", "graph", "timeseries", "search", "analytics"}),
    ("Storage, drives and datasets", {"block-storage", "storage", "object-storage", "drive", "backup", "dataset", "cdn"}),
    ("Networking, DNS and tunnels", {"vpc", "load-balancer", "private-endpoint", "network", "dns", "tunnel", "vpn", "domain"}),
    ("Monitoring, logs and experiment tracking", {"monitoring", "logging", "errors", "uptime", "tracking"}),
    ("Realtime, video and device messaging", {"realtime", "video", "mqtt"}),
    ("Content, maps and application features", {"cms", "maps", "feature-flags", "notifications", "bot-protection"}),
    ("Developer services", {"workflow", "preview", "registry", "streaming", "billing", "ci", "devenv", "cron", "queue", "email", "auth", "orchestration"}),
]


def group_of(p):
    cats = p["categories"]
    for cat in cats:
        for title, tags in GROUPS:
            if cat in tags:
                return title
    return "GPU and ML compute" if "ml" in cats else "Other"


def cell(text, limit=160):
    text = " ".join(str(text).split()).replace("|", "\\|")
    return text if len(text) <= limit else text[: limit - 1].rstrip() + "…"


ORDER = {o: i for i, o in enumerate(
    ["always-free", "monthly-free", "free-plan", "local-tool", "application", "student", "cheap-paid", "pay-as-you-go", "credits", "component", "ephemeral", "beta"])}
by_group = collections.defaultdict(list)
for p in providers:
    by_group[group_of(p)].append(p)

offers = collections.Counter(p["offer"] for p in providers)
with_cli = sum(1 for p in providers if p.get("cli"))
roots = sum(1 for p in providers if not p.get("parent"))
lines = [
    "# Provider catalog snapshot",
    "",
    f"Stackpaca lists **{len(providers)} entries across {roots} provider groups** from `catalog/providers.toml`. It can run official CLIs for {with_cli} entries. "
    f"Most recent check {max(p.get('verified', '') for p in providers)}. Confirm current limits on each provider's pricing page. "
    "`stackpaca providers`, `stackpaca find` and `stackpaca info <id>` show the same data with your local account state.",
    "",
    "Offer counts: " + ", ".join(f"`{o}` {offers[o]}" for o in sorted(offers, key=lambda o: ORDER.get(o, 99))) + ".",
    "",
    "Confidence: `verified` = checked on the provider's own page; `likely` = official page partly blocked or indirect; `unverified` = secondary sources only.",
    "",
]
for title, _ in GROUPS + [("Other", set())]:
    items = sorted(by_group.get(title, []), key=lambda p: (ORDER.get(p["offer"], 99), p["id"]))
    if not items:
        continue
    lines += [f"## {title} ({len(items)})", "", "| ID | Provider | Offer | Free tier / price | Card | CLI | Confidence |", "|---|---|---|---|---|---|---|"]
    for p in items:
        free = "; ".join(p.get("free_tier", [])[:2]) or p.get("price_from", "")
        card = {True: "yes", False: "no"}.get(p.get("card_required"), "?")
        cli = f"`{p['cli']['bin']}`" if p.get("cli") else ""
        link = p.get("pricing") or p.get("signup")
        lines.append(
            f"| `{p['id']}` | [{cell(p['name'], 60)}]({link}) | {p['offer']} | {cell(free)} | {card} | {cli} | {p.get('confidence', '')} |")
    lines.append("")
(out / "catalog.md").write_text("\n".join(lines))

print(f"research/catalog.md: {len(providers)} entries across {roots} provider groups")


def directory_entry(p):
    # Only ship public fields. Never read machine configuration, provider overrides
    # or the user's installed binaries when producing the shareable HTML.
    fields = ("id", "name", "parent", "offer", "categories", "free_tier", "caveats",
              "card_required", "signup", "docs", "pricing", "confidence", "verified")
    row = {key: p[key] for key in fields if key in p}
    for key in ("signup", "pricing", "docs"):
        url = urlsplit(row.get(key, ""))
        if key in row and (url.scheme != "https" or not url.hostname or url.username):
            raise ValueError(f"Invalid {key} for {p['id']}")
    if cli := p.get("cli"):
        row["cli"] = cli["bin"]
        if cli.get("login"):
            row["login"] = True
    return row


page = out / "how-it-works.html"
before, marker, tail = page.read_text().partition('<script type="application/json" id="catalog">')
_, end, after = tail.partition("</script>")
if not marker or not end:
    raise ValueError("Missing embedded directory in research/how-it-works.html")
rows = [json.dumps(directory_entry(p), ensure_ascii=False, separators=(",", ":"))
        for p in providers]
snapshot = "[\n" + ",\n".join(rows).replace("<", "\\u003c") + "\n]"
html = before + marker + snapshot + end + after
book = tomllib.load(open(root / "catalog" / "systems.toml", "rb"))
roles = {name: [book["parts"][key]["provider"] for key in options]
         for name, options in book["roles"].items()}
designs = sum(math.prod(map(len, item["slots"])) for item in book["system"])
html = re.sub(r"\b\d+ designs\b", f"{designs} designs", html)
html = re.sub(r"\b\d+ system families\b", f"{len(book['system'])} system families", html)
role_data = json.dumps(roles, separators=(",", ":")).replace("<", "\\u003c")
html, count = re.subn(r'(<script type="application/json" id="roleOptions">).*?(</script>)',
                      lambda m: m[1] + role_data + m[2], html, flags=re.S)
if count != 1:
    raise ValueError("Expected one role menu in research/how-it-works.html")
page.write_text(html)
print(f"research/how-it-works.html: {len(rows)} entries")
