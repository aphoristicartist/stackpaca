# [![Stackpaca · Build more with free tiers](https://raw.githubusercontent.com/aphoristicartist/stackpaca/main/.github/readme/stackpaca.png)](https://stackpaca.pages.dev/)

<p align="center">
  <strong><a href="#get-started">Get started</a></strong> ·
  <strong><a href="https://stackpaca.pages.dev/">Blueprints</a></strong> ·
  <strong><a href="https://stackpaca.pages.dev/#example/gallery">Resource map</a></strong>
</p>

**Build on free cloud tiers from Codex or Claude Code.** Tell your agent what you’re making, which services to keep and what you can spend. Stackpaca compares service combinations and shows which quota you’ll hit first.

> Build a private gallery for my photo club. Each member should see only their own photos. No credit card. What breaks if traffic triples?

**The shared transfer limit.** In the [sample plan](https://stackpaca.pages.dev/#example/gallery), photo downloads and database responses use 2 GB a month. At [3× traffic](https://stackpaca.pages.dev/#example/gallery/3) they need **6 GB**, exceeding the 5 GB allowance. [See the math](#how-stackpaca-chooses).

## Get started

Paste this into **Codex** or **Claude Code**.

```text
Install Stackpaca for this coding agent using
https://raw.githubusercontent.com/aphoristicartist/stackpaca/main/INSTALL.md
Verify the installation locally. Leave my cloud accounts alone.
```

[Setup](INSTALL.md) uses Git and Rust to add the skill and local read-only tools to your agent profile. One install works across projects. No Stackpaca account or extra model API key is required.

**Start a fresh session.** Ask for the gallery above or describe your project in your own words. You can also type `$stackpaca` in Codex or `/stackpaca` in Claude Code.

## What would you build?

[Try all 66 pairings](https://stackpaca.pages.dev/) of the 12 blueprints without signing in or installing anything. Open a pair, change the traffic and choose **Build with AI** to copy a prompt with the stack, build steps and tests.

| Pair | Try asking your agent |
|:---:|---|
| [<img width="100" alt="Living city guide + Client review room" src="https://raw.githubusercontent.com/aphoristicartist/stackpaca/main/.github/readme/atlas-portal.png">](https://stackpaca.pages.dev/#example/atlas+portal) | [**Location scout**](https://stackpaca.pages.dev/#example/atlas+portal) <br> Map filming locations. Let the director annotate photos and approve a shortlist. |
| [<img width="100" alt="Agent job queue + Agent memory" src="https://raw.githubusercontent.com/aphoristicartist/stackpaca/main/.github/readme/jobs-memory.png">](https://stackpaca.pages.dev/#example/jobs+memory) | [**Research assistant**](https://stackpaca.pages.dev/#example/jobs+memory) <br> Resume interrupted research. Cite sources and ask before sending the report. |
| [<img width="100" alt="Feature test lab + Browser smoke tests" src="https://raw.githubusercontent.com/aphoristicartist/stackpaca/main/.github/readme/flags-monitor.png">](https://stackpaca.pages.dev/#example/flags+monitor) | [**Launch rehearsal**](https://stackpaca.pages.dev/#example/flags+monitor) <br> Test both signup flows in a browser. Stop the rollout if either fails. |
| [<img width="100" alt="Research radar + Change detective" src="https://raw.githubusercontent.com/aphoristicartist/stackpaca/main/.github/readme/research-watch.png">](https://stackpaca.pages.dev/#example/research+watch) | [**Paper tracker**](https://stackpaca.pages.dev/#example/research+watch) <br> Track papers I cite. If a result changes, email me both versions side by side. |

## How Stackpaca chooses

A pricing page tells you what one service includes. Stackpaca checks whether **the whole app fits**. The [resource map](https://stackpaca.pages.dev/#example/gallery) uses real planner results with sample traffic and an empty account profile.

[![Cloudflare Workers serves the gallery. Supabase handles member sign-in, photo records and private files. Database responses and downloads share one transfer allowance.](docs/gallery.svg)](https://stackpaca.pages.dev/#example/gallery)

1. **Apply your constraints.** The gallery has **18 combinations** on recurring free tiers with no card required. Trial credits don’t count. [Keep Neon for Postgres](https://stackpaca.pages.dev/#example/neon) and six remain.
2. **Add up shared usage.** Each month, database responses and downloads use 1 GB apiece. Tripling either alone would fit the [modeled Supabase limit](https://supabase.com/pricing). At 3× traffic, all 18 combinations hit a limit, so setup stops.
3. **Minimize setup.** Among viable options, [the planner](CLI.md#how-mixed-stacks-are-ranked) favors fewer new accounts. At normal traffic it picks Cloudflare Workers for hosting and one Supabase project for sign-in, Postgres and private files.

[Browser tests](https://stackpaca.pages.dev/#example/monitor) start on Cloudflare Browser Run. [Double the tests](https://stackpaca.pages.dev/#example/monitor/2) and the planner picks Browserless because the workload exceeds Browser Run’s daily minutes.

## From plan to deployment

The [skill](skills/stackpaca/SKILL.md) loads only the guidance your agent needs. A local Rust CLI searches [**573 services and tools**](research/catalog.md), including **373 recurring free offers**, and compares stacks offline. Your agent writes and tests the code.

> My budget is $0. Show which limits depend on assumed usage or sample prices. Stop if you can’t verify my budget. Test locally and ask before publishing.

**You control account access and approve changes.** A simulation can’t guarantee a zero bill. Check current usage, eligibility and pricing before you deploy.

Stackpaca can publish new sites, APIs and scheduled jobs on [Cloudflare Workers](skills/stackpaca/references/deploy.md). It can also manage [D1 databases and temporary Neon branches](skills/stackpaca/references/operations.md). For other services, your agent can walk you through setup.

[Provider catalog](research/catalog.md) · [85 example designs](https://github.com/aphoristicartist/stackpaca/blob/main/research/systems.md) · [CLI reference](CLI.md) · [Contributing](AGENTS.md)
