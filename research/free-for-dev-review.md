# Free-for-dev review for this setup

Checked 2026-10-29. Source: [free-for-dev](https://github.com/ripienaar/free-for-dev), compared with the existing stackpaca catalog and the providers' own current pricing/docs. This is a prioritised review of relevant categories, not an exhaustive audit of every entry in the repository. Account eligibility and services can change. Existing user accounts are shown as `have` in local configuration; all newly catalogued accounts start as `unknown`.

## Best additional capacity for ML research

| Service | Ongoing free offer | Practical limits / fit | Source |
|---|---|---|---|
| [Deepnote](https://deepnote.com/) | Free plan advertises basic machines with 2 vCPU / 5 GB RAM, up to 5 projects. | Interactive CPU feature engineering and notebooks. Free project hardware stops after 8 continuous hours; inactivity can stop it earlier. Scheduled notebooks are on paid plans. “Unlimited” is subject to irregular or extremely high usage controls. | [Pricing](https://deepnote.com/pricing), [long-running jobs](https://deepnote.com/docs/long-running-jobs), [machine hours](https://deepnote.com/docs/machine-hours), [scheduling](https://deepnote.com/docs/scheduling) |
| [JetBrains Datalore](https://datalore.jetbrains.com/) | Cloud Free includes 120 CPU S machine-hours/month and 10 GB storage. CPU S has 2 vCPU and 4 GB RAM. | Two notebooks in parallel. Free plan does not include paid GPU machines. A Cloud trial may be presented at sign-up; rely only on Cloud Free. | [Pricing](https://www.jetbrains.com/datalore/buy/), [machine specs](https://www.jetbrains.com/help/datalore/machine-options.html), [monthly quota clarification](https://datalore-forum.jetbrains.com/t/120-hours-in-community-plan-per-month-or-total/1196) |
| [Lightning AI](https://lightning.ai/) | One active CPU Studio free at a time; one free 4-CPU Studio according to billing documentation. | Four-hour restarts on the free plan; phone verification. GPU credits advertised “to start” are promotional and expire: do not count them as a recurring GPU allowance. Storage above 10 GB is billed according to the billing documentation; verify current account limits and whether a card is needed for paid resources. | [Pricing](https://lightning.ai/pricing), [billing](https://lightning.ai/docs/platform/overview/faq/billing) |
| [Weights & Biases / CoreWeave Forge](https://wandb.ai/) | Free personal experiment tracking and model asset management. | Useful across Kaggle, Modal and paid GPUs. The current pricing page lists 5 GB/month storage on Free, while free-for-dev still mentions 100 GB; verify privacy and project settings. | [Current pricing](https://coreweave.com/forge-pricing) |
| [Hugging Face](https://huggingface.co/join) | Model and dataset repositories, static Spaces; limited free ZeroGPU exception for qualifying personal accounts. | Good for sharing artifacts and demos. Current Spaces docs say creating new Gradio or Docker Spaces generally requires a paid plan, except up to two free ZeroGPU Gradio Spaces for eligible personal accounts; don't assume a free standalone CPU container. GPU Space inference is not a general-purpose training entitlement. | [Spaces docs](https://huggingface.co/docs/hub/spaces-overview) |

## Web apps and data

| Service | Ongoing free offer | Practical limits / fit | Source |
|---|---|---|---|
| [Apply.Build](https://apply.build/) | EU-hosted free tier: 0.5 vCPU, 512 MiB RAM and 5 GB storage. No card advertised. | Shared resource allocation, not a full VM; check deployment/runtime limits and availability. A small provider, so keep independent backups and avoid assuming production SLA. | [Provider](https://apply.build/), [terms](https://www.apply.build/terms) |
| [Deplexo](https://deplexo.com/) | Free small container with 128 MB RAM and 250 MB disk; advertises no sleep and no card. | Resource-constrained, suitable for tiny Rust or web services; independently verify reliability and persistence before depending on it. | [Provider](https://deplexo.com/use-cases/side-project) |
| [Render](https://render.com/) | 750 free web-service instance-hours per workspace/month. | Sleeps after 15 minutes idle, ephemeral filesystem, cold start; free database is deleted after 30 days, so use the existing Neon DB instead. Overage can bill if a payment method is added. | [Free-tier docs](https://render.com/docs/free) |
| [MotherDuck](https://motherduck.com/) | Lite includes 10 GB storage and 10 Pulse compute-hours/month. No card required for Lite. | Good for DuckDB-based dataset exploration; not a replacement for Neon Postgres for transactional apps or object storage. | [Pricing](https://motherduck.com/product/pricing/) |
| [MongoDB Atlas](https://www.mongodb.com/cloud/atlas/register) | Free M0 cluster includes 512 MB storage. | Useful only when a document database is a better fit than the already connected Neon/Cloudflare databases. | [Pricing](https://www.mongodb.com/pricing) |
| [Resend](https://resend.com/) | 3,000 emails/month and 100/day on Free. | Transactional email for app sign-in/notifications; domain verification and sending policies apply. | [Pricing](https://resend.com/pricing/) |
| [Healthchecks.io](https://healthchecks.io/) | 20 job monitors on Hobbyist. | Detect missed training jobs and failed backup schedules; the service monitors jobs but does not run them. | [Pricing](https://healthchecks.io/pricing/) |
| [CircleCI](https://circleci.com/) | 30,000 credits/month, up to 6,000 minutes on small Docker machines. | CI minutes, not a general free VPS or GPU training platform; machine class and workflow usage consume credits differently. | [Pricing](https://circleci.com/pricing/) |

## Corrections and exclusions

- The [free-for-dev list](https://github.com/ripienaar/free-for-dev) accepts services with at least a year of a time-bucketed free tier; that is broader than your requirement for indefinitely recurring allowances. It also includes some expired starter offers in individual descriptions. Always use the provider's current terms.
- Render's **web** tier recurs, but its free Postgres is deleted 30 days after creation. Do not count it as an ongoing database.
- Lightning's free **CPU** Studio is ongoing as currently advertised; the “up to 80 GPU hours” is calculated from initial promotional credits and does not qualify as a recurring GPU offer.
- Old lists often say W&B Free has 100 GB storage. Current CoreWeave Forge pricing lists 5 GB/month for Free and 100 GB/month for Pro. Confirm account-specific terms.
- Hugging Face's current documentation adds a paid-plan restriction for creating ordinary Gradio/Docker Spaces. Treat its listed ZeroGPU exception separately and verify eligibility and limits.
- Do not confuse CPU-based notebooks, web-service CI minutes, app sandboxes, and GPU training hours; their policies and hardware are not interchangeable. No reviewed service provides a verified new recurring, general-purpose free GPU training quota that should be added to Kaggle and Modal.

## CLI use

The new entries appear in `stackpaca providers` and `stackpaca signup`. An account marked `unknown` is not assumed absent. Entries marked `console` are signup/documentation links, not authenticated CLI integrations. The HF, Render, W&B, CircleCI, and MongoDB Atlas entries forward to their respective official CLIs only if those CLIs are installed and authenticated; exact command support differs by vendor. None of these services has been signed up for or authenticated by this research.
