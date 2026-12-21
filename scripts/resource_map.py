"""Build the public resource map from an isolated Stackpaca binary. Python 3.11+."""
import argparse
from itertools import combinations
import json
from pathlib import Path
import subprocess
import tempfile
import tomllib
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parents[1]
DEST = ROOT / "docs/data.js"
# Each blueprint has a comparison and one or more remixes with explicit pins.
# Keep the existing gallery, neon and reports URLs stable.
EXAMPLES = {
    "research": "pipeline search extract ai postgres email",
    "research-neon": "pipeline search extract ai postgres=neon email",
    "atlas": "web maps live auth storage",
    "atlas-tigris": "web maps live auth storage=tigris",
    "sandbox": "web auth sandbox queue storage redis",
    "sandbox-tigris": "web auth=firebase-auth sandbox queue storage=tigris redis",
    "monitor": "pipeline browser queue redis notifications",
    "monitor-browserless": "pipeline browser=browserless queue redis notifications",
    "gallery": "web postgres auth storage",
    "neon": "web postgres=neon auth storage",
    "gallery-tigris": "web postgres=neon auth storage=tigris",
    "memory": "api vector ai storage postgres",
    "memory-neon": "api vector ai storage=tigris postgres=neon",
    "flags": "web flags auth postgres redis",
    "flags-neon": "web flags auth=firebase-auth postgres=neon redis",
    "portal": "web auth postgres storage redis email",
    "portal-neon": "web auth=firebase-auth postgres=neon storage=tigris redis email",
    "watch": "pipeline browser ai postgres notifications",
    "watch-neon": "pipeline browser=browserless ai postgres=neon notifications",
    "live": "web live auth notifications email",
    "live-firebase": "web live auth=firebase-auth notifications email",
    "jobs": "api workflow queue postgres redis notifications",
    "jobs-neon": "api workflow queue postgres=neon redis notifications",
    "reports": "pipeline queue postgres email",
    "reports-prisma": "pipeline queue postgres=prisma-postgres email",
}


def snapshot(binary, home):
    # Suppress user overrides, provider CLIs, credentials and local setup hints.
    env = {"HOME": home, "PATH": home, "STACKPACA_CONFIG": str(Path(home) / "config.toml")}

    def cli(*args):
        result = subprocess.run([binary, *args, "--json"], env=env, cwd=home,
                                capture_output=True, text=True, timeout=30)
        data = json.loads(result.stdout)
        blocked = result.returncode == 2 and data.get("composition", {}).get("decision") == "blocked"
        if result.returncode and not blocked:
            raise ValueError(f"Unexpected CLI failure for {args}")
        return data

    def keyed(rows, key, fields):
        return {row[key]: {k: row[k] for k in fields if k in row} for row in rows}

    directory = cli("providers")["providers"]
    free = {p["id"] for p in cli("providers", "--free")["providers"]}
    services = keyed(directory, "id", ("name", "offer", "categories", "parent", "pricing",
                                        "card_required", "free_tier", "verified"))
    tags = {t["category"]: t["description"] for t in cli("categories")["categories"]}
    for key, item in services.items():
        url = urlsplit(item["pricing"])
        if url.scheme != "https" or not url.hostname or url.username:
            raise ValueError(f"Invalid pricing link for {key}")
        if not item["categories"] or set(item["categories"]) - tags.keys():
            raise ValueError(f"Unknown or missing category for {key}")
        if item.get("parent", key) not in services:
            raise ValueError(f"Unknown account for {key}")
        item["free"] = key in free

    roles = cli("start")["roles"]
    library = cli("systems", "explore")
    designs = keyed(library["designs"], "id", ("title", "flow", "lifetime", "family"))
    for design in library["designs"]:
        designs[design["id"]]["uses"] = [[r["provider"], r["role"]] for r in design["roles"]]
    for ids in [*roles.values(), *[[s for s, _ in d["uses"]] for d in designs.values()]]:
        if not ids or set(ids) - services.keys():
            raise ValueError(f"Invalid service references {ids}")

    # Ask the actual planner to resolve quota owners. The unit demand is a
    # synthetic probe for meter IDs, never a usage snapshot or available balance.
    limits = tomllib.loads((ROOT / "catalog/limits.toml").read_text())
    jobs = []
    for key, profile in limits.items():
        component = {"provider": key, "demand": dict.fromkeys(profile["meters"], 1)}
        jobs.append(json.dumps({"jsonrpc": "2.0", "id": key, "method": "tools/call",
                                "params": {"name": "plan_workload",
                                           "arguments": {"components": [component]}}}))
    replies = subprocess.run([binary, "mcp", "--catalog-only"], env=env, cwd=home,
                             input="\n".join(jobs) + "\n", capture_output=True,
                             text=True, timeout=30, check=True).stdout.splitlines()
    pools = {}
    if len(replies) != len(jobs):
        raise ValueError("Missing planner results")
    for line, key in zip(replies, limits):
        response = json.loads(line)
        if response["id"] != key or response["result"]["isError"]:
            raise ValueError(f"Cannot verify quota ownership for {key}")
        measured = {}
        for meter in response["result"]["structuredContent"]["meters"]:
            pool = meter["meter"]
            owner, name = pool.split(".", 1)
            if owner not in services or limits[owner]["meters"][name] != meter["limit"]:
                raise ValueError(f"Inconsistent meter {pool}")
            measured[name] = meter["limit"]
            pools.setdefault(pool, {"limit": meter["limit"], "services": []})["services"].append(key)
        if measured != limits[key]["meters"]:
            raise ValueError(f"Meter coverage changed for {key}. Rebuild the CLI.")

    examples = {}
    # A remix is one application. Model each shared role once and use the
    # automatic candidate list, irrespective of any single-project pins.
    projects = sorted(name for name, goal in EXAMPLES.items() if "=" not in goal)
    mixes = {
        f"{a}+{b}": " ".join(dict.fromkeys((EXAMPLES[a] + " " + EXAMPLES[b]).split()))
        for a, b in combinations(projects, 2)
    }
    for label, goal in (EXAMPLES | mixes).items():
        rows = []
        for load in (1, 2, 3):
            plan = cli("start", *goal.split(), "--no-card", "--load", str(load))["composition"]
            if not plan["exhaustive"] or plan["can_apply"]:
                raise ValueError("Example must be an exhaustive offline comparison")
            selection = {r["choice"].split("=")[0]: r["provider"] for r in plan["roles"]}
            if any(service not in roles[role] for role, service in selection.items()):
                raise ValueError("Example no longer matches the role menu")
            demand = {m["meter"]: m["demand"] for m in plan["meters"]}
            if set(demand) - pools.keys():
                raise ValueError("Example references unrecognized quotas")
            rows.append({"goal": goal, "pick": selection, "compared": plan["compared"], "demand": demand,
                         "decision": plan["decision"], "rejected": plan["rejected"],
                         "excluded": plan["excluded"]})
        examples[label] = rows

    return {"version": library["version"], "services": services, "tags": tags,
            "roles": roles, "designs": designs, "pools": pools, "examples": examples}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=ROOT / "target/debug/stackpaca")
    parser.add_argument("--check", action="store_true", help="Fail if the committed map is stale")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as home:
        data = snapshot(args.binary.resolve(), home)
    # Keep one record per line for reviewable catalog diffs and file:// support.
    lines = ['// Generated by scripts/resource_map.py. No local account data.',
             'window.STACKPACA = {', f'  "version": "{data.pop("version")}",']
    for name, records in data.items():
        lines.append(f'  "{name}": {{')
        for k, v in sorted(records.items()):
            payload = json.dumps(v, ensure_ascii=False, separators=(",", ":")).replace("<", "\\u003c")
            lines.append(f'    {json.dumps(k)}: {payload},')
        lines.append("  },")
    body = "\n".join([*lines, "};", ""])
    if args.check:
        if DEST.read_text() != body:
            raise SystemExit("Stale map. Run python3 scripts/resource_map.py")
    else:
        DEST.write_text(body)
    print(", ".join(f"{len(d)} {name}" for name, d in data.items()))


if __name__ == "__main__":
    main()
