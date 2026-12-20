# Compose a stack

Translate the app into roles. Send one space-separated `goal` to `start_goal` or run `stackpaca start` with the same roles. Omit the goal to discover choices.

| Need | Offline preview |
|---|---|
| Members, login, files and live data | `stackpaca start web postgres auth storage live --no-card --json` |
| Scheduled reports with a required database | `stackpaca start pipeline queue postgres=neon email --json` |
| A design plus another service | `stackpaca start file-portal redis --no-card --json` |
| Products outside the role list | `stackpaca start api provider/algolia provider/resend --json` |

- Pin a modeled role with `ROLE=PROVIDER`. A direct `provider/ID` requests setup and needs its own demand estimates. Use `--commercial` to exclude known personal-only plans and verify remaining terms. Use `--no-card` for explicit card-free offers.
- For a mix, check `composition.roles`, `designs`, `decision`, `rejected` and `unknowns`. Explain one viable choice, data flow and shared accounts. If blocked, report the conflict and any viable alternatives. Replay pinned choices with `composition.start_goal_args` as `start_goal` arguments or run `composition.preview` in the CLI. Select up to 16 items. Above 512 combinations the search may narrow. Report a shortlist when `exhaustive` is false.
- Replace sample demand in `composition.workload` with real inputs. Include other deployments sharing each pool. Pass just that object to `plan_workload` or `stackpaca plan --file - --json`. Set `budget_usd` to zero for a hard zero budget. Resolve unknowns before proceeding.
- Follow [setup](setup.md) with the pinned commands. Check `inventory_command` and account for every `manual_inventory` entry. An installed CLI alone proves no access.

The optional `starter` covers only the first role. Use each product’s returned docs to implement the integrations. Check runtime compatibility, retries, deduplication and timeouts. For shared auth, files and Postgres, test isolation with two users. Keep privileged keys in scoped server bindings. Use [deploy](deploy.md) for supported Workers artifacts and verify the other services separately.
