# Stackpaca v0.2 review for agent operators

Reviewed 13 December 2026. [Infrastructure roadmap and pricing sources](infrastructure-roadmap.md) · [Current skill](../skills/stackpaca/SKILL.md) · [Reproducible offline audit](audit_stackpaca.py)

> Historical assessment of v0.2. The [v0.3 guide](../README.md) documents implemented commands, access modes, limitations and current coverage. The counts and reproduced problems below refer to the original review.

**Build the next release around one promise.** Given a workload and a ceiling, Stackpaca should show what fits *this account*, explain what could cost money, reuse existing resources, and prove what changed. A credible answer can be “no verified fit.” Start with an ephemeral Postgres database and a durable Worker with D1. Add private VM networking once inventory can prove which resources already exist.

The current binary is useful for discovery and supervised operation. **I would hold unattended writes and strict zero-spend guarantees.** The write path accepts arbitrary provider arguments, eligibility is prose, and there is no durable operation record to resolve a timeout.

## What to preserve

- **One Rust implementation behind two agent interfaces.** [tools.rs](../src/tools.rs) already serves the [MCP server](../src/mcp.rs) and the [built-in agent](../src/agent.rs). The CLI also shares search and inventory. Put authorization and outcomes here once. Keep natural-language orchestration optional.
- **An offline catalog with provenance.** Typed TOML, per-entry links, caveats, parent accounts, validation, local extensions and the [removed-offer history](removed-offers.md) are valuable. Separating credits, application-based offers and recurring plans is the right foundation.
- **Good subprocess basics.** [runner.rs](../src/runner.rs#L115) passes arguments separately, closes stdin for captured calls, bounds retained output and terminates Unix process groups on timeout. Interactive logins stay in provider tooling. Preserve explicit command forwarding for people.
- **Useful operational signals.** Versioned inventory, per-query errors, exit 2 for partial inventory, masking of common secret fields, and temp-file replacement of configuration are worth keeping. [The tests](../tests/cli.rs) exercise the binary with fake CLIs and a local Claude API stand-in.
- **Research already covers much of the market.** Improving ten critical adapters will help agents more than adding another hundred signup pages. Separate the counts for discovery, inventory, verified usage and managed resource lifecycles.

## Measured coverage

The embedded catalog contains **507 entries**. There are 402 entries without a parent and 105 product entries with one. These counts include local tools and shared products. Of 48 supported tags, 47 are populated. There are 181 entries with a CLI, 131 with a direct authentication check and 127 with an inventory definition. Of 152 inventory query definitions, 129 require JSON.

| Tag | Entries | Recurring label | Any inventory | Recurring with inventory | Recurring with inventory and own auth check |
|---|---:|---:|---:|---:|---:|
| All | 507 | 328 | 127 | 84 | 55 |
| Database | 109 | 73 | 39 | 27 | 19 |
| PostgreSQL | 41 | 28 | 14 | 11 | 10 |
| Object storage | 62 | 19 | 33 | 11 | 10 |
| VPS | 57 | 7 | 24 | 4 | 3 |
| Network | 11 | 9 | 6 | 5 | 2 |
| GPU | 61 | 11 | 21 | 4 | 3 |
| Container | 61 | 31 | 29 | 16 | 10 |
| Kubernetes | 24 | 9 | 14 | 4 | 3 |
| Queue | 11 | 10 | 4 | 3 | 2 |
| Backup | 7 | 4 | 1 | 1 | 1 |
| DNS | 12 | 10 | 1 | 0 | 0 |
| Streaming | 0 | 0 | 0 | 0 | 0 |

Tags overlap. Recurring means labeled `always-free`, `monthly-free` or `free-plan`. The CLI's `--free` also includes four local tools. Own auth means a CLI identity check or configured API key probe on that entry. A parent login can support some additional products. A successful listing can still cover the wrong resource type. These definitions still need end-to-end verification. Of the 328, 61 are marked likely, nine unverified, and 58 lack a card requirement value.

## Findings to fix before unattended operation

The first six findings were reproduced offline. The final two follow from source review. Priorities reflect the impact on an agent acting without a person checking each argument.

| Priority | Observation | What to change and test |
|---|---|---|
| P0 | **Read-only still writes local state.** In a temporary home, MCP `--read-only` listed and executed `set_account_state`. It changed the test config. The tool sits outside the execution gate in both [definitions](../src/tools.rs#L160) and [dispatch](../src/tools.rs#L471). The built-in agent shares this path. | Represent effects explicitly. Filter discovery and enforce at dispatch, including local writes. Ensure `--yes` cannot widen read-only. Test direct calls with a byte-for-byte config comparison and every exposed tool's effect. |
| P0 | **Command failure looks like success.** A fake CLI exited 7. The inner status was `failed`, MCP returned `isError: false`, and the API agent maps every Rust `Ok` to success. See [capture](../src/tools.rs#L418), [MCP](../src/mcp.rs#L88) and [agent](../src/agent.rs#L438). | Use one typed outcome. A failed command or install must flag tool failure, preserving diagnostics and exit status. For mutations, timeout means outcome unknown. Reconcile before retrying. Keep partial inventory usable with explicit gaps. See [MCP tool error handling](https://modelcontextprotocol.io/specification/2025-11-25/server/tools). |
| P0 | **Inventory can give false confidence.** Empty selection returned `complete: true`. A fake Neon organization without an ID silently skipped the projects query and also returned complete. [Fan-out](../src/inventory.rs#L84) drops missing fields, [reporting](../src/inventory.rs#L205) drops failed joins and checks only returned statuses. | Report requested, selected, covered, skipped and failed scopes. Distinguish no checks, empty resources, partial and complete. Include missing dependencies, unsupported adapters, truncation and pagination. A creation preflight needs coverage of the requested type and account. |
| P0 | **Recurring-free search can return expiring capacity.** `find render postgres --free --json` returned both Render entries. The [product](../catalog/providers.toml#L9513) combines expiring Postgres and free volatile cache. The parent also has a Postgres tag. | Split the offers at the resource level and filter both parent and product matches. [Render](https://render.com/docs/free) expires free databases after 30 days and deletes them after a further 14-day grace period. Also separate free cluster management from running nodes. |
| P0 | **An exact budget match can fail.** `estimate --rate 0.10 --hours 3 --available 0.30` displayed $0.30 against $0.30 and exited 2. MCP also said over budget. [CLI](../src/main.rs#L1014) and [tool](../src/tools.rs#L384) use separate binary floating-point calculations and a default $100 balance. | Share decimal arithmetic with explicit units, currency, precision and provider rounding. Make available budget optional and unknown until supplied. Test equality, tiny per-request prices, minimum bills and whole-month repricing. Add `estimate --json`. |
| P1 | **Readiness and search conflate different facts.** Fake Neon matched `--ready` while auth failed. A direct D1 check returned “No status adapter” even though Cloudflare has one. `find vpc --free` returned zero results. Adding “private subnet” surfaced unrelated services. | [Search](../src/catalog.rs#L558) scores any matching word, even in caveats. [Readiness](../src/tools.rs#L303) rewards installation or account records. Keep lexical search for discovery. Separately filter workload requirements, resolve parent identity explicitly, then check product permission and remaining quota. |
| P0 | **Approval depends on the host and prompt.** [Project MCP configuration](../.mcp.json) enables arbitrary provider commands and installation. [Tool hints](../src/mcp.rs#L25) cannot enforce authorization. The API engine prompts by default, but `--yes` broadly approves. The [installer](../src/setup.rs#L35) can run remote shell scripts. | Ship an inspection-only project config after fixing the local write. Gate typed changes by policy. Separate raw provider execution and installation into explicit capabilities. Render the resolved executable, escaped argument boundaries, provider scope and actual installation source before approval. [MCP defines annotations as hints](https://modelcontextprotocol.io/specification/2025-11-25/schema#toolannotations). |
| P0 | **Secret handling is best effort.** [Agent diagnostics](../src/agent.rs#L438) preview inputs, [command results](../src/tools.rs#L423) echo arguments, installer streams are clipped without masking, and [name matching](../src/redact.rs#L6) cannot recognize every credential. Provider processes inherit the environment. | Default to a per-operation allowlist of returned fields. Keep secret creation and binding outside the model. Return opaque references only. Sanitize logs, errors, command previews and transcripts before rendering. Pass only required environment and provider context. Test with synthetic markers at every output boundary. |

### Additional engineering findings

- **Scope and pagination.** OCI inventory reads only the [object storage namespace](../catalog/providers.toml#L8451). The [GCP adapter](../catalog/providers.toml#L4675) lists projects but does not iterate them for instances and buckets. [GitHub](../catalog/providers.toml#L4893) caps its repository query at 200. [Supabase Storage](../catalog/providers.toml#L10788) lists projects. These checks cannot establish resource absence. Default selection [skips many product queries](../src/inventory.rs#L170) when their parent has any inventory.
- **Contract drift.** MCP publishes input schemas but optional values can silently default, and output schemas are absent. A misspelled filter can expand scope. Large reports [turn into clipped JSON text](../src/tools.rs#L449). A failed login can accompany CLI exit 0. [Setup](../src/main.rs#L843) with both `--run` and `--json` only prints a plan. Reject conflicting flags and invalid arguments explicitly. Return stable error codes and paged structured output.
- **Availability.** [Inventory](../src/inventory.rs#L205) and status spawn one thread per selection, each CLI can add two readers, and the [MCP loop](../src/mcp.rs#L122) handles calls serially. Bound global concurrency, use provider-specific rate limits, a whole-operation deadline, cancellation and resumable cursors. Preserve an error for every worker that fails.
- **Trust in extensions.** Local [catalog overrides](../src/catalog.rs#L261) can replace built-in command and API definitions. Validation checks basic URLs and arguments but cannot prove the effect of a command. Track the origin and digest, validate all endpoints and parent graphs, and require explicit trust before running extension probes. Make reading untrusted metadata possible without executing it.
- **Multiple agents.** The [config save](../src/config.rs#L174) uses atomic replacement, but long-lived clients can overwrite concurrent changes from stale snapshots. Lock and merge or use transactional state. Avoid saving an account as verified until its check succeeds. Scope credentials, budgets and resource identity by profile, organization, project, region and environment.
- **Packaging.** Nine project skills currently focus on Neon. The project lacks a discoverable cross-provider Stackpaca skill. The [agent prompt](../src/agent.rs#L25) assumes a single research persona. Keep personal budgets and machine-specific account history in private config. Remove the historic live-account table from distributable docs before publication. Generate docs and coverage in CI from the catalog, including verification dates.

## Target design

The skill interprets the request and explains tradeoffs. Rust resolves scope, computes cost, enforces authorization, records progress and verifies the result. MCP and the CLI expose the same operations. Any capable agent can use them without buying a second model call.

### Suggested interface for the next release

All commands and tools in this table are **proposals**. The [original draft](stackpaca-v0.2.md) describes the v0.2 surface only.

| CLI | MCP | Contract |
|---|---|---|
| `stackpaca capabilities --json` | `get_capabilities` | Discover supported operations, schemas, effects, versions and account context. Distinguish web-only, CLI forwarding, verified inventory, usage and managed lifecycle. |
| `stackpaca plan --file workload.json --json` | `plan_workload` | Read-only. Match hard constraints, list alternatives with rejection reasons, detect reusable resources, state the billable dependencies and return a proposed change set. |
| `stackpaca usage --scope … --json` | `get_usage` | Return measured, reserved, forecast, remaining, reset time, observation time, source and unknowns for each shared pool. Flag any metered query before using it. |
| `stackpaca apply --plan … --json` | `apply_plan` | Accept only a specific authorized plan. Recheck identity, inventory, price validity and remaining budget atomically where possible. Refuse drift and return a replacement plan. |
| `stackpaca operation get … --json` | `get_operation` | Recover progress after disconnect, show verified IDs, residual risk, pending steps and retry guidance. Stream typed events optionally with `--jsonl`. |
| `stackpaca verify … --json` | `verify_workload` | Check health, connectivity, persistence, actual exposure, quota and cleanup deadline against the plan. |
| `stackpaca destroy … --plan --json` | `plan_teardown` | Produce a separate, reviewable deletion plan for owned resources. Use the same apply path for approval, execution and confirmation. |

Example workload for a release test, with an illustrative response below. The absence of usage data must change the agent's next action.

```json
{
  "schema_version": 1,
  "purpose": "durable side project",
  "region_policy": ["EU"],
  "budget": {"currency": "USD", "monthly_max": "0.00", "allow_metered_overage": false},
  "requirements": {
    "database": {"engine": "postgres", "storage_gb": 0.7, "min_retention_days": 365},
    "objects": {"storage_gb": 4, "public": false},
    "network": {"private_database_endpoint": true}
  }
}
```

```json
{
  "schema_version": 1,
  "decision": "blocked",
  "can_apply": false,
  "maximum_monthly_cost": null,
  "rejected": [
    {"id": "render-postgres", "reason": "expires_before_retention"},
    {"id": "cloudflare-d1", "reason": "engine_mismatch"}
  ],
  "unresolved": ["private_endpoint_eligibility", "region_capacity", "shared_quota_remaining"],
  "next_action": "verify_plan_features_and_account_usage"
}
```

An agent must not silently relax EU placement, substitute SQLite, expose a database publicly or substitute a trial to force a result. Return a feasible alternative only when its changed assumptions are visible.

### Data model and decision rules

1. **Separate account, product, plan and meter.** Keep provider IDs as aliases. Each product needs supported regions and architectures, permitted uses, prerequisites, availability, retirement date, expiration, persistence, backups and recovery. Record card, paid-account requirement, signup eligibility and overage behavior as independent fields. Never infer region from headquarters.
2. **Make quotas composable.** Each meter needs quantity, unit, period, reset zone, scope or shared pool, included usage, rounding, price tiers and evidence. Use explicit GB vs GiB and distinguish requests, rows scanned, compute units, disk provisioned, disk consumed and storage over time. Record source URL, checked time, effective dates, confidence and recheck deadline per claim.
3. **Compute remaining capacity once.** For each shared meter, deduct measured usage and outstanding reservations, excluding amounts already observed in billing. Merge demand across all components. Price fixed fees, included quantities, tiered charges, minimums and network edges by direction. Show expected and upper-bound costs separately. Unknown required inputs propagate to an unknown bound. Expiring offers can qualify only for eligible temporary work.
4. **Classify spend risk.** Distinguish a provider-enforced stop, service suspension, automatic overage, whole-period repricing, an alert, and unknown behavior. A user budget constrains Stackpaca's decisions. It cannot cap spend from other tools. Under a strict ceiling, require a demonstrable bound for each billable dependency. [Google Cloud distinguishes alerts and supported spend caps](https://docs.cloud.google.com/billing/docs/how-to/budgets).
5. **Rank after filtering.** Prefer verified reusable capacity, then confirmed recurring offers, then allowed paid options. Show matched constraints and per-candidate rejection codes. Include plan/account eligibility and data freshness. Keep unknowns in a separate list. Never stack shared free allowances or automate multiple signups.
6. **Keep provider-specific evidence.** Expose scope, resource ID, type, lifecycle, owner, dependency IDs, expiration, health and billing status. Opt into field projections and paged detail. Preserve native IDs for follow-up checks. Return evidence for every conclusion an agent may act on.

### Execution and recovery

- Use one typed request/response model in Rust for CLI JSON, MCP input and output schemas, and the agent loop. Validate before resolving any default scope. Include `schema_version`, `operation_id`, `status`, `error.code`, `retryable`, `coverage`, `warnings`, `next_action` and `next_cursor`. Return summaries first. Keep provider output data separate from instructions.
- Keep [legacy MCP support](../src/mcp.rs#L7) for installed clients. Add contract tests for [2026-07-28 versioning](https://modelcontextprotocol.io/specification/2026-07-28/basic/versioning), including per-request metadata and legacy negotiation, plus [structured results and errors](https://modelcontextprotocol.io/specification/2026-07-28/server/tools). Check an SDK against these tests before replacing the small stdio server.
- Offer **catalog-only**, **inspect**, **apply approved plans**, and **expert passthrough** modes. Use a user-controlled approval channel or an existing scoped grant. Bind approval to immutable plan digest, scope, limits, audience and expiration. A model-supplied boolean or a plan hash alone grants nothing. Keep raw execution outside the unattended tool set.
- Build a small adapter interface for inventory, usage, quote, diff, apply, read-back and deletion. Use reviewed official CLI argument templates and versioned fixture tests first. Add official APIs only where they improve structured data, idempotency or coverage. Keep external engines optional. Generate version-aware skill help like [Supabase's CLI guidance](https://supabase.com/docs/reference/cli/supabase-projects-list).
- Journal intent **before** each remote action in transactional local state. Reserve spend per account and period across concurrent agents. Use provider idempotency keys when available, stable request identities, ownership tags and recorded IDs. After uncertain completion, read back by scope and intended unique identity. Never blindly retry a create, adopt a same-name resource, or roll back a pre-existing one.
- Give ephemeral resources a provider-native expiry where available. Otherwise record who will run cleanup, when and how missed runs are detected. A local CLI may be offline at expiry. Never guarantee a shutdown based only on an agent timer. Treat retained data and paid attachments as separate cleanup decisions. Verify resource absence and reconcile late charges.
- Keep authentication interactive when required. Direct credentials and claim links to the intended user through provider interfaces or a local credential broker. Test process output, logs and persisted state. Give the agent a binding reference and a health check result.
- Expose the skill with an installable, versioned artifact, CLI help and a schema compatibility range. Use progressive disclosure for database, networking, storage and GPU details. Keep volatile prices in the catalog. Add a cost ceiling for the optional built-in model loop as a separate budget from infrastructure.

## Delivery order and release gates

| Milestone | Deliverable | Release gate |
|---|---|---|
| 1. Trust | Fix read-only behavior, error propagation, coverage, product inheritance, budget arithmetic, redaction and Render labeling. Add an R2 product. | The six offline failures above become regression tests. Neither MCP nor either built-in engine can escalate read-only. No synthetic secret reaches a model-facing channel. |
| 2. Planning | Add typed offers and read-only planning for Cloudflare, Neon, Prisma, B2, OCI and GCP. Add account usage where available. | Reject every hard-constraint violation in a versioned set of realistic fixtures. Label unknowns and show who pays for every dependency. |
| 3. Lifecycle | Support one expiring database preview and one durable Worker + D1 stack. Ship the matching skill, JSON schemas, operation journal and cleanup plans. | A replay creates no duplicates. Recover from a simulated crash after remote success. Denials cause no writes. Cleanup preserves reused resources and reports every residual attachment. |
| 4. Private infrastructure | Add OCI, GCP, Hetzner and AWS networks and compute, then short GPU jobs with checkpoints, duration limits and verified teardown. | A private-only request never creates public ingress. Parallel jobs cannot reserve the same remaining budget. An interrupted job leaves a discoverable recovery record. |

Track **verified task completion** across a fixed workload suite, false claims of free eligibility, duplicate creations, unknown coverage reported as empty, spend overruns, residual billable resources, manual interventions and response size. Require zero unauthorized writes and zero false guarantees in release fixtures. Run the same cases through CLI JSON, MCP and a mock model. Keep any live integration matrix separate, opt-in, budgeted and disposable.

## Reproduce the review

From the repository root on Unix with Python 3.11 or later, run the following commands.

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
cargo build --locked
python3 research/audit_stackpaca.py
```

The Rust checks passed with seven unit tests and 22 integration tests. The audit emits observations from the current catalog and a temporary configuration with a fake Neon executable. It intentionally probes **local** state changes inside the temporary directory. It is a diagnostic, so a successful exit means the audit ran. Inspect the observations for the behavior under review.

Scope covered all Rust modules, the CLI tests, catalog structure and counts, project integrations, skills inventory and research notes. The infrastructure roadmap checks selected high-value products against official documentation. I did not authenticate to accounts, call a live model, install provider CLIs, provision resources, measure live capacity or reverify all 507 entries. Installed CLI versions, actual entitlements, taxes and available regions still require account-specific evidence.
