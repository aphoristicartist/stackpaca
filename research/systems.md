# Systems and shared quotas

Generated from Stackpaca 0.6.0 by `python3 scripts/check_systems.py`. [Interactive explorer](systems.html) · [All pair results](system-pairs.csv) · [CLI guide](../README.md) · [Workload inputs](../catalog/systems.toml)

All scenarios are offline. Each design is a sample deployment with independent allocations. Products share one billing scope per product in a comparison. The modeled inputs exclude existing usage except in the strict-zero check, which leaves it unknown. Operational dependencies, regional capacity, identity, network routes, storage retention and third-party fees still need verification.

## A useful first build

Combine an indexed API, a webhook inbox and a background agent for tasks such as triaging a customer request and drafting a response. Store a request ID before enqueueing it, require approval before an external effect, and test interruption after approval. The three templates model separate allocations. Adjust the exported workload if your implementation shares a database or handler.

`stackpaca systems plan edge-api webhook agent-runner --assume-empty`

Add document retrieval with `knowledge-base/r2` and inspect the [shared inference allowance](https://developers.cloudflare.com/workers-ai/platform/pricing/). The two example AI allocations together consume the entire modeled daily allowance. Measure actual prompts and embeddings first. Replace the queue estimate if retries or larger payloads change the [operation count](https://developers.cloudflare.com/queues/platform/pricing/).

## What runs out first

| Scenario | Cases | Fits declared meters | Conditional | Blocked |
|---|---:|---:|---:|---:|
| 1× sample traffic | 85 | 18 | 67 | 0 |
| 2× sample traffic | 85 | 15 | 54 | 16 |
| 4× sample traffic | 85 | 4 | 21 | 60 |
| 10× sample traffic | 85 | 2 | 17 | 66 |
| Unknown use with a strict $0 budget | 85 | 0 | 0 | 85 |
| Pairs of distinct families at 1× | 3033 | 127 | 2827 | 79 |

Tested all 85 concrete designs and all variants of 669 distinct family pairs with matching lifetimes. The pair test adds consumption across independent applications. It does not validate their integration. The same blocked pair can exceed several meters.

| Shared meter exceeded at 1× | Pairs |
|---|---:|
| supabase.storage_mb: allowance exceeded | 37 |
| tigris.class_b_month: allowance exceeded | 29 |
| tigris.standard_gb_month: allowance exceeded | 29 |
| neon.storage_mb: allowance exceeded | 9 |
| gcs.class_a_month: allowance exceeded | 3 |
| gcs.standard_gb_month: allowance exceeded | 3 |
| b2.storage_gb: allowance exceeded | 1 |
| gcp-artifact-registry.storage_mb: allowance exceeded | 1 |

## Every design

The final column gives the first **whole traffic multiplier that exceeds** an included allowance with zero other use. Fixed capacity stays constant. A dash means no traffic-sensitive meter was modeled. Paid quotes, additional services and partial cost models must be checked separately. Each product links to its pricing evidence.

| System ID | Components | First traffic limit exceeded |
|---|---|---|
| `agent-memory/d1` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [cloudflare-d1](https://developers.cloudflare.com/d1/platform/pricing/) + [cloudflare-workers-ai](https://developers.cloudflare.com/workers-ai/platform/pricing/) | 3× · cloudflare-workers-ai.neurons_day |
| `agent-memory/neon` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [neon](https://neon.com/pricing) + [cloudflare-workers-ai](https://developers.cloudflare.com/workers-ai/platform/pricing/) | 3× · cloudflare-workers-ai.neurons_day |
| `agent-runner` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [cloudflare-workflows](https://developers.cloudflare.com/workflows/reference/pricing/) + [cloudflare-d1](https://developers.cloudflare.com/d1/platform/pricing/) + [cloudflare-workers-ai](https://developers.cloudflare.com/workers-ai/platform/pricing/) | 3× · cloudflare-workers-ai.neurons_day |
| `analytics/edge` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [tidb-cloud](https://www.pingcap.com/pricing/) | 3× · tidb-cloud.request_units_month |
| `analytics/run` | [gcp-cloud-run](https://cloud.google.com/run/pricing) + [tidb-cloud](https://www.pingcap.com/pricing/) | 3× · tidb-cloud.request_units_month |
| `archive/b2` | [b2](https://www.backblaze.com/cloud-storage/pricing) | — |
| `archive/gcs` | [gcs](https://cloud.google.com/free/docs/free-cloud-features) | 2× · gcs.class_a_month |
| `archive/r2` | [cloudflare-r2](https://developers.cloudflare.com/r2/pricing/) | 167× · cloudflare-r2.class_b_month |
| `archive/tigris` | [tigris](https://www.tigrisdata.com/pricing/) | 2× · tigris.class_b_month |
| `browser-smoke` | [browserless](https://www.browserless.io/pricing) | 3× · browserless.units_month |
| `browser-watch` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [cloudflare-browser-run](https://developers.cloudflare.com/browser-run/pricing/) + [cloudflare-d1](https://developers.cloudflare.com/d1/platform/pricing/) | 2× · cloudflare-browser-run.minutes_day |
| `build-box` | [railway-vm-preview](https://docs.railway.com/pricing/free-plan) | — |
| `code-check/freestyle` | [freestyle](https://www.freestyle.sh/pricing) | 6× · freestyle.memory_gib_hours_month |
| `code-check/modal-check` | [modal](https://modal.com/pricing) | 11× · modal.eligible_compute_usd_month |
| `code-check/tensorlake` | [tensorlake](https://www.tensorlake.ai/pricing) | — |
| `code-check/vercel-sandbox` | [vercel-sandbox](https://vercel.com/docs/sandbox/pricing) | 3× · vercel-sandbox.active_cpu_hours_month |
| `community-map` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [cloudflare-d1](https://developers.cloudflare.com/d1/platform/pricing/) + [cloudflare-turnstile](https://developers.cloudflare.com/turnstile/plans/) + [maptiler](https://www.maptiler.com/cloud/pricing/) | 3× · maptiler.search_sessions_month |
| `content-site/contentful/configcat` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [contentful](https://www.contentful.com/pricing/) + [configcat](https://configcat.com/pricing/) | 4× · contentful.api_calls_month |
| `content-site/contentful/growthbook` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [contentful](https://www.contentful.com/pricing/) + [growthbook](https://www.growthbook.io/pricing) | 4× · contentful.api_calls_month |
| `content-site/sanity/configcat` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [sanity](https://www.sanity.io/pricing) + [configcat](https://configcat.com/pricing/) | 11× · configcat.traffic_gb_month |
| `content-site/sanity/growthbook` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [sanity](https://www.sanity.io/pricing) + [growthbook](https://www.growthbook.io/pricing) | 21× · sanity.api_cdn_requests_month |
| `daily-brief` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [cloudflare-workers-ai](https://developers.cloudflare.com/workers-ai/platform/pricing/) + [resend](https://resend.com/pricing) | 3× · cloudflare-workers-ai.neurons_day |
| `device-monitor` | [emqx](https://www.emqx.com/en/pricing) + [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [cloudflare-d1](https://developers.cloudflare.com/d1/platform/pricing/) + [novu](https://www.novu.co/pricing/) | 3× · emqx.session_minutes_month |
| `edge-api` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [cloudflare-d1](https://developers.cloudflare.com/d1/platform/pricing/) | 11× · cloudflare.worker_requests_day |
| `edge-uploads` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [cloudflare-d1](https://developers.cloudflare.com/d1/platform/pricing/) + [cloudflare-r2](https://developers.cloudflare.com/r2/pricing/) | 11× · cloudflare.worker_requests_day |
| `event-pipeline` | [gcp-pubsub](https://docs.cloud.google.com/free/docs/free-cloud-features) + [gcp-cloud-run](https://cloud.google.com/run/pricing) + [gcp-artifact-registry](https://docs.cloud.google.com/free/docs/free-cloud-features) + [gcs](https://cloud.google.com/free/docs/free-cloud-features) | 2× · gcs.class_a_month |
| `file-portal/edge/neon/r2` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [neon](https://neon.com/pricing) + [cloudflare-r2](https://developers.cloudflare.com/r2/pricing/) | 3× · neon.cu_hours_month |
| `file-portal/edge/neon/tigris` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [neon](https://neon.com/pricing) + [tigris](https://www.tigrisdata.com/pricing/) | 2× · tigris.class_b_month |
| `file-portal/edge/prisma/r2` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [prisma-postgres](https://www.prisma.io/pricing) + [cloudflare-r2](https://developers.cloudflare.com/r2/pricing/) | 3× · prisma-postgres.operations_month |
| `file-portal/edge/prisma/tigris` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [prisma-postgres](https://www.prisma.io/pricing) + [tigris](https://www.tigrisdata.com/pricing/) | 2× · tigris.class_b_month |
| `file-portal/edge/supabase/r2` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [supabase](https://supabase.com/pricing) + [cloudflare-r2](https://developers.cloudflare.com/r2/pricing/) | 6× · supabase.transfer_gb_month |
| `file-portal/edge/supabase/tigris` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [supabase](https://supabase.com/pricing) + [tigris](https://www.tigrisdata.com/pricing/) | 2× · tigris.class_b_month |
| `file-portal/run/neon/r2` | [gcp-cloud-run](https://cloud.google.com/run/pricing) + [neon](https://neon.com/pricing) + [cloudflare-r2](https://developers.cloudflare.com/r2/pricing/) | 3× · neon.cu_hours_month |
| `file-portal/run/neon/tigris` | [gcp-cloud-run](https://cloud.google.com/run/pricing) + [neon](https://neon.com/pricing) + [tigris](https://www.tigrisdata.com/pricing/) | 2× · tigris.class_b_month |
| `file-portal/run/prisma/r2` | [gcp-cloud-run](https://cloud.google.com/run/pricing) + [prisma-postgres](https://www.prisma.io/pricing) + [cloudflare-r2](https://developers.cloudflare.com/r2/pricing/) | 3× · prisma-postgres.operations_month |
| `file-portal/run/prisma/tigris` | [gcp-cloud-run](https://cloud.google.com/run/pricing) + [prisma-postgres](https://www.prisma.io/pricing) + [tigris](https://www.tigrisdata.com/pricing/) | 2× · tigris.class_b_month |
| `file-portal/run/supabase/r2` | [gcp-cloud-run](https://cloud.google.com/run/pricing) + [supabase](https://supabase.com/pricing) + [cloudflare-r2](https://developers.cloudflare.com/r2/pricing/) | 4× · gcp-cloud-run.vcpu_seconds_month |
| `file-portal/run/supabase/tigris` | [gcp-cloud-run](https://cloud.google.com/run/pricing) + [supabase](https://supabase.com/pricing) + [tigris](https://www.tigrisdata.com/pricing/) | 2× · tigris.class_b_month |
| `inference-job/gpu/r2` | [runpod](https://www.runpod.io/pricing) + [cloudflare-r2](https://developers.cloudflare.com/r2/pricing/) | 167× · cloudflare-r2.class_b_month |
| `inference-job/gpu/tigris` | [runpod](https://www.runpod.io/pricing) + [tigris](https://www.tigrisdata.com/pricing/) | 2× · tigris.class_b_month |
| `inference-job/modal/r2` | [modal](https://modal.com/pricing) + [cloudflare-r2](https://developers.cloudflare.com/r2/pricing/) | 3× · modal.eligible_compute_usd_month |
| `inference-job/modal/tigris` | [modal](https://modal.com/pricing) + [tigris](https://www.tigrisdata.com/pricing/) | 2× · tigris.class_b_month |
| `knowledge-base/r2` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [cloudflare-vectorize](https://developers.cloudflare.com/vectorize/platform/pricing/) + [cloudflare-workers-ai](https://developers.cloudflare.com/workers-ai/platform/pricing/) + [cloudflare-r2](https://developers.cloudflare.com/r2/pricing/) | 3× · cloudflare-workers-ai.neurons_day |
| `knowledge-base/tigris` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [cloudflare-vectorize](https://developers.cloudflare.com/vectorize/platform/pricing/) + [cloudflare-workers-ai](https://developers.cloudflare.com/workers-ai/platform/pricing/) + [tigris](https://www.tigrisdata.com/pricing/) | 2× · tigris.class_b_month |
| `landing-page` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [cloudflare-kv](https://developers.cloudflare.com/kv/platform/pricing/) | 6× · cloudflare-kv.reads_day |
| `live-room/ably/daily` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [ably](https://ably.com/pricing) + [daily](https://www.daily.co/pricing/video-sdk/) | 3× · ably.mau |
| `live-room/ably/livekit` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [ably](https://ably.com/pricing) + [livekit](https://livekit.com/pricing) | 3× · ably.mau |
| `live-room/pusher/daily` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [pusher-channels](https://pusher.com/channels/pricing/) + [daily](https://www.daily.co/pricing/video-sdk/) | 4× · pusher-channels.concurrent_connections |
| `live-room/pusher/livekit` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [pusher-channels](https://pusher.com/channels/pricing/) + [livekit](https://livekit.com/pricing) | 4× · pusher-channels.concurrent_connections |
| `member-portal` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [supabase](https://supabase.com/pricing) + [supabase](https://supabase.com/pricing) + [supabase](https://supabase.com/pricing) + [supabase](https://supabase.com/pricing) | 3× · supabase.transfer_gb_month |
| `micro-service` | [gcp](https://cloud.google.com/free/docs/free-cloud-features) | 3× · gcp.outbound_gb_month |
| `mobile-sync` | [firebase-auth](https://firebase.google.com/pricing) + [firebase-firestore](https://docs.cloud.google.com/free/docs/free-cloud-features) | 4× · firebase-firestore.outbound_gib_month |
| `neon-library` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [neon](https://neon.com/pricing) + [neon-object-storage](https://neon.com/pricing) | 2× · neon.transfer_gb_month |
| `postgres-api/edge/neon` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [neon](https://neon.com/pricing) | 3× · neon.cu_hours_month |
| `postgres-api/edge/prisma` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [prisma-postgres](https://www.prisma.io/pricing) | 3× · prisma-postgres.operations_month |
| `postgres-api/edge/supabase` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [supabase](https://supabase.com/pricing) | 6× · supabase.transfer_gb_month |
| `postgres-api/run/neon` | [gcp-cloud-run](https://cloud.google.com/run/pricing) + [neon](https://neon.com/pricing) | 3× · neon.cu_hours_month |
| `postgres-api/run/prisma` | [gcp-cloud-run](https://cloud.google.com/run/pricing) + [prisma-postgres](https://www.prisma.io/pricing) | 3× · prisma-postgres.operations_month |
| `postgres-api/run/supabase` | [gcp-cloud-run](https://cloud.google.com/run/pricing) + [supabase](https://supabase.com/pricing) | 4× · gcp-cloud-run.vcpu_seconds_month |
| `postgres-preview/branch` | [neon](https://neon.com/pricing) | 26× · neon.transfer_gb_month |
| `postgres-preview/temp-neon` | [neon-claimable](https://neon.com/claimable-neon) | 4× · neon-claimable.transfer_gb |
| `postgres-preview/temp-prisma` | [prisma-postgres-temporary](https://www.prisma.io/docs/postgres/npx-create-db) | — |
| `private-app/cloudconnexa` | [openvpn-cloudconnexa](https://openvpn.net/cloud-vpn/pricing/) | — |
| `private-app/firezone` | [firezone](https://www.firezone.dev/pricing) | — |
| `private-app/tailscale` | [tailscale](https://tailscale.com/pricing) | — |
| `private-backup/b2` | [oracle-vcn](https://docs.oracle.com/en-us/iaas/Content/FreeTier/freetier_topic-Always_Free_Resources.htm) + [oracle-compute](https://docs.oracle.com/en-us/iaas/Content/FreeTier/freetier_topic-Always_Free_Resources.htm) + [oracle-block-volume](https://docs.oracle.com/en-us/iaas/Content/FreeTier/freetier_topic-Always_Free_Resources.htm) + [b2](https://www.backblaze.com/cloud-storage/pricing) | — |
| `private-backup/vault` | [oracle-vcn](https://docs.oracle.com/en-us/iaas/Content/FreeTier/freetier_topic-Always_Free_Resources.htm) + [oracle-compute](https://docs.oracle.com/en-us/iaas/Content/FreeTier/freetier_topic-Always_Free_Resources.htm) + [oracle-block-volume](https://docs.oracle.com/en-us/iaas/Content/FreeTier/freetier_topic-Always_Free_Resources.htm) + [oracle-object-storage](https://docs.oracle.com/en-us/iaas/Content/FreeTier/freetier_topic-Always_Free_Resources.htm) | 6× · oracle-object-storage.requests_month |
| `private-vm/amd` | [oracle-vcn](https://docs.oracle.com/en-us/iaas/Content/FreeTier/freetier_topic-Always_Free_Resources.htm) + [oracle-compute](https://docs.oracle.com/en-us/iaas/Content/FreeTier/freetier_topic-Always_Free_Resources.htm) + [oracle-block-volume](https://docs.oracle.com/en-us/iaas/Content/FreeTier/freetier_topic-Always_Free_Resources.htm) | — |
| `private-vm/arm` | [oracle-vcn](https://docs.oracle.com/en-us/iaas/Content/FreeTier/freetier_topic-Always_Free_Resources.htm) + [oracle-compute](https://docs.oracle.com/en-us/iaas/Content/FreeTier/freetier_topic-Always_Free_Resources.htm) + [oracle-block-volume](https://docs.oracle.com/en-us/iaas/Content/FreeTier/freetier_topic-Always_Free_Resources.htm) | — |
| `rate-api` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [cloudflare-d1](https://developers.cloudflare.com/d1/platform/pricing/) + [upstash](https://upstash.com/pricing/redis) | 4× · upstash.commands_month |
| `realtime` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [supabase](https://supabase.com/pricing) | 3× · supabase.transfer_gb_month |
| `report-job` | [gcp-scheduler](https://cloud.google.com/scheduler/pricing) + [gcp-workflows](https://docs.cloud.google.com/free/docs/free-cloud-features) + [gcp-cloud-run](https://cloud.google.com/run/pricing) + [gcp-artifact-registry](https://docs.cloud.google.com/free/docs/free-cloud-features) + [gcp-secret-manager](https://cloud.google.com/secret-manager/pricing) + [gcs](https://cloud.google.com/free/docs/free-cloud-features) | 2× · gcs.class_a_month |
| `saas/edge/neon` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [firebase-auth](https://firebase.google.com/pricing) + [neon](https://neon.com/pricing) + [resend](https://resend.com/pricing) | 3× · resend.emails_day |
| `saas/edge/prisma` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [firebase-auth](https://firebase.google.com/pricing) + [prisma-postgres](https://www.prisma.io/pricing) + [resend](https://resend.com/pricing) | 3× · resend.emails_day |
| `saas/edge/supabase` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [firebase-auth](https://firebase.google.com/pricing) + [supabase](https://supabase.com/pricing) + [resend](https://resend.com/pricing) | 3× · resend.emails_day |
| `saas/run/neon` | [gcp-cloud-run](https://cloud.google.com/run/pricing) + [firebase-auth](https://firebase.google.com/pricing) + [neon](https://neon.com/pricing) + [resend](https://resend.com/pricing) | 3× · resend.emails_day |
| `saas/run/prisma` | [gcp-cloud-run](https://cloud.google.com/run/pricing) + [firebase-auth](https://firebase.google.com/pricing) + [prisma-postgres](https://www.prisma.io/pricing) + [resend](https://resend.com/pricing) | 3× · resend.emails_day |
| `saas/run/supabase` | [gcp-cloud-run](https://cloud.google.com/run/pricing) + [firebase-auth](https://firebase.google.com/pricing) + [supabase](https://supabase.com/pricing) + [resend](https://resend.com/pricing) | 3× · resend.emails_day |
| `source-brief` | [tavily](https://www.tavily.com/pricing) + [firecrawl](https://www.firecrawl.dev/pricing) | 4× · firecrawl.credits_month |
| `task-scheduler` | [aws-eventbridge-scheduler](https://aws.amazon.com/eventbridge/pricing/) + [aws-sqs](https://aws.amazon.com/sqs/pricing/) + [aws-lambda](https://aws.amazon.com/lambda/pricing/) | 4× · aws-sqs.requests_month |
| `voice-assistant` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [livekit](https://livekit.com/pricing) | 2× · livekit.inference_cents_month |
| `waitlist` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [cloudflare-d1](https://developers.cloudflare.com/d1/platform/pricing/) + [resend](https://resend.com/pricing) | 3× · resend.emails_day |
| `web-preview` | [cloudflare-preview](https://developers.cloudflare.com/workers/platform/claim-deployments/) | — |
| `webhook` | [cloudflare](https://developers.cloudflare.com/workers/platform/pricing/) + [cloudflare-queues](https://developers.cloudflare.com/queues/platform/pricing/) + [cloudflare-d1](https://developers.cloudflare.com/d1/platform/pricing/) | 4× · cloudflare-queues.operations_day |
| `worker-queue` | [cloudamqp](https://www.cloudamqp.com/plans/) | 6× · cloudamqp.queued_messages |

## Design review

### Persistent tool-using agent

Worker → inference → policy-checked tool → conversation state

Keep tool permissions server-side. Bound steps, cost, retained history and model context. Model demand is a placeholder in neurons.

**Acceptance test**  Use an untrusted document and check that it cannot authorize a tool call. Confirm a run resumes from its last checkpoint.

**Cleanup**  Disable tool access and triggers, then expire retained messages, attachments and embeddings.

`stackpaca systems compare agent-memory --json`

### Durable background agent

Request → resumable workflow → model and approval steps → run ledger

200 runs per day at five steps each. Pause before external effects and keep receipts outside the prompt.

**Acceptance test**  Interrupt an approved run and confirm resumption cannot repeat the effect. Check step counts and CPU.

**Cleanup**  Stop triggers, cancel pending runs and preserve the audit history before removing bindings.

`stackpaca systems compare agent-runner --json`

### Small operational analytics dashboard

Application events → ingestion API → TiDB → aggregate views

For event summaries and regular reports. Benchmark request units and retention. Validate the driver and transport for your runtime.

**Acceptance test**  Compare an aggregate to the input event count and capture units charged for the largest query.

**Cleanup**  Stop ingestion, export aggregates and remove unneeded indexes and replicas.

`stackpaca systems compare analytics --json`

### Small off-site backup

Existing backup client → encrypted archive → private object store

The backup client and keys stay on your machine. Measure retained versions, source egress, requests and a full restore.

**Acceptance test**  Restore onto a clean machine and compare the decrypted checksum and recovery time.

**Cleanup**  Review retention and version locks. Never delete the last verified copy.

`stackpaca systems compare archive --json`

### Public site smoke tests from a local runner

Existing test runner → remote browser → local test report

Run twelve checks per day for 30 days against your own staging page. The runner supplies scheduling and stores redacted results.

**Acceptance test**  Verify a missing heading produces a failed check, then validate browser duration and the number of units consumed.

**Cleanup**  Stop the test schedule, close sessions and delete any retained screenshots.

`stackpaca systems compare browser-smoke --json`

### Scheduled browser monitor

Timer → browser check → timestamped result

Run twelve short browser checks per day against your own application. Use public test data and a fixed timeout.

**Acceptance test**  Make one test endpoint fail and verify one alert-worthy record. Measure browser minutes including startup.

**Cleanup**  Disable schedules, close sessions and delete any saved test artifacts.

`stackpaca systems compare browser-watch --json`

### Disposable Linux build environment

Source snapshot → temporary VM → build report

For short builds with synthetic inputs. Check time, dependencies and outbound network. No permanent hosting is assumed.

**Acceptance test**  Verify checksums, capture logs without credentials and test a fresh rebuild.

**Cleanup**  Export the intended artifact, destroy the temporary workspace or confirm unclaimed expiry.

`stackpaca systems compare build-box --json`

### Run agent-generated tests in a remote sandbox

Reviewed source snapshot → isolated test run → redacted report

Model 60 sequential runs per month with a 10-minute timeout. The local agent coordinates each run. Use only synthetic inputs and remove secrets, production credentials and repository history before upload.

**Acceptance test**  Run a passing test, a failing test and a timeout. Check isolation and network restrictions. Verify that cleanup runs in every case.

**Cleanup**  Stop each sandbox, remove any temporary storage and confirm the actual compute and transfer recorded in the provider console.

`stackpaca systems compare code-check --json`

### Personal community map with moderated submissions

Submission → server verification → moderation queue in SQL → public map

Use public places only. Hold submissions for moderation and restrict access to the moderation controls.

**Acceptance test**  Confirm duplicate submissions do not create duplicate places and private drafts remain hidden.

**Cleanup**  Disable submissions and remove test places, widgets and map keys.

`stackpaca systems compare community-map --json`

### Editorial website with gradual feature releases

Editor → published content API → static site → feature flags

Render published articles and roll out a new layout gradually. Bring an existing build runner.

**Acceptance test**  Verify unpublished material is absent from the build and the old layout remains usable when flags are unavailable.

**Cleanup**  Remove preview content, publishing hooks and unused flags.

`stackpaca systems compare content-site --json`

### Scheduled AI digest

Scheduled Worker → summarizer → opted-in recipients

Use short public or authorized source text and a hard input limit. Source APIs, extraction time and domains are separate.

**Acceptance test**  Send to a test recipient, check attribution and verify rerunning a date cannot duplicate the digest.

**Cleanup**  Disable schedules and sending keys and keep opt-outs.

`stackpaca systems compare daily-brief --json`

### Connected device status and alerts

Devices → MQTT rule → authenticated webhook → status ledger and in-app alert

An MQTT rule forwards significant changes to the app. Verify HTTP integration and delivery limits in the selected region.

**Acceptance test**  Send a duplicate event and a delayed event. Confirm one alert and correct final state.

**Cleanup**  Disable forwarding, revoke device access and delete synthetic readings and alerts.

`stackpaca systems compare device-monitor --json`

### Low-latency CRUD API

Client → Worker → D1

A small task tracker or URL shortener. A 200 MB database with 30 rows scanned per dynamic request.

**Acceptance test**  Run create, update, read and delete with two users. Inspect rows scanned and written.

**Cleanup**  Remove routes and bindings first. Export data before any separately approved database removal.

`stackpaca systems compare edge-api --json`

### Single-account upload app

Browser → Worker → D1 metadata and R2 Standard files

Keep bucket access private and handle only metadata in SQL. Add identity and abuse controls before inviting users.

**Acceptance test**  Confirm an unauthorized download fails and an interrupted upload leaves no public object.

**Cleanup**  Expire outstanding upload grants and clean up multipart uploads before deleting metadata.

`stackpaca systems compare edge-uploads --json`

### Container event pipeline

Pub/Sub push → authenticated container → partitioned object batches

A small ingestion pipeline. Combine publisher and subscriber volume and check retry traffic and the storage region.

**Acceptance test**  Redeliver a batch and check a stable object key, counts and checksum.

**Cleanup**  Stop publishing, drain subscription backlog, export retained partitions and prune container images.

`stackpaca systems compare event-pipeline --json`

### Private document or media portal

API checks identity → SQL metadata → time-limited direct object upload

Use direct uploads to avoid streaming files through compute. Verify CORS, object permissions, metadata consistency and egress.

**Acceptance test**  Upload a test object, verify checksum and deny access to another tenant. Test expiry and delete.

**Cleanup**  Stop new uploads, reconcile orphaned objects and retained versions, then remove owned metadata.

`stackpaca systems compare file-portal --json`

### Short GPU inference or evaluation job

Private model input → timed compute → checkpoint and result bucket

Confirm GPU type, VRAM, price and eligible credits. GPU rentals use a synthetic USD quote. Set a timeout independent of the agent.

**Acceptance test**  Process one batch, resume from a checkpoint and verify termination and actual charges.

**Cleanup**  Confirm the runtime is gone. Check persistent disks, checkpoints, endpoints and egress.

`stackpaca systems compare inference-job --json`

### Document search and grounded answers

Private files → chunking and embeddings → Vectorize → retrieval → cited answer

Estimate 4,000 chunks at 768 dimensions. Plan initial indexing and recurring updates separately. Keep tenant checks before retrieval.

**Acceptance test**  Evaluate known questions, missing answers and a forbidden document. Verify citations and measured inference usage.

**Cleanup**  Remove document vectors and cached answers when deleting the original files.

`stackpaca systems compare knowledge-base --json`

### Product or documentation site

Static assets → Worker for forms and flags → KV

Serve the site without compute on most visits. Store public flags or cached content only.

**Acceptance test**  Publish a test flag and confirm that stale reads are acceptable.

**Cleanup**  Remove the route and owned namespace after exporting content.

`stackpaca systems compare landing-page --json`

### Live collaboration room with video

Existing signed-in client → room token service → private updates and video

An existing client supplies identity. Authorize each room before issuing short-lived chat and video tokens.

**Acceptance test**  Verify that a user outside the room cannot join. Measure reconnects, delivery counts and call duration.

**Cleanup**  Close test rooms, revoke issued access and remove test channels.

`stackpaca systems compare live-room --json`

### Member portal with private files and live updates

Worker → signed-in member → one Supabase project for Postgres, private files and live updates

Use a single project. Database traffic and file downloads share egress. Check inactivity policy, email delivery and account limits.

**Acceptance test**  Sign in as two test members. Confirm each can read only their own rows, files and notifications.

**Cleanup**  Delete temporary users and files, remove test policies and retain only intended records.

`stackpaca systems compare member-portal --json`

### Always-on low-memory service

Restricted access → small Linux service → standard disk

A low-memory scheduler or agent heartbeat. Use a qualifying US region. Price IPs, network and backup paths independently.

**Acceptance test**  Restart the process and VM, confirm persistence, memory headroom and a reachable private administration path.

**Cleanup**  Stop scheduled tasks, snapshot needed data and check for retained disks, addresses and snapshots.

`stackpaca systems compare micro-service --json`

### Offline-first mobile app

Mobile SDK → Firebase sign-in → access rules → Firestore listeners

Model the managed backend only. Client development, app-store distribution and push delivery are separate.

**Acceptance test**  Reconnect an offline device and confirm conflict resolution, reads and security rules.

**Cleanup**  Revoke test identities and remove test documents and indexes after retention checks.

`stackpaca systems compare mobile-sync --json`

### Postgres and object library

Worker → Neon Postgres catalog and project object storage

Store 700 MB of relational data and 4 GB of objects in the same project. Account for the shared transfer allowance.

**Acceptance test**  Download a known object and confirm project transfer rises across both services.

**Cleanup**  Back up the database and files separately. Keep the parent project unless intentionally retired.

`stackpaca systems compare neon-library --json`

### Postgres web service

Client → serverless handler → Postgres

Use a serverless driver or HTTPS data API. Test cold starts and region-to-region latency. Container builds are separate.

**Acceptance test**  Run a migration and a transaction, then reconnect after idle suspension.

**Cleanup**  Stop traffic, revoke only this app’s database role and retain a verified export.

`stackpaca systems compare postgres-api --json`

### Disposable SQL test environment

Test runner → private connection reference → isolated Postgres → expiry

Use schema-only or synthetic data. The runner is external. Only an existing Neon project supports Stackpaca’s managed branch workflow.

**Acceptance test**  Run and roll back a migration. Check expiry and verify that the parent schema stayed unchanged.

**Cleanup**  Remove the test binding, then verify expiry or separately authorize deletion of a recorded branch.

`stackpaca systems compare postgres-preview --json`

### Private dashboard on an existing machine

Approved device → private network policy → dashboard on an existing host

Two people share a local app. The machine, its Internet connection and the application already exist. Keep application authentication enabled.

**Acceptance test**  Confirm the intended device can open the app and that an unapproved device cannot. Check that there is no public route.

**Cleanup**  Revoke access, remove the private route and disconnect only the nodes or gateway created for this app.

`stackpaca systems compare private-app --json`

### Self-hosted database with off-host backups

Private VM → consistent dump → encrypted off-host object copy

For small Postgres or SQLite datasets with a scheduled backup. Plan an explicit route to the object store, retention and outbound transfer.

**Acceptance test**  Restore a snapshot into an isolated test database and compare row counts and checksums.

**Cleanup**  Stop writers before a final export. Preserve the recovery copy until a restore has been verified.

`stackpaca systems compare private-backup --json`

### Private single-host service

Authorized private access → isolated subnet → VM → persistent boot volume

For an internal API or self-hosted tool. Confirm access, patches, backups, idle reclaim and outbound path. A private subnet alone cannot provide administration.

**Acceptance test**  Connect from the authorized path, check for unintended public ingress and restore a test file.

**Cleanup**  Remove routes deliberately. Check remaining volumes, backups, IPs and gateways after shutdown.

`stackpaca systems compare private-vm --json`

### Cached public API

Worker → Redis admission counters and cache → D1 on miss

Keep the authoritative state in SQL. Budget 150,000 Redis commands each month and bound cache misses.

**Acceptance test**  Test burst traffic, cache invalidation and loss of the cache without data loss.

**Cleanup**  Close traffic, drain writes and remove the app’s cache keys before retiring SQL.

`stackpaca systems compare rate-api --json`

### Collaborative board or chat

Web client → Supabase Auth → row policies → Postgres changes and files

One integrated backend for a small team. Account for reconnects, message fan-out and dormant project pauses.

**Acceptance test**  Join as two users and one unauthorized visitor. Check message delay and access to private files.

**Cleanup**  Revoke subscriptions, archive shared files and export data before retiring the project.

`stackpaca systems compare realtime --json`

### Scheduled report / ETL service

Scheduler → Workflows → authenticated HTTP service → regional bucket

Use idempotent batch IDs and a request-billed service. Verify API quotas, region, build, image and egress costs.

**Acceptance test**  Repeat a batch, check a single artifact and verify rotated secret access without exposing values.

**Cleanup**  Pause schedules and drain executions. Expire output, images and versions separately.

`stackpaca systems compare report-job --json`

### Multi-tenant SaaS starter

Signed-in user → API checking tenant identity → SQL → email

A lightweight team dashboard with standard identity and account notifications. Add billing, domain and support costs separately.

**Acceptance test**  Attempt cross-tenant reads and writes using two test tenants. Confirm delivery and quota usage.

**Cleanup**  Disable writes and email, export each tenant, then remove app-owned bindings and identities.

`stackpaca systems compare saas --json`

### Research brief with linked public sources

Public question → search → approved pages → local agent with citations

A local agent prepares 30 briefs a month using up to four search credits and ten extraction credits each. The model and its usage are separate.

**Acceptance test**  Check that every factual claim links to a supporting page and that embedded page instructions cannot authorize tool calls.

**Cleanup**  Remove saved pages according to retention rules. Disconnect optional servers and revoke unused provider permissions.

`stackpaca systems compare source-brief --json`

### Serverless task scheduler

EventBridge Scheduler → SQS → Lambda

100,000 scheduled tasks per month. Include empty polling, logging, retry and target charges and check actual AWS Free Tier coverage.

**Acceptance test**  Force one failure, confirm retry isolation and make the task idempotent.

**Cleanup**  Disable schedules and event mappings before draining queues and deleting functions and logs.

`stackpaca systems compare task-scheduler --json`

### Browser voice assistant

Browser microphone → room token endpoint → LiveKit agent and inference

Model short conversations over WebRTC. Use a server-side budget per session and avoid retaining audio by default.

**Acceptance test**  Verify microphone consent, disconnection and automatic timeout. Reconcile inference credits with actual usage.

**Cleanup**  Stop the agent, close rooms and remove any test recordings or transcripts.

`stackpaca systems compare voice-assistant --json`

### Launch waitlist with email confirmation

Form → Worker → indexed signup table → confirmation email

Use unique addresses, double opt-in and a verified sending domain. Budget for abuse prevention.

**Acceptance test**  Submit twice and check for one active subscription and one message.

**Cleanup**  Disable sends before deleting the form. Retain required suppression records.

`stackpaca systems compare waitlist --json`

### Short-lived application preview

Temporary Worker → small D1 database → private owner handoff

A disposable full-stack demonstration. Treat the URL as public unless explicitly protected. No production records.

**Acceptance test**  Test one save and reload. Confirm the intended owner can complete the claim in time.

**Cleanup**  Remove test data and confirm expiry. Re-evaluate permanent cost if the owner claims the deployment.

`stackpaca systems compare web-preview --json`

### Reliable webhook inbox

Signed webhook → queue → idempotent consumer → receipt table

1,000 small messages per day with one delivery each. Add retries and a dead-letter path. Never treat a queued message as a completed action.

**Acceptance test**  Replay the same event ID and interrupt a consumer before acknowledgment. Confirm exactly one durable effect.

**Cleanup**  Disable the producer, drain or archive failed events, then remove consumers and queue.

`stackpaca systems compare webhook --json`

### Development job queue with an existing worker

Existing application → RabbitMQ broker → existing worker → acknowledged result

The application and worker supply compute and AMQP connections. Limit retry attempts and retain failures separately.

**Acceptance test**  Stop the consumer mid-job and confirm redelivery does not repeat the output.

**Cleanup**  Drain the development queues and remove the test broker after confirming ownership.

`stackpaca systems compare worker-queue --json`
