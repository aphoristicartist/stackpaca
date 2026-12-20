# Stackpaca

**Build on free cloud tiers from the coding agent you already use.**

Tell **Codex** or **Claude Code** what you want to ship and what you can spend. Stackpaca helps your agent find services, combine them into a stack and check where the free tier runs out. Your agent writes the code, tests the integrations and asks before publishing.

> I run a photography club. Build a gallery where each member sees only their own photos. I won’t add a credit card. What would we outgrow first?

[Explore the resource map](#explore-the-resource-map) · [See the gallery plan](#how-stackpaca-chooses) · [Browse 85 example designs](research/systems.md)

## Get started

Paste this into your coding agent in the project you’re working on.

```text
Install Stackpaca for this coding agent using
https://raw.githubusercontent.com/aphoristicartist/stackpaca/main/INSTALL.md
Verify the installation locally. Leave my cloud accounts alone.
```

Start a fresh session after setup. Ask in your own words, or call **`$stackpaca`** in Codex or **`/stackpaca`** in Claude Code. You use your existing agent and model. No extra API key is needed for Stackpaca.

| When you want to… | Ask your agent |
|---|---|
| Start a project | “Build a waitlist for 200 signups a month. Show me two free options and recommend the simpler one.” |
| Reuse what you have | “I already use Neon. Keep my database. What would I need to add private file uploads?” |
| Go live | “Test this site locally. Show me what would go public, wait for my approval, then publish and check the live page.” |

## Why Stackpaca exists

A list of free services won’t tell you whether a whole app fits. A database and a file store can each look generous until you discover that every photo download uses some of the database’s transfer allowance.

Stackpaca gives your agent one way to answer that question across **573 services and tools**, including **373 recurring free offers**. A skill loads the guidance each task needs. A local Rust CLI handles the comparisons, account checks and supported deployments behind the scenes.

## How Stackpaca chooses

For the gallery, Stackpaca compares **18 card-free combinations** using sample traffic and no prior account setup.

![Cloudflare Workers serves the gallery. Supabase handles sign-in, photo records and private files in one project. Database responses and photo downloads share a transfer limit.](docs/gallery.svg)

- **Filter.** Keep any provider you require. Skip expiring credits for recurring work. A no-card request rules out offers with unclear card requirements.
- **Compare.** Check shared limits, then favor less setup and fewer accounts among viable options. Here, one Supabase project covers three features. Keeping an existing Neon database narrows the field to six combinations.
- **Find the breaking point.** In this example, database responses and downloads each use 1 GB a month. Together they use 2 GB of the modeled 5 GB allowance. Triple the traffic and the total reaches 6 GB. All 18 options hit a limit, so setup stops.

[Check Supabase pricing](https://supabase.com/pricing) · [See the ranking rules](CLI.md#how-mixed-stacks-are-ranked)

## Explore the resource map

[Download the project ZIP](https://github.com/aphoristicartist/stackpaca/archive/refs/heads/main.zip), unzip it and open `docs/index.html` in your browser. The map works offline without installing Stackpaca.

Choose **Members’ gallery** and switch traffic to **3×** to see which limit breaks first. Switch to **Gallery with Neon** to see what changes when you keep your database. Select any service to follow its connections, then choose **Copy agent prompt** to bring the plan into your project.

## What stays in your hands

Planning starts offline. You control account access, sign in with each provider and approve changes. Your agent should flag unknown usage and unclear pricing. A free-tier match can’t guarantee a zero bill.

Stackpaca can publish new Cloudflare Workers sites, APIs and scheduled jobs, and manage D1 databases and temporary Neon branches. For other services, your agent uses provider tools or guides you through setup.

[Installation](INSTALL.md) · [Agent skill](skills/stackpaca/SKILL.md) · [Full catalog](research/catalog.md) · [Technical reference](CLI.md) · [Contributing](AGENTS.md)
