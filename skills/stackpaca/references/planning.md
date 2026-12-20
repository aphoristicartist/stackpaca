# Compare offers, designs and demand

## Single products

| Need | MCP | CLI |
|---|---|---|
| Candidates | `search_providers` | `stackpaca find postgres --free --json` |
| All recurring offers | `search_providers` with `free_only` | `stackpaca providers --free --json` |
| Category tags | `list_categories` | `stackpaca categories --json` |
| Terms and pricing | `get_provider` | `stackpaca info cloudflare-r2 --json` |
| Meters and adapters | `get_capabilities` | `stackpaca capabilities --provider neon --json` |
| Hourly cost | `estimate_cost` | `stackpaca estimate --rate 0.50 --hours 4 --extras 1 --available 5 --json` |

Keep the requested region, lifetime, commercial use, card and network constraints. `--no-card` requires explicit evidence. `--verified` filters source checks. Confirm eligibility and current official pricing. Headquarters cannot establish deployment region. Exclude trials, previews and one-time credits from recurring capacity.

For a shortlist, use a small `limit`. Pass `next_offset` as `offset` or `stackpaca find --free --offset N --json` with the same filters to continue. `--configured` uses local hints. `--ready` repeats live login checks on each request. For authorized account checks see [access, inventory and usage](setup.md).

## Complete designs

- Find exact IDs with `search_systems` or `stackpaca systems list backup --json`. All terms and providers must match. Follow `next_offset` with `offset`.
- Rank alternatives with `compare_systems` or `stackpaca systems compare file-portal agent-memory --no-card --json`. Each result combines one variant per family. Pin exact IDs to stay within 256 combinations.
- Inspect a design with `get_system` or `stackpaca systems show agent-runner --json`. Check roles, integration, acceptance test and cleanup. Only `managed_resource` identifies a managed action.
- Size one to eight exact designs with `plan_systems` or `stackpaca systems plan edge-api webhook agent-runner --load 2 --budget-usd 0 --json`. Keep recurring and ephemeral designs separate. Traffic and paid quantity scale. Fixed allocations stay fixed. Inspect `first_traffic_limit` and `pressure`.
- Pass `usage` keyed by provider with `used` and `reserved` maps or `--usage-file FILE`. Missing usage makes headroom optimistic. Reserve `assume_empty` or `--assume-empty` for labeled simulations. Replace example quotes with real prices.

## Actual workload

Edit the returned `workload` or `stackpaca systems export edge-api --json`. Pass the object directly to `plan_workload` or pipe JSON to `stackpaca plan --file - --json`. To rank products, vary one component by category.

```json
{"budget_usd":0,"no_card":true,"components":[{"category":"postgres","demand":{"storage_mb":700}}]}
```

Inspect `alternatives` and `skipped`. Pin products by `provider` for usage and reservations. This example uses synthetic usage.

```json
{"budget_usd":0,"components":[{"provider":"cloudflare-d1","demand":{"databases":1,"max_database_mb":200,"rows_read_day":1500000},"used":{"databases":2,"total_storage_mb":600,"rows_read_day":100000},"reserved":{"rows_read_day":50000}}]}
```

Use exact meter keys and one scope per product. Omitted demand counts as zero. Include existing use and outstanding reservations once per pool. Account for storage retention, network routes, NAT, IPs, requests and egress. For GPU jobs include runtime limits, checkpoints, independent shutdown and persistent disks.

For paid work use a separate quote component, for example `{"provider":"runpod","quote":{"unit":"GPU-hour","rate_usd":0.4,"quantity":1.6,"minimum_units":1,"increment":0.5}}` at a hypothetical rate. Supply billable quantity after allowances. The planner applies the minimum, rounds up to the increment and adds `extras_usd`.

Read `known_subtotal_exact`, `unknowns` and `rejected`. Strict mode or a zero budget blocks unresolved checks. A null maximum cost is unknown. `fits_declared_meters` covers only supplied meters. Plans here never authorize deployment.
