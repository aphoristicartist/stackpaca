# Stackpaca reference

[Start with your coding agent](README.md) · [Agent installation](INSTALL.md) · [Interactive resource map](https://stackpaca.pages.dev/)

This reference covers the commands, permissions and data behind the skill. Use it to debug a setup, write an integration or work directly in a terminal.

## Combine services in one request

After [installation](#install-once), try planning a members-only site with Postgres, login and private files. Run this command or ask your agent for the same stack on recurring free plans without a card.

```sh
stackpaca start web postgres auth storage --no-card --json
```

[Choose services interactively](research/how-it-works.html#mix) or run `stackpaca start --json` for the role menu. Add roles, a design family or a particular provider. Pin any required choice with `ROLE=PROVIDER`.

```sh
stackpaca start pipeline queue postgres=neon email
stackpaca start web cms flags
stackpaca start api live video notifications
stackpaca start file-portal redis --no-card
stackpaca start web provider/cloudflare-d1 provider/resend
```

Stackpaca compares recurring options offline, favors shared accounts and returns one sign-in checklist. For pinned replay, run `composition.preview` or pass `composition.start_goal_args` directly to the MCP tool `start_goal`. Review alternatives, shared demand and known gaps. Follow the [composition guide](skills/stackpaca/references/compose.md) before installing anything. Up to 512 combinations are compared exhaustively. Larger requests use a shortlist and report `exhaustive: false`. The agent still writes the application and tests the integrations. Direct products without a sample need your own demand estimates. The local starter covers only the first web, API or pipeline role.

## How mixed stacks are ranked

The [composition planner](src/systems/compose.rs) handles a mix of roles, designs and pinned providers. A catalog search ranks text matches, and [system comparison](src/systems.rs) ranks complete designs separately.

1. Resolve each role to its modeled candidates. Keep explicit pins. Exclude local overrides, nonrecurring offers, offers without confirmed card-free access when requested and known personal-only plans for commercial requests. Other commercial terms still need review.
2. Combine fixed allocations with traffic at the requested load. The [quota planner](src/planner.rs) adds shared consumption, checks per-item maxima and keeps unknown usage visible. A shared account alone does not imply a shared quota.
3. Sort by these criteria in order. Prefer unblocked workloads, fewer failed checks, fewer accounts requiring a card or with unknown card rules, fewer accounts without local setup hints, fewer total accounts, fewer distinct products and fewer unresolved checks. Earlier criteria win. Ties keep the original candidate order. Account records and installed tools are hints. Verify access before use.
4. Return the selected combination, up to three unblocked alternatives and any exclusions or unknowns. If every combination is blocked, the first result explains the problem and setup stops. Above 512 combinations, the planner can trim intermediate choices to the best 32. Check `exhaustive` before claiming a global best.

The [resource map](https://stackpaca.pages.dev/) uses results from the actual CLI with an isolated empty profile. Its example traffic is synthetic. The map never reads your accounts. To browse offline, [download the project ZIP](https://github.com/aphoristicartist/stackpaca/archive/refs/heads/main.zip), extract it and open `docs/index.html`.

## Find a free tier

Open the [free tier directory](research/how-it-works.html#free), [all services](research/how-it-works.html#all) or the [provider index](research/how-it-works.html#providers) in a browser. Each entry includes official links, setup guidance and a prompt for your agent. The default view excludes one-time credits. Check eligibility and current terms with the provider before signing up.

```sh
stackpaca providers --free
stackpaca providers --free --no-card --verified
stackpaca providers --free --category database
stackpaca providers --free --provider cloudflare
stackpaca start provider/neon --json
```

Use `stackpaca providers --checked-on 2026-12-15 --free` to see the recurring offers checked in this update. Use `stackpaca find sandbox --free` for isolated code execution or `stackpaca providers --category vpn --free` for private access.

`--no-card` requires an explicit no-card listing. `--verified` refers to the catalog’s source check. Neither flag checks your current account or guarantees a zero bill.

## Install once

With Rust and Cargo installed, clone the repository and install Stackpaca. If you already have a checkout, run only the last line.

```sh
git clone https://github.com/aphoristicartist/stackpaca.git
cd stackpaca
cargo install --path . --locked && stackpaca init
```

Reopen your agent. Try one of these prompts.

- **Codex** · `$stackpaca Inspect this repo. Deploy its static build on a free plan. Show me the account and files before publishing. Stop if cost is uncertain.`
- **Claude Code** · `/stackpaca Turn this script into an hourly pipeline. Save one result per hour. Walk me through sign-in and show the plan before making changes.`
- **Either host** · `Use Stackpaca to give this agent a remote browser for screenshots of my public staging site. Explain permissions and price first.`

`stackpaca init --dry-run` previews changes. By default `init` installs into each detected host and registers the installed binary as `stackpaca mcp --read-only` in the host’s user profile. Limit to `--host codex` or `--host claude`, or skip registration with `--no-mcp`. The server can query account metadata. The CLI handles local installs and publishing under your terminal permissions. Keep host approval prompts enabled.

The [Codex skill](https://developers.openai.com/codex/skills/) uses `~/.agents/skills/stackpaca` for new default profiles. An explicit `CODEX_HOME` or existing legacy installation uses `$CODEX_HOME/skills/stackpaca` (default `~/.codex`). [Claude Code](https://code.claude.com/docs/en/skills) uses `~/.claude/skills/stackpaca` or the configured Claude directory. Repeating init preserves local edits and conflicting registrations. Back up changes before replacing an edited skill. The older `stackpaca skill --install` still supports Codex.

## From a fresh checkout to a reviewed release

[Open the walkthrough](research/how-it-works.html#examples) or follow these commands yourself. The skill loads only the relevant guide, also available from `stackpaca guide`.

```sh
stackpaca start web                        # offline signup, package, login and verification steps
stackpaca new web ./dist                   # skip for an existing public build
stackpaca deploy ./dist --name demo-site --local
stackpaca start web --install --check      # after reviewing packages, install missing CLIs and check login
stackpaca login cloudflare                 # only if login is needed, in your own terminal
stackpaca start web --check
stackpaca inventory --provider cloudflare --json
stackpaca deploy ./dist --name demo-site --json
```

If needed, use the [Cloudflare signup page](https://dash.cloudflare.com/sign-up). Verify permissions and remaining usage. The command runs a Wrangler dry run, checks the new name, and returns a preview. Review all selected files, the target account, public access, [Workers pricing](https://developers.cloudflare.com/workers/platform/pricing/) and cleanup. A requested zero-cost ceiling must be independently established. If approved, repeat the last command with `--approve REVIEWED_VALUE` within ten minutes. Use `stackpaca deploy --verify DEPLOYMENT_ID --json` to check which version receives traffic. The dashboard is the recovery path if a response was lost.

| Goal | What the CLI does today |
|---|---|
| Static export | Upload a dedicated public build with index.html using [Workers static assets](https://developers.cloudflare.com/workers/static-assets/get-started/). |
| API | `stackpaca new api ./api` creates a Worker serving /health. Deploy the standalone `./api/worker.mjs` with a fresh name. |
| Scheduled processing | `stackpaca new pipeline ./job` creates an hourly summary example. Use `stackpaca deploy ./job/worker.mjs --name demo-job --schedule '0 * * * *'` for [UTC cron](https://developers.cloudflare.com/workers/configuration/cron-triggers/), with the public endpoint disabled. |
| Persistent results | Bind an owned D1 database with `--d1 OPERATION_ID` on an API or pipeline. The app gains read and write access. The sample job writes one total per hour when bound. |
| Other designs and providers | `stackpaca start edge-api`, `stackpaca start agent-memory/neon` or `stackpaca start provider/aws` show setup and access checks. Use the scoped resource workflow below for D1 or Neon. Other integrations require provider-specific work. |

The [deployment guide](skills/stackpaca/references/deploy.md) covers the supported artifacts, review and recovery. Deployments are for new Workers only. The CLI cannot guarantee atomic name reservation, a hard budget or application health. Use trusted CLI binaries and a dedicated build output. Manually check sensitive files even when the scanner passes. A receipt binds the file hashes and settings. Check the HTTP response or a completed scheduled run separately. Cleanup requires separately approved removal of the Worker, triggers and any persistent data. Deployment receipts live under `deployments/` next to the Stackpaca config.

## Extend the agent

`stackpaca extend` lists optional tools. Preview one, review its data access and potential cost, then add `--run` to register it in **one user profile**. Follow the host’s authorization flow. Test with non-sensitive data. Registrations make tools available beyond the current project.

```sh
stackpaca extend docs --host codex
stackpaca extend browser --host claude
stackpaca extend sandbox --host codex
stackpaca extend database --project PROJECT_REF --host claude
stackpaca extend search --host codex
stackpaca extend extract --host claude
```

The first three use [Cloudflare’s hosted servers](https://developers.cloudflare.com/agents/model-context-protocol/cloudflare/servers-for-cloudflare/). Check [Browser Run usage](https://developers.cloudflare.com/browser-run/pricing/) and [container pricing](https://developers.cloudflare.com/containers/platform/pricing/) before use. The database tool targets [one read-only Supabase development project](https://supabase.com/docs/guides/ai-tools/mcp). Read access can expose private data. [Tavily](https://docs.tavily.com/documentation/mcp) and [Firecrawl](https://docs.firecrawl.dev/mcp-server) use hosted OAuth endpoints. Keep queries public and review crawl scope and credit use first. See [permissions and removal](skills/stackpaca/references/extensions.md). Registration does not prove authentication.

The [catalog](research/catalog.md) contains **573 entries across 66 tags**, including 228 CLI entries, 162 inventory adapters and [72 quota profiles](catalog/limits.toml). Products may share an account. Check `stackpaca capabilities --json` for installed coverage.

## What can I build?

Open the [offline system explorer](research/systems.html) or [read the complete design and quota report](research/systems.md). Filter the [pairwise simulation results](research/system-pairs.csv) by design, shared limit or decision. The CLI includes **40 system families and 85 concrete designs** using 63 products. These are workload models and build guides. Application code, third-party integration, account permissions, network exposure and deployment still need engineering.

| Goal | Try this design | First thing to validate |
|---|---|---|
| Share a dashboard on an existing machine | `private-app/tailscale`, `private-app/firezone` or `private-app/cloudconnexa` | Confirm private routing, allowed users, personal use terms and any gateway cost |
| Test generated code in isolation | `stackpaca systems compare code-check` | Compare Tensorlake, Freestyle, Vercel Sandbox and Modal. Limit network access and time, and remove credentials from the source snapshot. |
| Prepare a research brief | `source-brief` | Keep questions public, restrict page access and validate citations. Model usage is separate. |
| Check a staging page | `browser-smoke` | Enforce a 30-second timeout and budget for retries |
| Run a tool-using assistant | `agent-memory/d1` or `agent-memory/neon` | Retained history, per-run model use and tool permissions |
| Process tasks with human approvals | `agent-runner` | Five steps per run in the example. Prove retries cannot repeat an approved effect. |
| Answer questions over private files | `knowledge-base/r2` or `knowledge-base/tigris` | Index dimensions, access checks on retrieval, inference and download requests |
| Launch a product | `landing-page`, `waitlist`, `saas/edge/neon` | Domain costs, tenant isolation, signup traffic and email limits |
| Build a file portal | `edge-uploads` or `file-portal/run/prisma/r2` | Keep files private and validate direct uploads. Count storage requests and data transfer. |
| Serve a mobile or collaborative app | `mobile-sync` or `realtime` | Listener fan-out, reconnects and row-level access policies |
| Run scheduled processing | `webhook`, `report-job`, `event-pipeline` or `task-scheduler` | Message retries, image storage, activity logs and the billing scope |
| Run a private service | `private-vm/arm` or `private-backup/vault` | Region, VM availability, private administration, backup restores and egress |
| Test a migration or model | `postgres-preview/branch` or `inference-job/modal/r2` | Verify expiry or an independent timeout, then confirm cleanup. |

```sh
stackpaca systems list --free --configured --limit 100
stackpaca systems list agents --no-card --json
stackpaca systems show agent-runner
stackpaca systems compare file-portal agent-memory --no-card --json
stackpaca systems plan edge-api webhook agent-runner --assume-empty
stackpaca systems plan webhook --load 4 --assume-empty --json
stackpaca systems export edge-api webhook > workload.json
stackpaca plan --file workload.json --json
stackpaca systems explore > systems.html
```

**Compare alternatives** with `systems compare`. A family such as `file-portal` expands to compatible choices for its compute, SQL and object storage. Combine families to rank up to 256 selections in one call. Pin an exact design such as `file-portal/edge/neon/r2` to reduce the search. The ranking uses modeled decisions, rejected checks, known subtotal, gaps and local hints. A result with fewer measured dependencies is not necessarily cheaper. Inspect missing checks on each shortlist.

**Combine consumption** with `systems plan` and one to eight exact design IDs. Designs are independent applications in the same billing scope per product. A shared account never multiplies its allowance. Project-scoped resources are modeled in one project per product. A repeated database allocation counts again. Edit the export if you reuse existing resources. Keep temporary and recurring workloads in separate plans.

`--load` scales traffic, including traffic-driven compute and paid quantities. Fixed allocations stay fixed. `first_traffic_limit.max_whole_load` is the greatest modeled whole multiplier that fits that meter at the declared usage. Missing use makes this optimistic. `--assume-empty` supplies synthetic zero usage and must never be treated as a verified balance. `--budget-usd 0` blocks unresolved checks. `--configured` is a local hint. `--free` filters recurring labels. `--no-card` filters explicit catalog labels. None of these verifies current eligibility.

For account planning supply `--usage-file usage.json` with observed consumption and outstanding reservations only. Values below are examples. Missing keys remain unknown. Repeated products deduct each reservation once.

```json
{"cloudflare":{"used":{"worker_requests_day":80000},"reserved":{"worker_requests_day":5000}}}
```

The explorer uses built-in data only and contacts no provider. Pin designs and adjust the traffic slider. Each card describes the currently selected design. The quota panel and CLI command include both pinned and current designs. Use `systems explore --json` for the underlying portable data.

## Compare workloads offline

```sh
stackpaca find postgres --free --verified --no-card --json
stackpaca find vpc --json
stackpaca capabilities --provider cloudflare-d1 --json
stackpaca plan --file examples/worker-d1.json --json
stackpaca plan --file examples/postgres.json --json
```

Use `--file -` for stdin. Examples are synthetic. Never copy their zero usage values into an account plan without checking.

| Example | What it exercises |
|---|---|
| [Workers and D1](examples/worker-d1.json) | Combine CPU peaks, daily requests, rows, per-database size and total storage. |
| [Postgres](examples/postgres.json) | Compare a 700 MB recurring need without a card. Unknown usage blocks a strict $0 recommendation. |
| [Object storage](examples/storage.json) | Compare Standard storage and both operation classes. Review missing meters and overage exposure. |
| [Member portal](examples/member-portal.json) | Compare SQL, login, private storage and live updates in a single project with a web front end. |
| [Private VM](examples/private-vm.json) | Plan a VCN, compute and boot volume together. Confirm regional capacity, identity, routing and egress before proceeding. |
| [Paid job](examples/paid-job.json) | A hypothetical GPU rate with a minimum, billing increment and known extras. Supply your own verified USD quote. |

Pin a `provider` and supply `demand`, existing `used` and outstanding `reserved` by meter. One `category` plus `demand` component can vary while the others stay fixed. Read `alternatives`, `skipped`, `unknowns` and `rejected`. Matching uses the exact units in `capabilities --provider ID --json`. Use one account scope per product. Shared demand is aggregated. Omitted demand is zero. Existing consumption is unknown unless supplied.

For paid quantities use a separate `quote` component per invoice line. Supply billable units after allowances. The planner applies the minimum and rounds upward to the stated increment. `known_subtotal_exact` includes `extras_usd`. Check subscriptions, automatic repricing, rounding, currency, taxes, storage, egress, backups and minimum terms independently. Free-tier overage prices are not inferred from catalog text.

`fits_declared_meters` covers the supplied assumptions only. `conditional` means checks remain. `blocked` means a limit was exceeded or a strict constraint remains unresolved. A zero budget implies strict mode. None of these decisions authorizes execution or guarantees a spending cap. Parse JSON even on exit 2, which can mean a blocked plan, incomplete inventory, over-budget estimate or an unresolved operation.

## Inventory and controlled changes

Check the exact resource, region and account before a change. Reuse authorized resources where possible. `--live` invokes provider tools. Verify their context first.

```sh
stackpaca status --provider cloudflare-d1 --json
stackpaca inventory --provider cloudflare-d1 --json
stackpaca usage --provider cloudflare-d1 --live --scope "$CLOUDFLARE_ACCOUNT_ID" --json
stackpaca usage --provider neon --live --scope "$NEON_PROJECT_ID" --json
stackpaca usage --provider aws --live --json
```

Live AWS Free Tier usage covers reported offers only. D1 and Neon report counts from scoped listings. Check storage, transfer, compute and subscription eligibility separately. OCI resource listings require `STACKPACA_OCI_COMPARTMENT_ID` and the intended profile and region. For VPC checks start with `aws-vpc`, `gcp-vpc`, `azure-vnet`, `oracle-vcn`, `hetzner-network` or `digitalocean-vpc`. Missing coverage cannot prove absence.

These commands prepare read-only plans. Use a private directory outside the repository for plans and account data.

```sh
stackpaca plan --provider cloudflare-d1 --scope "$CLOUDFLARE_ACCOUNT_ID" --name preview --json > d1-plan.json
stackpaca plan --provider neon --scope "$NEON_PROJECT_ID" --parent-branch "$PARENT_BRANCH_ID" --name preview --ttl-hours 4 --json > branch-plan.json
```

D1 persists until deleted. An optional `--jurisdiction eu` or `us` sets jurisdiction. Neon requires an existing parent and 1–72 hours. Use a [current Neon CLI](https://neon.com/docs/cli/branches) supporting `--no-secrets`. The preview creates a read-write compute. Both paths can incur charges on a paid plan. Never apply under a strict ceiling without independent evidence of a bound.

Review the target, effect, pricing and digest. The plan expires in ten minutes. With specific operator approval, `stackpaca apply --plan FILE --approve REVIEWED_DIGEST --json` rechecks the scoped inventory and records intent before execution. Keep the approval separate from plan generation. The digest verifies content and does not establish who authorized it.

- `stackpaca operation list --json` and `stackpaca operation get ID --json` read receipts beside the configuration in `operations/`. A replay returns the existing receipt. An uncertain result requires manual reconciliation. Never retry a mutation blindly.
- `stackpaca verify ID --json` checks identity and expected expiry. A verified live resource includes a `binding` with a [Wrangler D1 fragment](https://developers.cloudflare.com/d1/get-started/) or Neon IDs. Test application health and billing separately.
- `stackpaca cleanup --json` only lists expired and uncertain receipts. `stackpaca destroy ID --plan --json` prepares a separate deletion plan for a verified owned resource. Review again, apply with the new digest, then verify absence. Wrangler deletes by name after the last ID check. Avoid concurrent renames or replacements. Protect the receipt directory, which is local ownership evidence.

## Find resources

Use `stackpaca find --free --limit 5 --json` for a shortlist. To continue, pass the returned `next_offset` as `--offset` with the same filters. MCP `search_providers` uses `offset` and returns the same results. Each `--ready` request repeats the login checks.

```sh
stackpaca find free postgres
stackpaca find gpu notebook --free
stackpaca find s3 storage --configured   # local hints only
stackpaca find s3 storage --ready        # verify logins of configured candidates
stackpaca find llm api --json
stackpaca providers --category vps --free
stackpaca providers --offer always-free
stackpaca categories
stackpaca info oracle                   # limits, caveats, links, CLI, setup steps
```

`find` ranks by relevance, then offer type, then readiness. Recurring free offers come first (`always-free`, `monthly-free`, `free-plan`), then `application`/`student`, `cheap-paid` and `pay-as-you-go`. One-time trial `credits` come last and never count as recurring capacity. Providers where you have an account or an installed CLI rank higher.

The supported offer values are `always-free`, `monthly-free`, `free-plan`, `application`, `student`, `cheap-paid`, `pay-as-you-go`, `credits`, `local-tool`, `ephemeral`, `component` and `beta`.

## Set up a provider

```sh
stackpaca setup neon            # show: signup link, install, login and verify commands
stackpaca setup neon --run      # install the CLI if missing, log in, verify, record the account
stackpaca login neon            # just the interactive login
stackpaca signup --category gpu # signup links for accounts not recorded as `have`
stackpaca account set oracle have
```

`setup --run` prints each command before running it. It installs with the first available installer: brew, `uv tool`/pipx/pip, npm, cargo, go, or the provider's official install script.

## Operate and inspect

```sh
stackpaca status                      # read-only login checks for recorded/installed providers
stackpaca status --all --json
stackpaca inventory                   # read-only resource listing; exit 2 = partial results
stackpaca inventory --provider gcp --provider modal --json
stackpaca hetzner -- server list -o json
stackpaca wrangler -- d1 list          # CLI names work as aliases
stackpaca exec oracle -- os ns get
```

Arguments after `--` go directly to the provider's executable, with no shell. Exit codes are forwarded. These commands can create, change or delete resources and incur charges.

Non-secret per-provider settings (profiles, regions, contexts) are applied to every run of that provider's CLI:

```sh
stackpaca connect hetzner --set HCLOUD_CONTEXT=research
stackpaca connect gcp --set CLOUDSDK_CORE_PROJECT=my-project
stackpaca connect oracle --profile DEFAULT --auth security-token --region us-ashburn-1
```

Credential-like names (`*_TOKEN`, `*_KEY`, `*SECRET*`, `*PASSWORD*`) are refused. Variables already set in your shell take precedence.

## Agents

### MCP server

This repository registers `stackpaca mcp --read-only` in `.mcp.json`. The stdio server supports legacy initialization and [per-request discovery](https://modelcontextprotocol.io/specification/2026-07-28/server/discover). Both return guidance for the active access mode. Call `tools/list` for the available tools and schemas. The `get_guide` topic choices match `stackpaca guide --help`. Omit the topic for the index.

| Launch command | Access |
|---|---|
| `stackpaca mcp --catalog-only` | Local search, metadata, setup instructions, workload planning and estimates. No provider probes. |
| `stackpaca mcp --read-only` | Adds login checks, targeted inventory, usage, operation inspection, verification and preparation of scoped change plans. |
| `stackpaca mcp --approved-only` | Adds only `apply_plan` for the operator-reviewed digest supplied via `STACKPACA_APPROVED_PLAN` when launching the server. Keep approval under operator control. |
| `stackpaca mcp` | Full access, including raw provider execution, local account changes and package installation. Only use with a trusted host and explicit tool permissions. |

Read `isError`, `complete` and the workload decision. For large inventories follow `next_offset` with `offset`. A targeted CLI query can return more detail. Permission annotations alone cannot enforce consent.

### Built-in agent

```sh
stackpaca agent "find where I can run a free Postgres for a side project and create it"
stackpaca agent "what is running on my accounts right now, and what costs money?"
stackpaca agent --read-only "plan the cheapest way to fine-tune a 7B model for 10 hours"
stackpaca agent            # interactive session
```

- **Engine:** `--engine api` calls the Claude Messages API directly. It uses `ANTHROPIC_API_KEY`, `ANTHROPIC_AUTH_TOKEN` or an `ant auth login` profile; the default model is `claude-opus-5-5` with effort `high`, and `--model`/`--effort` override them. `--engine claude-code` starts Claude Code with stackpaca attached, using your Claude Code login. `auto` (the default) picks the API when a key is set, otherwise Claude Code.
- **Safety:** read-only tools run freely. Every command that can change resources, install software or edit your records is shown and needs `y` in the terminal. Without a terminal it is declined unless you pass `--yes`. With the Claude Code engine, approvals follow your Claude Code permission settings. `--read-only` also removes Claude Code's Bash and edit tools and every MCP server except stackpaca, and it denies anything not pre-approved, so the agent can only read.
- **Tools run locally,** so provider CLIs use your own logins. Captured output has best-effort redaction. Avoid commands that expose credentials. Raw passthrough inherits terminal output and bypasses managed approvals and receipts.

## Extend the catalog

The built-in catalog is `catalog/providers.toml`, embedded at build time. To add or override entries without rebuilding, put `*.toml` files in `providers.d/` next to your config file (for example `~/Library/Application Support/stackpaca/providers.d/` on macOS):

```toml
[[provider]]
id = "my-homelab"
name = "My homelab"
categories = ["vps", "gpu"]
offer = "always-free"
free_tier = ["RTX 3090, 24 GB"]
signup = "https://example.com/"

[provider.cli]
bin = "ssh"
```

An entry with an existing id replaces the built-in one. Entries are validated on load. Review local files before setting `STACKPACA_TRUST_EXTENSIONS=1` to allow execution of local adapters, including probes and CLI passthrough. Managed operations require the built-in adapter.

## Budget

```sh
stackpaca estimate --rate 0.50 --hours 20 --extras 5 --available 100 --json
```

The estimator uses decimal arithmetic and exits 2 when the total exceeds the supplied budget. JSON and MCP leave the balance unknown when omitted. Legacy text mode assumes $100. No command enforces a cross-provider spending cap.

## Config and privacy

Config lives under `stackpaca/config.toml` in the OS config directory. Set `STACKPACA_CONFIG` to use another file. It holds account states, non-secret settings and agent defaults (`[agent] model`, `effort`, `engine`). Keep credentials in provider tools. Treat inventory and status output as private account metadata.

### Upgrading from Freecloud

Run the [install command](#install-once) to add the new binary, skill and MCP entry. Old host registrations and skills stay in place until you remove them. The new command is `stackpaca`, the Codex skill is `$stackpaca` and the Claude Code skill is `/stackpaca`.

`STACKPACA_CONFIG` takes precedence over `FREECLOUD_CONFIG`. With neither set, Stackpaca uses the existing `freecloud` directory if there is no `stackpaca` directory. This keeps account settings, custom providers and operation and deployment receipts together. No files move on startup. If both directories exist, select the intended config explicitly before making changes. Use `stackpaca doctor --json` to see the resolved path. The old model and OCI compartment settings remain fallbacks. Legacy approval and extension trust variables grant no permissions.

## Development

Run `cargo test --locked` for offline tests with temporary config, fake provider CLIs and a mock Claude API. Use `cargo build --locked && node scripts/check_starters.mjs` with Node 24+ to run the generated apps and test scheduled writes against local SQLite. See [AGENTS.md](AGENTS.md) for the module map and full checks. The [catalog guide](catalog/AGENTS.md) covers provider entries, quota models and regenerating the explorer.

The vendored [Neon agent skills](https://github.com/neondatabase/agent-skills) in `.agents/skills/` are distributed under the [Apache License 2.0](.agents/NEON-LICENSE).
