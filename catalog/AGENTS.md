# Catalog and explorer

The binary embeds the TOML and `src/explorer.html` at compile time. Rebuild before inspecting changes. Run generators from the root of a full source checkout.

## Providers

- `providers.toml` → [Catalog::validate](../src/catalog.rs). Search by exact `id`. Use unique kebab-case IDs, known categories and HTTPS links. Set `parent` on products that share an account. Check official pricing and documentation before changing limits, eligibility or verification dates.
- `whoami` and inventory probes run without confirmation. Use documented read-only commands. A logged-out `whoami` must fail or match `whoami_fail`. Test both outcomes with fake CLIs.
- After catalog edits, run `cargo test --locked builtin_catalog_is_valid` and `python3 scripts/catalog_docs.py` (Python 3.11+). It writes `research/catalog.md` and updates embedded data in the existing `research/how-it-works.html`. Preserve that page’s template.

## Quotas and systems

- `limits.toml` → [planner](../src/planner.rs). Keep units and periods aligned with [workloads](../examples/). `max_*` limits apply per item. Check `pool` for shared allowances and `aggregate_meter` for storage totals. Unknown usage stays unknown outside labeled simulations.
- `systems.toml` → [designs](../src/systems.rs) and [role selection](../src/systems/compose.rs). Keep fixed demand separate from traffic. Check `cargo test --locked systems::tests` for every design and pinned role.
- When designs, modeled results or the explorer change, regenerate `systems.md`, `system-pairs.csv` and `systems.html` under `research/`.

```sh
cargo build --locked &&
python3 scripts/check_systems.py &&
node scripts/check_explorer.mjs &&
target/debug/stackpaca systems explore > research/systems.html
```

## Public resource map

[Cloudflare Pages](https://stackpaca.pages.dev/) serves the `stackpaca` project via Direct Upload. Pushing to `main` does not update Cloudflare. After changes to the catalog, quota ownership, role selection or designs, run `cargo build --locked && python3 scripts/resource_map.py`. The generator runs the CLI in an empty profile and writes only public fields to `docs/data.js`. Use `python3 scripts/resource_map.py --check` to detect drift.

Keep project copy and pairing ideas in [blueprints.js](../docs/blueprints.js), artwork in [landscape.js](../docs/landscape.js) and planner inputs in [resource_map.py](../scripts/resource_map.py). Each combined project uses one sample per distinct role.

Review the example decisions, selected providers and counts in [the README](../README.md), [gallery diagram](../docs/gallery.svg) and [map](../docs/map.js). Open `docs/index.html` locally. With Playwright and Chrome available, `node scripts/check_resource_map.cjs` tests graph links and controls offline. Check all three traffic levels, pinned Neon, a shared quota and a service without a quota model.

For an authorized release, verify the Cloudflare account and project with Wrangler. From a reviewed `main` commit, stage only the public map files and reviewed assets in a fresh directory. Run Wrangler there to exclude unrelated files and Functions. Check the production URL and run the live browser test.

```sh
site=$(mktemp -d) &&
commit=$(git rev-parse HEAD) &&
git archive -o "$site/map.tar" "$commit" docs/index.html docs/data.js docs/map.js docs/map.css docs/landscape.js docs/blueprints.js docs/assets docs/gallery.svg &&
tar -xf "$site/map.tar" -C "$site" &&
(cd "$site" && wrangler pages deploy docs --project-name stackpaca --branch main --commit-hash "$commit") &&
node scripts/check_resource_map.cjs --live
```
