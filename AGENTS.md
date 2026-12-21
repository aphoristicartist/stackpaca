# Stackpaca

Builders and AI agents use Stackpaca to find free tiers, combine services, check quotas and deploy through one Rust CLI.

- To **use Stackpaca**, follow the [bundled skill](skills/stackpaca/SKILL.md) with the installed tools.
- To **change Stackpaca**, check `git status -sb` and preserve existing work, including untracked files. Exercise the affected command with `cargo run --locked -- <args>` from the repo root. Installed tools can be older than this checkout.

## Find the owner

| Task | Start here |
|---|---|
| CLI flags, JSON, exit codes | `src/main.rs` (`Top`, `run`). Reserve new commands in `src/catalog.rs` (`RESERVED`). |
| MCP, prompts, agent tools | `src/tools.rs` owns `Access`, `definitions` and `call`. `src/mcp.rs` handles JSON-RPC. `src/agent.rs` handles engines and approvals. |
| Skill, guides, host registration | `skills/stackpaca/` ships through `src/skill.rs` (`GUIDES`). `src/hosts.rs` handles `init` and `extend`. |
| Resource map on Cloudflare Pages | `docs/index.html`, `docs/map.js`, `docs/map.css`. Regenerate the data following [catalog rules](catalog/AGENTS.md). |
| Providers, meters, designs, explorer | Read [catalog rules and generation](catalog/AGENTS.md) before changing inputs or reports. |
| Goal selection and setup | `src/onboard.rs` → `src/systems/compose.rs` for mixes, `src/setup.rs` for packages and login |
| Auth, inventory, subprocesses | `src/inventory.rs`, `src/config.rs`, `src/runner.rs`, `src/redact.rs` |
| Workloads, quotas, cost | `src/planner.rs`, `src/money.rs`, [fixtures](examples/) |
| Creation, verification, teardown | `src/lifecycle.rs` for D1 and Neon. `src/deploy.rs` for Workers. Each has its own receipts. |

Preserve access checks and approval for writes. Reconcile uncertain writes by stable ID before retrying. Never adopt or delete by name alone. Keep secrets out of config, output and fixtures.

## Verify

- Reproduce the caller’s input in [tests/cli.rs](tests/cli.rs). Run a focused test with `cargo test --locked --test cli mixed_start`, replacing the filter as needed. Check the test count.
- For generated web, API or pipeline changes, run `cargo build --locked && node scripts/check_starters.mjs` with Node 24+ and its built-in SQLite module.
- Keep tests offline. Use `run_isolated` with `fake` for provider CLIs, `mcp_session` for MCP and `mock_api` for the agent. `run` inherits the real PATH.
- Keep the [README](README.md) focused on builder prompts. Update the [technical reference](CLI.md) and affected [guide](skills/stackpaca/references/) when the interface changes. Treat `research/` reviews as historical and `.agents/skills/neon*` as vendor-managed.

```sh
cargo fmt --check && cargo clippy --locked --all-targets -- -D warnings && cargo test --locked
```
