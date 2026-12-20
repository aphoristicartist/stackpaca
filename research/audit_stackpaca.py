"""Offline observations for the v0.2 review. Build with cargo build --locked first.

Run on Unix with Python 3.11+. Uses the checked-out binary with a temporary
HOME, config and isolated PATH containing only a fake provider executable.
No live account, API key, provider CLI or LLM is used. Outputs JSON.
"""
from collections import Counter
import json
from pathlib import Path
import subprocess
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]
BINARY = ROOT / "target/debug/stackpaca"
RECURRING = {"always-free", "monthly-free", "free-plan"}


def has_auth(p):
    api = p.get("api", {})
    return bool(p.get("cli", {}).get("whoami") or (api.get("key_env") and api.get("models_path")))


def count(rows):
    recurring = [p for p in rows if p["offer"] in RECURRING]
    inventory = [p for p in rows if p.get("cli", {}).get("inventory")]
    return {
        "entries": len(rows),
        "recurring_label": len(recurring),
        "cli": sum(bool(p.get("cli")) for p in rows),
        "direct_auth": sum(map(has_auth, rows)),
        "inventory": len(inventory),
        "recurring_with_inventory": sum(p["offer"] in RECURRING for p in inventory),
        "recurring_with_both": sum(p["offer"] in RECURRING and has_auth(p) for p in inventory),
    }


def observe(directory):
    config = directory / "test.toml"
    env = {"HOME": str(directory), "STACKPACA_CONFIG": str(config), "PATH": str(directory)}

    def run(*args, stdin=""):
        return subprocess.run([BINARY, *args], env=env, cwd=directory, input=stdin,
                              capture_output=True, text=True, timeout=15, check=False)

    def output(*args):
        result = run(*args, "--json")
        if result.returncode not in (0, 2) or not result.stdout:
            raise RuntimeError(f"{args} failed with exit {result.returncode}")
        return json.loads(result.stdout)

    def call(name, arguments, read_only):
        messages = [
            {"id": 1, "method": "initialize",
             "params": {"protocolVersion": "2025-11-25", "capabilities": {},
                        "clientInfo": {"name": "audit", "version": "1"}}},
            {"method": "notifications/initialized"},
            {"id": 2, "method": "tools/call", "params": {"name": name, "arguments": arguments}},
        ]
        stdin = "".join(json.dumps(dict(m, jsonrpc="2.0")) + "\n" for m in messages)
        flags = ["--read-only"] if read_only else []
        result = run("mcp", *flags, stdin=stdin)
        result.check_returncode()
        return next(row for row in map(json.loads, result.stdout.splitlines()) if row.get("id") == 2)

    catalog = tomllib.loads((ROOT / "catalog/providers.toml").read_text(encoding="utf8"))["provider"]
    ids = {p["id"] for p in catalog}
    built = output("providers")["providers"]
    if ids != {p["id"] for p in built}:
        raise RuntimeError("Catalog IDs differ. Rebuild with cargo build --locked.")
    categories = [item["category"] for item in output("categories")["categories"]]
    recurring = [p for p in catalog if p["offer"] in RECURRING]
    queries = [q for p in catalog for q in p.get("cli", {}).get("inventory", [])]
    result = {
        "total": count(catalog),
        "parents_absent": sum("parent" not in p for p in catalog),
        "categories": len(categories),
        "offers": Counter(p["offer"] for p in catalog),
        "recurring_confidence": Counter(p.get("confidence", "unknown") for p in recurring),
        "recurring_card_unknown": sum("card_required" not in p for p in recurring),
        "inventory_queries": len(queries),
        "json_required": sum(bool(q.get("json")) for q in queries),
        "by_category": {tag: count([p for p in catalog if tag in p["categories"]])
                        for tag in categories},
    }
    checks = result["observations"] = {}
    for query in ("vpc", "vpc private subnet", "render postgres", "s3 storage europe"):
        hits = output("find", query, "--free", "--limit", "5")["results"]
        checks[query] = [hit["id"] for hit in hits]
    checks["r2_id_exit"] = run("info", "cloudflare-r2", "--json").returncode
    checks["d1_auth_exit"] = run("status", "--provider", "cloudflare-d1", "--json").returncode
    checks["empty_inventory"] = output("inventory")
    checks["budget_equal_exit"] = run("estimate", "--rate", "0.10", "--hours", "3",
                                      "--available", "0.30").returncode

    fake = directory / "neon"
    fake.write_text("""#!/bin/sh
case "$1" in
  orgs) printf '%s' '[{"name":"fixture"}]' ;;
  *) exit 7 ;;
esac
""")
    fake.chmod(0o700)
    checks["ready"] = [p["id"] for p in output("find", "postgres", "--ready")["results"]]
    checks["auth"] = [p["auth"] for p in output("status", "--provider", "neon")["results"]]
    report = output("inventory", "--provider", "neon")
    checks["missing_org_id"] = {"complete": report.get("complete"),
                                "queries": [p["resource"] for p in report["results"]]}
    reply = call("run_provider_cli", {"provider": "neon", "args": ["me"]}, False)
    payload = reply.get("result", {})
    checks["provider_exit_7"] = {"isError": payload.get("isError"),
                                "status": payload.get("structuredContent", {}).get("status")}
    before = config.read_bytes() if config.exists() else None
    call("set_account_state", {"provider": "neon", "state": "have"}, True)
    checks["read_only_changed_config"] = config.exists() and config.read_bytes() != before
    return result


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        print(json.dumps(observe(Path(tmp)), indent=2))
