# Setup and access

## Host integration

Preview `stackpaca init --dry-run --json`. Select `--host codex` or `--host claude` to limit scope. By default `init` installs the skill and registers a local read-only MCP for each detected host. If no host is detected, select a host with `--no-mcp` for the skill alone. After authorization, repeat without `--dry-run`. Preserve conflicts and reopen the host.

## Provider access

1. Use `setup_steps` or `stackpaca setup ID --json` for one provider. For a goal, use `start_goal` or `stackpaca start GOAL --json`. Use `provider/ID` to disambiguate. Show only missing packages, permissions and signup links.
2. Review package source, install scope and PATH. With permission, use the returned `composition.install_command` or `stackpaca start GOAL --install --check --json` for a single goal. This skips shell installers. Inspect any manual installer first.
3. Let the user finish signup and run the returned login command privately, for example `stackpaca login cloudflare`. Keep credentials in the official client or a secret manager. Remote [extensions](extensions.md) have separate sign-ins.
4. Resume with `composition.check_command` or `stackpaca start GOAL --check --json`. Check `access_verified` and each step. `complete` covers only the requested checks. Confirm manual steps independently.

## Inspect an existing account

Scope `check_auth` and `get_inventory` with `providers`, or run `stackpaca status --provider ID --json` and `stackpaca inventory --provider ID --json`. Check `auth`, `checked_via`, resource types, errors and `coverage.gaps`. Follow MCP `next_offset` with `offset`. Inventory exit 2 means incomplete. A partial or truncated list cannot establish absence.

Use `get_usage` or `stackpaca usage --provider ID --json` for catalog limits. Authorized live reads use `live=true` or `--live` for AWS Free Tier. Add `--scope ID` for D1 database counts by Cloudflare account or Neon branch counts by project. Confirm the active plan, other usage, billing delays and reset periods separately.
