"""Exercise the CLI and read-only MCP with no cloud accounts or provider tools.

Usage: python3 scripts/check_systems.py [path/to/stackpaca]
"""
from collections import Counter, defaultdict
from itertools import combinations
import csv
import json
from pathlib import Path
import subprocess
import sys
import tempfile

root = Path(__file__).resolve().parents[1]
binary = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else root / "target/debug/stackpaca"


def run(home):
    env = {"HOME": home, "STACKPACA_CONFIG": home + "/settings.toml", "PATH": home}
    data = json.loads(subprocess.check_output(
        [binary, "systems", "explore", "--json"], env=env, timeout=15
    ))
    designs = data["designs"]
    families = defaultdict(set)
    for d in designs:
        families[d["lifetime"]].add(d["family"])
    jobs = []
    for d in designs:
        for load in [1, 2, 4, 10]:
            jobs.append(("plan_systems", {"systems": [d["id"]], "load": load, "assume_empty": True}))
        jobs.append(("plan_systems", {"systems": [d["id"]], "budget_usd": 0}))
    sizes = Counter(d["family"] for d in designs)
    for group in families.values():
        for pair in combinations(sorted(group), 2):
            for offset in range(0, sizes[pair[0]] * sizes[pair[1]], 25):
                jobs.append(("compare_systems", {"systems": pair, "assume_empty": True,
                                                 "limit": 25, "offset": offset}))

    def rpc(index, item):
        name, arguments = item
        return json.dumps({"jsonrpc": "2.0", "id": index, "method": "tools/call",
                           "params": {"name": name, "arguments": arguments}}) + "\n"

    responses = subprocess.run(
        [binary, "mcp", "--catalog-only"],
        input="".join(rpc(i, job) for i, job in enumerate(jobs)), text=True, env=env,
        capture_output=True, check=True, timeout=120
    ).stdout.splitlines()
    assert len(responses) == len(jobs)
    base = {}
    counts = defaultdict(Counter)
    collisions = Counter()
    blocked = []
    per_family = defaultdict(list)
    paired_results = []
    pairs = 0
    for i, ((name, args), response) in enumerate(zip(jobs, responses)):
        message = json.loads(response)
        assert message["id"] == i and not message["result"]["isError"], (args, message)
        result = message["result"]["structuredContent"]
        assert not result["can_apply"]
        if name == "plan_systems":
            key = args["systems"][0]
            load = args.get("load", "strict-zero")
            counts[load][result["decision"]] += 1
            if load == "strict-zero":
                assert result["decision"] == "blocked", key
            if load == 1:
                assert not result["rejected"], key
                base[key] = result
                per_family[key.split("/")[0]].append(key)
        else:
            if not args["offset"]:
                pairs += 1
                counts["pairs"].update(result["counts"])
            x, y = args["systems"]
            assert result["total"] == len(per_family[x]) * len(per_family[y])
            expected_end = min(result["total"], args["offset"] + args["limit"])
            assert args["offset"] + len(result["results"]) == expected_end
            for row in result["results"]:
                first = row["first_traffic_limit"] or {}
                one, two = row["systems"]
                paired_results.append((
                    one, two, result["load"], "synthetic_empty", row["decision"], row["unknown_count"],
                    " | ".join(row["rejected"]), first.get("meter", ""), first.get("max_whole_load", ""),
                    " + ".join(row["providers"]), row["example_quote"], row["known_subtotal_exact"],
                    f"stackpaca systems plan {one} {two} --assume-empty --json"
                ))
                if row["decision"] == "blocked":
                    blocked.append(" + ".join(row["systems"]))
                    collisions.update(sorted(set(row["rejected"])))

    assert len(blocked) == counts["pairs"]["blocked"]
    assert len(base) == data["library"]["combinations"]
    assert not list(Path(home).iterdir()), "Offline planning wrote to the isolated home"
    print("Single designs by load, then combinations of two different families")
    for load, count in counts.items():
        print(load, sum(count.values()), dict(count))
    print("Family pairs:", pairs, "Collisions:", len(blocked))
    print("Top shared limits:", collisions.most_common(10))
    print("Examples:", blocked[:8])
    assert len({r[:2] for r in paired_results}) == sum(counts["pairs"].values())
    with (root / "research/system-pairs.csv").open("w", newline="") as table:
        writer = csv.writer(table, lineterminator="\n")
        writer.writerow(["first_design", "second_design", "load", "usage_basis", "quota_decision",
                         "unknown_checks", "rejections", "first_traffic_meter", "max_whole_load_on_meter",
                         "products", "has_synthetic_quote", "modeled_subtotal_usd_before_unknowns", "reproduce"])
        writer.writerows(sorted(paired_results))
    return data, base, counts, pairs, collisions


def report(data, base, counts, pairs, collisions):
    total = data["library"]["combinations"]
    heading = "# Systems and shared quotas"
    lines = [
        heading, "",
        f"Generated from Stackpaca {data['version']} by `python3 scripts/check_systems.py`. "
        "[Interactive explorer](systems.html) · [All pair results](system-pairs.csv) · [CLI guide](../README.md) · [Workload inputs](../catalog/systems.toml)", "",
        "All scenarios are offline. Each design is a sample deployment with independent allocations. "
        "Products share one billing scope per product in a comparison. "
        "The modeled inputs exclude existing usage except in the strict-zero check, which leaves it unknown. "
        "Operational dependencies, regional capacity, identity, network routes, storage retention and third-party fees still need verification.", "",
        "## A useful first build", "",
        "Combine an indexed API, a webhook inbox and a background agent for tasks such as triaging a customer request and drafting a response. "
        "Store a request ID before enqueueing it, require approval before an external effect, and test interruption after approval. "
        "The three templates model separate allocations. Adjust the exported workload if your implementation shares a database or handler.", "",
        "`stackpaca systems plan edge-api webhook agent-runner --assume-empty`", "",
        "Add document retrieval with `knowledge-base/r2` and inspect the [shared inference allowance](https://developers.cloudflare.com/workers-ai/platform/pricing/). "
        "The two example AI allocations together consume the entire modeled daily allowance. Measure actual prompts and embeddings first. "
        "Replace the queue estimate if retries or larger payloads change the [operation count](https://developers.cloudflare.com/queues/platform/pricing/).", "",
        "## What runs out first", "",
        "| Scenario | Cases | Fits declared meters | Conditional | Blocked |",
        "|---|---:|---:|---:|---:|"
    ]
    for load in [1, 2, 4, 10, "strict-zero", "pairs"]:
        count = counts[load]
        label = {"strict-zero": "Unknown use with a strict $0 budget", "pairs": "Pairs of distinct families at 1×"}.get(load, f"{load}× sample traffic")
        lines.append(f"| {label} | {sum(count.values())} | {count['fits_declared_meters']} | {count['conditional']} | {count['blocked']} |")
    lines += ["", f"Tested all {total} concrete designs and all variants of {pairs} distinct family pairs with matching lifetimes. "
              "The pair test adds consumption across independent applications. It does not validate their integration. "
              "The same blocked pair can exceed several meters.", "",
              "| Shared meter exceeded at 1× | Pairs |", "|---|---:|"]
    for reason, n in collisions.most_common():
        lines.append(f"| {reason} | {n} |")
    lines += ["", "## Every design", "",
              "The final column gives the first **whole traffic multiplier that exceeds** an included allowance with zero other use. Fixed capacity stays constant. "
              "A dash means no traffic-sensitive meter was modeled. Paid quotes, additional services and partial cost models must be checked separately. Each product links to its pricing evidence.", "",
              "| System ID | Components | First traffic limit exceeded |",
              "|---|---|---|"]
    for d in data["designs"]:
        row = base[d["id"]]
        first = row["first_traffic_limit"]
        limit = f"{first['max_whole_load']+1}× · {first['meter']}" if first else "—"
        parts = " + ".join(f"[{r['provider']}]({r['pricing']})" for r in d["roles"])
        lines.append(f"| `{d['id']}` | {parts} | {limit} |")
    lines += ["", "## Design review", ""]
    seen = set()
    for d in data["designs"]:
        if d["family"] in seen:
            continue
        seen.add(d["family"])
        lines += [f"### {d['title']}", "", d["flow"], "", d["notes"], "",
                  f"**Acceptance test**  {d['acceptance_test']}", "", f"**Cleanup**  {d['cleanup']}", "",
                  f"`stackpaca systems compare {d['family']} --json`", ""]
    (root / "research/systems.md").write_text("\n".join(lines))


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as folder:
        report(*run(folder))
