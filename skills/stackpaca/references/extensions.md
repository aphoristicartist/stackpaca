# Connect an optional agent tool

Use `list_extensions` or `stackpaca extend --json` for discovery. Ordinary deployments need no remote MCP. Preview one capability for the chosen host.

| Task | Preview | Exposure |
|---|---|---|
| Cloudflare docs | `stackpaca extend docs --host codex --json` | Search terms |
| Screenshot a public site | `stackpaca extend browser --host claude --json` | URL, rendered content and browser quota |
| Find public sources | `stackpaca extend search --host codex --json` | [Tavily](https://docs.tavily.com/documentation/mcp) sees queries and URLs. Crawling spends credits. |
| Extract a public page | `stackpaca extend extract --host claude --json` | [Firecrawl](https://docs.firecrawl.dev/mcp-server) sees URLs and content. Cap the page count. |
| Test code remotely | `stackpaca extend sandbox --host codex --json` | Files, network access and compute charges |
| Inspect Supabase development schema | `stackpaca extend database --project PROJECT_REF --host claude --json` | Read-only SQL can reveal rows and consume resources. |

Use a non-secret 20-character development project reference for Supabase. Keep private URLs, credentials, production rows and private source out of remote tools. For a free sandbox, compare `stackpaca systems compare code-check --json` first. The Cloudflare extension can incur charges.

Review endpoint, pricing, permissions and user-wide scope. After specific approval repeat the preview with `--run`. Preserve conflicts. Follow `next_action` for host authorization. Registration alone proves no access. Verify the expected tools and one non-sensitive result.

For approved removal use `codex mcp remove NAME` or `claude mcp remove --scope user NAME`. Revoke provider grants separately.
