# Provider catalog snapshot

Stackpaca lists **573 entries across 427 provider groups** from `catalog/providers.toml`. It can run official CLIs for 228 entries. Most recent check 2026-12-15. Confirm current limits on each provider's pricing page. `stackpaca providers`, `stackpaca find` and `stackpaca info <id>` show the same data with your local account state.

Offer counts: `always-free` 238, `monthly-free` 77, `free-plan` 58, `local-tool` 4, `application` 5, `student` 1, `cheap-paid` 61, `pay-as-you-go` 47, `credits` 62, `component` 13, `ephemeral` 6, `beta` 1.

Confidence: `verified` = checked on the provider's own page; `likely` = official page partly blocked or indirect; `unverified` = secondary sources only.

## GPU and ML compute (49)

| ID | Provider | Offer | Free tier / price | Card | CLI | Confidence |
|---|---|---|---|---|---|---|
| `baidu-aistudio` | [Baidu PaddlePaddle AI Studio](https://aistudio.baidu.com/) | monthly-free | Daily free GPU compute for notebooks (third-party sources cite 8-12 h/day V100 32 GB via compute points) | no |  | unverified |
| `kaggle` | [Kaggle Notebooks](https://www.kaggle.com/docs/notebooks) | monthly-free | Notebooks on 2x NVIDIA T4 16 GB: about 30 GPU-hours/week (floating quota shown in account settings); TPU: about 20 hours/week (reported; not in official docs) | no | `kaggle` | likely |
| `modal` | [Modal](https://modal.com/pricing) | monthly-free | Starter includes $30/month of eligible compute shared by functions, scheduled jobs and code sandboxes; 3 seats, 250 containers, 10 concurrent GPUs and 200 depl… | ? | `modal` | verified |
| `tencent-cloud-studio` | [Tencent Cloud Studio](https://cloudstudio.net/docs/guide/billing/machine_time/compute-time-introduction/) | monthly-free | 2 free machine-hours (机时) per day via daily check-in, valid 7 days, usable on 10+ CPU/GPU specs; Bonus machine-hours on first linking a Tencent Cloud account | no |  | verified |
| `colab` | [Google Colab](https://colab.research.google.com/signup) | free-plan | Free GPU/TPU notebook runtimes (usually T4), dynamic unpublished limits; Up to 12 h runtime lifetime, idle timeout | no |  | verified |
| `datalore` | [JetBrains Datalore](https://www.jetbrains.com/datalore/buy/) | free-plan | Cloud Free: 120 CPU S machine hours, 10 GB storage, 2 notebooks in parallel; No GPU on Cloud Free; Cloud plan adds 6 credits per member for GPUs/advanced CPUs | no |  | verified |
| `deepnote` | [Deepnote](https://deepnote.com/pricing) | free-plan | Unlimited Basic machines (2 vCPU, 5 GB RAM), up to 3 editors and 5 projects; No GPU on Free; Team plan includes $50/month of GPU usage | no |  | verified |
| `intel-tiber` | [Intel Tiber AI Cloud](https://ai.cloud.intel.com/) | free-plan | Standard tier: free access to learning notebooks on Intel Xeon/Gaudi/GPU hardware (limits not published); Free credits for startups through Intel Liftoff | ? |  | unverified |
| `lightning` | [Lightning AI Studios](https://lightning.ai/pricing) | free-plan | 1 free CPU Studio (4 CPU / 16 GB default) running 24/7 with a restart every 4 hours; Up to 30 one-time credits: 5 at signup, 25 more after adding a card (about… | no | `lightning` | verified |
| `paperspace` | [Paperspace (DigitalOcean) Gradient Notebooks](https://docs.digitalocean.com/products/paperspace/pricing/) | free-plan | Free GPU (M4000 8 GB) and free CPU (C4) notebook machines on the Free plan; 5 GB storage, public projects, auto-shutdown | ? | `pspace` | verified |
| `amd-devcloud` | [AMD Developer Cloud](https://www.amd.com/en/developer/resources/cloud-access/amd-developer-cloud.html) | application | $100 complimentary credit for accepted AMD AI Developer Program members (expires 30 days after deposit); 1x MI300X 192 GB or 8x MI300X configurations, Jupyter… | no |  | verified |
| `google-trc` | [Google TPU Research Cloud (TRC)](https://sites.research.google/trc/about/) | application | Free Cloud TPU quota for accepted researchers (pool of 1,000+ TPU devices), typically a time-limited grant | yes |  | verified |
| `autodl` | [AutoDL](https://www.autodl.com/docs/price/) | cheap-paid | 1 month 炼丹会员 (member pricing) on signup; verified students keep member pricing; 20 GB free file storage, 20 GB free network drive, 30 GB free images | no |  | likely |
| `featurize` | [Featurize (蒜粒方块)](https://featurize.cn/) | cheap-paid | 30 GB free cloud disk; 1-hour trial voucher after first ¥5 top-up | no |  | verified |
| `gpushare` | [恒源云 Gpushare Cloud](https://www.gpushare.com/docs/product/price/) | cheap-paid | Vouchers via tasks/events (docs section 白嫖大法); 50 GB /hy-tmp per instance | no |  | likely |
| `hetzner-gex` | [Hetzner GPU dedicated servers (GEX)](https://www.hetzner.com/dedicated-rootserver/matrix-gpu/) | cheap-paid | GEX45 RTX PRO 4000 Blackwell 24 GB: €214/month or €0.3429/h + €209 setup; GEX63 RTX PRO 6000 96 GB €999/month | yes |  | verified |
| `openbayes` | [OpenBayes (贝式计算)](https://openbayes.com/pricing) | cheap-paid | Free trial on GPU tiers; signup voucher ¥10 after first ¥10 top-up; Public datasets and tutorials | no | `bayes` | verified |
| `thunder` | [Thunder Compute](https://www.thundercompute.com/pricing) | cheap-paid | RTX A6000 48GB $0.35/h, A100 80GB $1.09/h, H100 $3.20/h (per-minute) | yes | `tnr` | verified |
| `baseten` | [Baseten](https://www.baseten.co/pricing/) | pay-as-you-go | Dedicated T4 $0.63/h, L4 $0.85/h, A10G $1.21/h, A100 $4.00/h (per-minute) | yes |  | verified |
| `beam` | [Beam](https://www.beam.cloud/pricing) | pay-as-you-go | Serverless RTX 4090 $0.69/h (+CPU/RAM, per-ms billing); on-demand machines RTX 4090 from $0.66/h, L4 from $1.05/h, H100 from $2.97/h | yes | `beam` | verified |
| `cerebrium` | [Cerebrium](https://www.cerebrium.ai/pricing) | pay-as-you-go | Hobby plan $0/month + compute: 3 apps, 5 concurrent GPUs, first 100 GB storage free | yes |  | verified |
| `clore` | [Clore.ai](https://clore.ai/marketplace) | pay-as-you-go | Marketplace of ~11,000 GPUs priced by hosts (consumer RTX cards typically cheapest); see live marketplace | no |  | likely |
| `cloudrift` | [CloudRift](https://www.cloudrift.ai/pricing) | pay-as-you-go | RTX 4090 $0.36/h, RTX 5090 $1.25/h, A100 SXM $1.40/h, H100 SXM $3.00/h; 5-15% off for 1 week-3 month reservations | yes |  | verified |
| `crusoe` | [Crusoe Cloud](https://www.crusoe.ai/cloud/pricing) | pay-as-you-go | L40S $1.50/h, A100 80GB PCIe $2.00/h, H100 $4.50/h on-demand (spot cheaper) | yes |  | likely |
| `digitalocean-gpu` | [DigitalOcean GPU Droplets](https://docs.digitalocean.com/products/droplets/details/pricing/) | pay-as-you-go | RTX 4000 Ada $0.76/h, L40S $1.57/h, MI300X $2.59/h, H100 $4.41/h (per-second, 60 s minimum) | yes | `doctl` | verified |
| `e2e-networks` | [E2E Networks (TIR / GPU Cloud)](https://www.e2enetworks.com/pricing) | pay-as-you-go | T4 ₹30/h ($0.45), L4 ₹49/h ($0.57), L40S ₹102/h ($1.20), A100 40GB ₹179/h ($1.98), H100 ₹379/h ($3.99) | yes |  | verified |
| `hyperstack` | [Hyperstack (NexGen Cloud)](https://www.hyperstack.cloud/gpu-pricing) | pay-as-you-go | A4000 $0.15/h, RTX A6000 $0.50/h, A100 80GB $1.40/h, H100 PCIe $2.70/h; spot A6000 $0.40/h | yes |  | verified |
| `ionet` | [io.net (IO Cloud)](https://cloud.io.net/) | pay-as-you-go | RTX 4090 ~$0.42/h, H100 SXM ~$2.60/h (trackers; live prices in console) | yes |  | likely |
| `jarvislabs` | [Jarvislabs](https://jarvislabs.ai/pricing) | pay-as-you-go | A30 $0.41/h (spot $0.29), L4 $0.44/h, A100 40GB $0.89/h, A100 80GB $1.49/h, H100 $3.49/h (per-second) | yes | `jl` | verified |
| `koyeb-gpu` | [Koyeb serverless GPUs](https://www.koyeb.com/pricing) | pay-as-you-go | Free CPU instance and free 5 h Postgres on the platform (no free GPU) | yes | `koyeb` | verified |
| `lambda` | [Lambda Cloud](https://lambda.ai/pricing) | pay-as-you-go | Quadro RTX 6000 $0.69/h, A6000 $1.09/h, A10 $1.29/h, A100 40GB $1.99/h, GH200 $2.59/h, H100 SXM $4.89/h (1x) | yes |  | verified |
| `massed-compute` | [Massed Compute](https://massedcompute.com/pricing) | pay-as-you-go | Entry from $0.36/h; RTX A5000 $0.44/h, RTX A6000 $0.55-0.57/h, RTX 6000 Ada $0.79/h, H100 SXM $3.43/h | yes |  | verified |
| `nebius` | [Nebius AI Cloud](https://nebius.com/prices) | pay-as-you-go | Free egress/ingress, public IPs and Managed Kubernetes control plane | yes | `nebius` | verified |
| `novita` | [Novita AI GPU Instances](https://novita.ai/gpus-console/explore) | pay-as-you-go | 60 GB free container disk per instance | yes |  | likely |
| `ovhcloud-ai` | [OVHcloud Public Cloud GPU and AI Notebooks](https://www.ovhcloud.com/en/public-cloud/prices/) | pay-as-you-go | GPU VM Quadro RTX 5000 $0.60/h; AI Notebooks/Training L4 $0.91/h, V100S $1.01/h, L40S $1.69/h, CPU notebooks $0.04/h | yes | `ovhai` | verified |
| `prime-intellect` | [Prime Intellect Compute](https://www.primeintellect.ai/compute) | pay-as-you-go | Aggregated on-demand GPUs from many clouds; H100 ~$3.50/h listed (cheaper community/spot offers vary) | yes | `prime` | likely |
| `runpod` | [Runpod](https://www.runpod.io/pricing) | pay-as-you-go | RTX A5000 $0.27/h, RTX 3090 $0.50/h, A40 $0.59/h, H100 PCIe $2.89/h; Serverless 16 GB from $0.58/h (per-second) | yes | `runpodctl` | verified |
| `salad` | [SaladCloud](https://salad.com/pricing) | pay-as-you-go | Consumer GPUs from $0.015/h (lowest priority); RTX 3090 $0.09-0.20/h, RTX 4090 $0.16-0.44/h by priority tier (vCPU/RAM included) | yes |  | verified |
| `saturn` | [Saturn Cloud](https://saturncloud.io/plans/hosted/) | pay-as-you-go | Free account to try the platform; free compute allowance no longer published | yes |  | likely |
| `scaleway-gpu` | [Scaleway GPU Instances](https://www.scaleway.com/en/pricing/gpu/) | pay-as-you-go | L4 €0.79/h; L40S, H100 PCIe/SXM and B300 also available (Paris) | yes | `scw` | verified |
| `sfcompute` | [SF Compute](https://sfcompute.com/) | pay-as-you-go | H100 cluster time ~$3.00/GPU-h reserved; spot/resale capacity cheaper | yes |  | likely |
| `shadeform` | [Shadeform](https://www.shadeform.ai/) | pay-as-you-go | Marketplace across 30+ GPU clouds at provider prices; see live marketplace | yes |  | likely |
| `tensordock` | [TensorDock](https://www.tensordock.com/) | pay-as-you-go | Consumer GPUs from $0.12/h, RTX 4090 from $0.35/h, A100 SXM4 from $1.80/h, H100 SXM5 from $2.25/h | yes |  | likely |
| `vast` | [Vast.ai](https://vast.ai/pricing) | pay-as-you-go | Marketplace: RTX 3090 from ~$0.14/h, RTX 4090 ~$0.37/h, RTX 5090 ~$0.50/h, A100 SXM ~$0.55/h, H100 SXM ~$2.16/h (verified hosts, 2026-12-01) | no | `vastai` | verified |
| `verda` | [Verda (formerly DataCrunch)](https://verda.com/pricing) | pay-as-you-go | Tesla V100 $0.268/h (spot $0.134), RTX A6000 $0.933/h, A100 40GB $1.759/h, H100 SXM5 $5.508/h (spot half price) | yes | `verda` | verified |
| `voltage-park` | [Voltage Park](https://www.voltagepark.com/pricing) | pay-as-you-go | H100 from $1.99/GPU-h on-demand, no contract | yes |  | verified |
| `akash` | [Akash Network](https://akash.network/pricing/gpus/) | credits | $1 trial credit valid 30 days, no card; trial deployments up to 24 h and GPUs up to RTX 3090 | no |  | verified |
| `alibaba-pai` | [Alibaba Cloud PAI (DSW free trial)](https://help.aliyun.com/zh/pai/getting-started/free-trial-guide) | credits | DSW notebooks: 750 CU-hours over 3 months (250/month), ~107 h on 1x A10 24 GB (6.991 CU/h); EAS inference: ¥500 voucher for 1 month | no |  | verified |
| `lium` | [Lium (Bittensor subnet 51)](https://lium.io/) | credits | $5 signup credit when enabled (one account per IP) | no | `lium` | verified |

## AI inference APIs (53)

| ID | Provider | Offer | Free tier / price | Card | CLI | Confidence |
|---|---|---|---|---|---|---|
| `cloudflare-workers-ai` | [Cloudflare Workers AI](https://developers.cloudflare.com/workers-ai/platform/pricing/) | always-free | 10,000 Neurons/day free on Workers Free and Workers Paid, reset 00:00 UTC; LLMs (e.g. gpt-oss-120b, Llama), embeddings, image, speech models in the catalog | no | `wrangler` | verified |
| `cohere` | [Cohere](https://cohere.com/pricing) | always-free | Trial (evaluation) key: 1,000 API calls/month; Chat 20 req/min per model (Command A+, Command R family); Embed 2,000 inputs/min; Rerank 10 req/min | no |  | verified |
| `google-ai-studio` | [Google AI Studio (Gemini API)](https://ai.google.dev/gemini-api/docs/pricing) | always-free | Free tier on Gemini 4 Hydrogen, Gemini 3.8 Flash, 3.6 Flash, 3.5 Flash-Lite, 3.1 Flash-Lite, 3 Flash Preview, 2.5 Flash-Lite, Gemma 4; Free Gemini Embedding 2,… | no |  | verified |
| `groq` | [Groq](https://console.groq.com/docs/models) | always-free | gpt-oss-120b / gpt-oss-20b / qwen3.8-27b: 30 RPM, 1K RPD, 8K TPM, 200K TPD each; whisper-large-v3(-turbo): 20 RPM, 2K RPD, 7.2K audio s/hour, 28.8K audio s/day | no |  | verified |
| `iflytek-spark` | [iFlytek Spark (讯飞星火)](https://xinghuo.xfyun.cn/sparkapi) | always-free | Spark Lite (model 'lite', 4K max output) free to use; Periodic limited-time free campaigns for new Spark-X models | no |  | likely |
| `modelscope` | [ModelScope API-Inference (魔搭)](https://modelscope.cn/docs/model-service/API-Inference/intro) | always-free | Daily free API-Inference via short-lived 'Mo-li' points: about 200/day for login + 50 for linking an Alibaba Cloud account (expire after 24h); Flagship models… | no | `modelscope` | likely |
| `nvidia-nim` | [NVIDIA NIM APIs (build.nvidia.com)](https://build.nvidia.com/faq) | always-free | Free hosted NIM endpoints for prototyping via the NVIDIA Developer Program; About 40 requests/min per account (community-reported), no token cap stated | no |  | likely |
| `openrouter` | [OpenRouter](https://openrouter.ai/pricing) | always-free | 25+ free (:free) models from 4 free providers; Free models: 20 requests/min, 50 requests/day | no |  | verified |
| `ovhcloud-ai-endpoints` | [OVHcloud AI Endpoints](https://www.ovhcloud.com/en/public-cloud/ai-endpoints/) | always-free | Anonymous use without an API key: 2 requests/min per IP per model; Free playground for all 20+ models | no |  | verified |
| `requesty` | [Requesty](https://www.requesty.ai/pricing) | always-free | Free plan: all free models, 200 requests/day; Routing, caching, fallbacks, spend analytics, EU data residency; no card | no |  | verified |
| `sambanova` | [SambaNova Cloud](https://cloud.sambanova.ai/plans) | always-free | Free tier (no payment method): gpt-oss-120b and gemma-4-31B-it at 20 RPM, 20 RPD, 200K tokens/day; Developer tier (card linked): 60 RPM, 12,000 RPD, 20M tokens… | ? |  | likely |
| `siliconflow` | [SiliconFlow (硅基流动)](https://siliconflow.cn/models) | always-free | CN site: ~26 permanently free models (price 0), e.g. Qwen3-8B, Qwen3.5-4B, GLM-4-9B-0414, DeepSeek-R1-0528-Qwen3-8B: 1000 RPM / 50K TPM each; Free GLM-5.3-Flas… | no |  | verified |
| `zai` | [Z.ai (Zhipu international)](https://docs.z.ai/guides/overview/pricing) | always-free | Free models: GLM-4.7-Flash, GLM-4.5-Flash, GLM-4.6V-Flash (input, cached input and output all free) | no |  | verified |
| `zhipu` | [Zhipu BigModel (智谱开放平台)](https://docs.bigmodel.cn/cn/guide/start/pricing) | always-free | Free models: GLM-4.7-Flash (200K ctx), GLM-4-Flash-250414 (128K), GLM-Z1-Flash, GLM-4.6V-Flash, GLM-4V-Flash, GLM-4.1V-Thinking-Flash; Free image/video generat… | no |  | verified |
| `cartesia` | [Cartesia](https://cartesia.ai/pricing) | monthly-free | Free plan: 20K credits per month (TTS Sonic and STT Ink); $1 of prepaid voice-agent usage per month | no |  | verified |
| `elevenlabs` | [ElevenLabs](https://elevenlabs.io/pricing/api) | monthly-free | Free plan: 10k credits per month; API on Free: 10,000 characters on Eleven v4/v3/Multilingual v2, 20,000 on Turbo-class models, 4.5 h Scribe batch STT, 2.5 h r… | no |  | verified |
| `llamacloud` | [LlamaCloud / LlamaParse (LlamaIndex)](https://www.llamaindex.ai/pricing) | monthly-free | 10,000 free credits every month on Pay-as-you-go (Fast parse = 1 credit/page, so ~10K pages; Agentic = 10 credits/page); 5 concurrent parse jobs | no |  | verified |
| `ollama-cloud` | [Ollama Cloud](https://ollama.com/pricing) | monthly-free | Free plan: small monthly usage on a set of starter models, resets monthly from signup; 3 concurrent requests on Pay as you go / free | no | `ollama` | verified |
| `vercel-ai-gateway` | [Vercel AI Gateway](https://vercel.com/docs/ai-gateway/pricing) | monthly-free | $5/month AI Gateway credit per Vercel team (starts on first request); Free Tier eligible model subset, lower per-model rate limits | no |  | verified |
| `vertex-ai` | [Google Cloud AI (Gemini Enterprise Agent Platform, formerly…](https://cloud.google.com/products/gemini-enterprise-agent-platform/pricing) | monthly-free | Always-free AI APIs: Cloud Vision 1,000 units/month; Cloud Natural Language 5,000 units/month | yes | `gcloud` | verified |
| `ibm-watsonx` | [IBM watsonx.ai](https://www.ibm.com/products/watsonx-ai/pricing) | free-plan | Foundation models: up to 300,000 tokens/month; Machine learning tools: up to 20 Capacity Unit Hours/month | ? |  | likely |
| `nomic` | [Nomic (Atlas / Nomic Embed)](https://www.nomic.ai/pricing) | free-plan | Current nomic.ai Free plan: limited agent requests on the Nomic AEC design platform, no card; Nomic Embed models remain open-weight (run locally via Ollama/lla… | no |  | unverified |
| `pollinations` | [Pollinations.ai](https://enter.pollinations.ai/) | free-plan | Daily Pollen grant for logged-in users by tier; quests earn extra (amounts not in official docs); Free static site hosting at *.pollinations.app | no |  | unverified |
| `deepseek` | [DeepSeek API](https://api-docs.deepseek.com/quick_start/pricing) | cheap-paid | deepseek-flash: $0.15 input / $0.60 output per 1M tokens off-peak ($0.30 / $1.20 peak) | ? |  | verified |
| `featherless` | [Featherless AI](https://featherless.ai/pricing) | cheap-paid | Pay-as-you-go from $5 (credits never expire); Chat plan $25/mo flat for personal use | yes |  | verified |
| `minimax` | [MiniMax API](https://platform.minimax.io/docs/pricing/overview) | cheap-paid | MiniMax-M3.1-Flash $0.15 input / $0.60 output per M tokens; MiniMax-M3 $0.30 / $1.20 (50% off) | yes |  | verified |
| `baidu-qianfan` | [Baidu Qianfan (百度千帆)](https://cloud.baidu.com/doc/qianfan/s/wmh4sv6ya) | pay-as-you-go | ERNIE-5.5-Flash-Preview promo ¥0.001/1K input, ¥0.004/1K output (peak); half price 22:00-08:00 | no |  | likely |
| `chutes` | [Chutes](https://chutes.ai/pricing) | pay-as-you-go | Per token, e.g. DeepSeek-V3.2 $1.00/M in and out; private GPUs from $2.25/h | yes | `chutes` | verified |
| `deepinfra` | [DeepInfra](https://deepinfra.com/pricing) | pay-as-you-go | DeepStart startup program: about 50B free tokens (at DeepSeek V4 Flash prices) for 12 months, by application | yes |  | likely |
| `fal` | [fal](https://fal.ai/pricing) | pay-as-you-go | Free account; occasional promotional free credits (expire after 1 week to 1 year); Free browser tools (background remover, upscaler) on fal.ai | yes | `fal` | verified |
| `hyperbolic` | [Hyperbolic](https://www.hyperbolic.ai/docs/general/billing-payments) | pay-as-you-go | $1 credit after phone verification (does not unlock inference on its own) | yes |  | verified |
| `mistral` | [Mistral AI (Studio / La Plateforme)](https://mistral.ai/pricing) | pay-as-you-go | Prepaid pay-as-you-go credits, or Pro plan $14.99/mo with an included API allowance | yes |  | verified |
| `moonshot` | [Moonshot AI / Kimi API](https://platform.kimi.ai/docs/pricing/limits) | pay-as-you-go | Minimum $1 recharge to start (Tier0: 1 concurrency, 3 RPM, 1.5M TPD); $5 voucher after $5 cumulative recharge | yes |  | verified |
| `replicate` | [Replicate (Cloudflare)](https://replicate.com/pricing) | pay-as-you-go | Select models can be run for free for a short while before billing setup is required; Some public models can be tried free in the browser | yes |  | verified |
| `together` | [Together AI](https://www.together.ai/pricing) | pay-as-you-go | $0.15/M input, $0.60/M output (gpt-oss-120B); minimum first purchase $15 | yes |  | verified |
| `xai` | [xAI (Grok API)](https://docs.x.ai/docs/models) | pay-as-you-go | Reported: $150/month credits for teams that opt into data sharing after spending $5 (eligible countries) | yes |  | unverified |
| `ai21` | [AI21 Labs](https://www.ai21.com/pricing/) | credits | Free trial: $10 credits for 7 days, no credit card | no |  | verified |
| `alibaba-bailian` | [Alibaba Cloud Model Studio / Bailian (DashScope)](https://www.alibabacloud.com/help/en/model-studio/new-free-quota) | credits | New users: separate free quota per model, typically 1M tokens each (Qwen text, vision, ASR, image models), valid 90 days from activation; International: only S… | ? |  | verified |
| `assemblyai` | [AssemblyAI](https://www.assemblyai.com/pricing) | credits | Free signup, no card: up to 185 hours of pre-recorded transcription and up to 333 hours of streaming transcription | no |  | verified |
| `cerebras` | [Cerebras Inference](https://www.cerebras.ai/pricing) | credits | $5 one-time trial credit, expires 30 days after grant; Trial limits e.g. gpt-oss-120b 5 RPM, 1M tokens/day | yes |  | verified |
| `deepgram` | [Deepgram](https://deepgram.com/pricing) | credits | $200 free credit, no expiry, no card required (about 43,000 minutes of Nova-3 transcription) | no |  | verified |
| `fireworks` | [Fireworks AI](https://fireworks.ai/pricing) | credits | $1 starter credit; 10 RPM account-wide with no payment method or no credits | no | `firectl` | verified |
| `gladia` | [Gladia](https://www.gladia.io/pricing) | credits | 50€ free credits on signup (async from 0.16€/h on Solaria-3, so ~300 h); Self-serve: 25 concurrent async / 30 concurrent real-time requests | no |  | verified |
| `jina` | [Jina AI (Elastic)](https://jina.ai/api-dashboard/rate-limit) | credits | New users get an auto-generated API key with free tokens usable on all models (embeddings, reranker, reader, search); Reader r.jina.ai works without a key at 2… | no |  | verified |
| `mixedbread` | [Mixedbread](https://www.mixedbread.com/pricing) | credits | Starter plan: $5 one-time credits, no card required; Starter limits: 3 workspace users, 3 stores, 100 queries and 6,000 upload requests per minute | no |  | verified |
| `nebius-token-factory` | [Nebius Token Factory (ex Nebius AI Studio)](https://nebius.com/token-factory/prices) | credits | Initial credits for new users (amount not published; third parties report about $1); Nebius Builder program promo codes: $25 Token Factory credits (cap $50 per… | ? |  | likely |
| `scaleway-genai` | [Scaleway Generative APIs](https://www.scaleway.com/en/pricing/model-as-a-service/) | credits | First 1,000,000 tokens free (applied to the most expensive tokens first); 60 minutes of audio transcription free | yes | `scw` | verified |
| `speechmatics` | [Speechmatics](https://www.speechmatics.com/pricing) | credits | Start free with $100 in credits (STT, add-ons and TTS share one balance); TTS: first 1M characters free (~20 hours) | no |  | verified |
| `stability` | [Stability AI Platform API](https://platform.stability.ai/pricing) | credits | 25 free credits on signup (1 credit = $0.01; e.g. ~8 Stable Image Core images) | no |  | verified |
| `tencent-hunyuan` | [Tencent Hunyuan (腾讯混元)](https://cloud.tencent.com/document/product/1729/97731) | credits | One-time 1M tokens shared across Hunyuan text models (a13b, role, translation, vision) on first activation, valid 1 year; Separate 1M tokens for Hunyuan-embedd… | no |  | verified |
| `unstructured` | [Unstructured](https://unstructured.io/pricing) | credits | Personal plan: $150 one-time free credit for document/image/audio/video processing | no |  | verified |
| `volcengine-ark` | [ByteDance Volcano Engine Ark (火山方舟, Doubao)](https://www.volcengine.com/docs/82379/1399514) | credits | New users: free online-inference quota per model (doc example: 500K tokens per model), shared across sub-accounts; 'Safe experience mode' (安心体验模式) stops calls… | no |  | likely |
| `voyage` | [Voyage AI (MongoDB)](https://docs.voyageai.com/docs/pricing) | credits | First 200M tokens free per account for voyage-4-large, voyage-4, voyage-4-lite, voyage-context-4, voyage-code-4; 50M free tokens for voyage-finance-2 and voyag… | no |  | verified |

## VPS and virtual machines (39)

| ID | Provider | Offer | Free tier / price | Card | CLI | Confidence |
|---|---|---|---|---|---|---|
| `euserv` | [EUserv VS2-free](https://www.euserv.com/en/virtual-private-server/root-vserver/v2/vs2-free.php) | always-free | VS2-free Linux container: 1 core @ 1 GHz, 1 GB RAM, 10 GB HDD, 1 TB/month traffic (then 1 Mbit/s); IPv6-only: 1x /128 IPv6 free, no IPv4 included | no |  | likely |
| `gcp` | [Google Cloud Free Tier](https://cloud.google.com/free/docs/free-cloud-features) | always-free | 1 non-preemptible e2-micro VM/month in us-west1, us-central1 or us-east1 (limit is by hours, combined across those regions); 30 GB-months standard persistent d… | yes | `gcloud` | verified |
| `oracle` | [Oracle Cloud Infrastructure (OCI) Free Tier](https://www.oracle.com/cloud/free/) | always-free | Ampere A1 (Arm) VM.Standard.A1.Flex: 1,500 OCPU-hours + 9,000 GB-hours/month = 2 OCPU / 12 GB RAM total (halved from the old 4 OCPU / 24 GB), split across up t… | yes | `oci` | verified |
| `oracle-compute` | [Oracle Compute](https://docs.oracle.com/en-us/iaas/Content/FreeTier/freetier_topic-Always_Free_Resources.htm) | always-free | A1 pool of 1,500 OCPU-hours and 9,000 GB-hours/month, plus two eligible AMD micro instances | yes | `oci` | verified |
| `evolution-host` | [Evolution Host free VPS program](https://evolution-host.com/) | application | Free VPS sponsorship by application (advertised up to 16 GB RAM / 8 cores), typically in exchange for backlinks/attribution | ? |  | unverified |
| `hack-club-nest` | [Hack Club Nest](https://hackclub.app/) | application | Free LXC container on shared Hetzner AX162-R servers (Helsinki), SSH at hackclub.app, IPv4 and IPv6 networking; Host websites, Discord bots and apps | no |  | verified |
| `alphavps` | [AlphaVPS](https://alphavps.com/cheap-vps) | cheap-paid | KVM VPS from €2.54/mo (Sofia, Bulgaria); storage VPS from €1.67/mo | ? |  | likely |
| `aruba` | [Aruba Cloud VPS](https://www.arubacloud.com/pricing/bare-metale-vps/vps-server-virtuali-privati) | cheap-paid | VPS H.1-1: 1 vCPU/1 GB/20 GB SSD €2.99/mo + VAT | yes |  | likely |
| `aws-lightsail` | [Amazon Lightsail](https://aws.amazon.com/lightsail/pricing/) | cheap-paid | No separate Lightsail free trial confirmed on the current pricing page; new accounts can pay with AWS Free plan credits ($100-200, 6 months) | yes | `aws` | verified |
| `buyvm` | [BuyVM (Frantech)](https://buyvm.net/kvm-dedicated-server-slices/) | cheap-paid | Slice 512: 1 core/512 MB/10 GB SSD, unmetered, 1 IPv4, $24/year; Slice 1024 $3.50/mo | ? |  | verified |
| `conoha` | [ConoHa VPS (GMO)](https://www.conoha.jp/vps/pricing/) | cheap-paid | 512 MB/1 core/30 GB about ¥751/mo cap (¥1.3/h); long-term 'VPS discount ticket' from about ¥296-460/mo | yes |  | likely |
| `contabo` | [Contabo Cloud VPS](https://contabo.com/en/vps/) | cheap-paid | Cloud VPS 4: 4 vCPU/8 GB/100 GB SSD, 200 Mbit/s, unlimited traffic, €4.40/mo excl. VAT for the first 24 months (regular €5.50) | yes | `cntb` | verified |
| `digitalocean` | [DigitalOcean Droplets](https://www.digitalocean.com/pricing/droplets) | cheap-paid | New-user promotional credit (amount and length vary by campaign; commonly $200 for 60 days via referral) | yes | `doctl` | verified |
| `greencloud` | [GreenCloud](https://greencloudvps.com/budget-kvm-vps.php) | cheap-paid | Budget KVM SSDKVM-1: 1 core/1 GB/15 GB SSD/1.5 TB $6/mo (USA/EU/APAC) | ? |  | verified |
| `hetzner` | [Hetzner Cloud](https://www.hetzner.com/cloud/) | cheap-paid | CPX02 1 AMD vCPU/1 GB/20 GB NVMe from €5.49/mo; CX23 2 vCPU/4 GB/40 GB €5.99/mo; CAX11 2 Arm/4 GB/40 GB €6.49/mo (excl. VAT, incl. IPv4) | yes | `hcloud` | verified |
| `hosthatch` | [HostHatch](https://hosthatch.com/) | cheap-paid | NVMe compute from about $4/mo for 2 GB (1 GB plans appear only as promos) | ? |  | unverified |
| `hostinger` | [Hostinger VPS](https://www.hostinger.com/vps-hosting) | cheap-paid | KVM 1: 1 vCPU/4 GB/50 GB NVMe/4 TB, $6.49/mo promo on a 24-month prepay (renews $11.99/mo) | yes |  | verified |
| `ionos` | [IONOS VPS](https://www.ionos.com/servers/vps) | cheap-paid | IONOS Cloud startup program up to $100,000 (application) | yes |  | verified |
| `linode` | [Akamai Cloud (Linode)](https://www.linode.com/pricing/) | cheap-paid | New-customer promotional credit (commonly $100 for 60 days; not confirmed on an official terms page) | yes | `linode-cli` | verified |
| `netcup` | [netcup vServer](https://www.netcup.com/en/server/vps) | cheap-paid | VPS 500 G12.5: 2 vCore/4 GB/64 GB SSD from €8.26/mo excl. VAT (12-month term; 24-month term -26%) | ? |  | verified |
| `ovh` | [OVHcloud VPS](https://www.ovhcloud.com/en/vps/) | cheap-paid | VPS-1 2 vCore/4 GB/40 GB NVMe, unlimited traffic at 500 Mbps, from $4.54/mo (2027 range) | yes | `ovhcloud` | verified |
| `racknerd` | [RackNerd](https://www.racknerd.com/kvm-vps) | cheap-paid | 512 MB/1 vCore/30 GB SSD/500 GB $26.99/year (KVM page); best deals are yearly promos on LowEndBox/LowEndTalk | ? |  | verified |
| `sakura-vps` | [Sakura VPS (さくらのVPS)](https://vps.sakura.ad.jp/specification/) | cheap-paid | 2-week free trial on all plans when paying by credit card | yes |  | verified |
| `scaleway` | [Scaleway (Stardust, DEV1)](https://www.scaleway.com/en/pricing/virtual-instances/) | cheap-paid | Serverless and some products have monthly free allowances (not compute instances) | yes | `scw` | verified |
| `servarica` | [Servarica](https://www.servarica.com/) | cheap-paid | Shared CPU VPS sale plans from $4/mo or $36/yr (Black Friday 2026, recurring); Slim Slice 4 (4 vCPU/4 GB/120 GB NVMe) $7.50/mo regular | ? |  | verified |
| `tencent` | [Tencent Cloud Lighthouse](https://www.tencentcloud.com/pricing/lighthouse) | cheap-paid | Occasional new-user free trials; no permanent free compute found | yes | `tccli` | likely |
| `time4vps` | [Time4VPS](https://www.time4vps.com/linux-vps/) | cheap-paid | Linux 1: 1 core/1 GB/10 GB/1 TB from about €2.99/mo (lower on long prepay; 512 MB plan ~€2.5/mo on 2-year term) | ? |  | likely |
| `upcloud` | [UpCloud](https://upcloud.com/pricing/) | cheap-paid | Free trial for new accounts (length varies by promotion: docs mention 3-7 days, campaigns up to 30 days/€500), limited server types, 100 Mbit/s network; resour… | yes | `upctl` | likely |
| `vultr` | [Vultr](https://www.vultr.com/pricing/) | cheap-paid | Free Tier plan vc2-1c-0.5gb-free (1 vCPU, 512 MB, 10 GB SSD, IPv4) still listed at $0 in the public plans API for Seattle, Frankfurt, Miami; access requires ap… | yes | `vultr-cli` | verified |
| `webdock` | [Webdock](https://webdock.io/en/pricing) | cheap-paid | VPS Essential: 1 vCPU (Xeon Gold)/2 GB/15 GB NVMe/1 TB, €2.15/mo billed yearly (€25.80/yr) | yes | `webdock` | verified |
| `exoscale` | [Exoscale](https://www.exoscale.com/pricing/) | pay-as-you-go | 1 TiB/month outbound traffic per instance included (1.42 GiB/h) | yes | `exo` | likely |
| `alibaba` | [Alibaba Cloud (ECS trial, Simple Application Server)](https://www.alibabacloud.com/en/product/swas/pricing) | credits | ECS free trial: USD 90 credits valid 3 months (individuals and enterprises; multi-spec, multi-instance); Some 'Always Free' items (e.g. Data Security Center, E… | yes | `aliyun` | verified |
| `aws` | [Amazon Web Services (Free plan)](https://aws.amazon.com/free/) | credits | Accounts created on/after 2025-07-15: US$100 credit at signup + up to US$100 more for completing activities, usable for 6 months on the Free plan (account clos… | yes | `aws` | verified |
| `azure` | [Microsoft Azure Free Account](https://azure.microsoft.com/en-us/pricing/free-services) | credits | US$200 credit for the first 30 days; 12 months (new customers): 750 hours/month each of B1s, B2pts v2 (Arm) and B2ats v2 (AMD) burstable Linux/Windows VMs | yes | `az` | verified |
| `huawei` | [Huawei Cloud Flexus](https://www.huaweicloud.com/intl/en-us/product/flexus/pricing.html) | credits | New users: Flexus L instance trial 2 vCPU/4 GiB/80 GiB for 1 month (once per product), in Hong Kong, Bangkok, Singapore, Johannesburg, Santiago, Mexico City, S… | yes |  | unverified |
| `ibm` | [IBM Cloud](https://www.ibm.com/cloud/free) | credits | USD 200 credit for 30 days for new accounts; 40+ Lite (always-free) plans, one instance each; Lite apps sleep after 10 days idle and are deleted after 30 days… | yes | `ibmcloud` | verified |
| `kamatera` | [Kamatera](https://www.kamatera.com/pricing/) | credits | 30-day free trial: 1 cloud server, any configuration worth up to $100, 1 TB traffic | yes |  | verified |
| `yandex` | [Yandex Cloud](https://yandex.cloud/en/prices) | credits | Starting grant for new customers valid 60 days (at least 4,000 RUB for individuals, 10,000 RUB for legal entities in Russia; amount varies by country); Some se… | yes | `yc` | likely |
| `railway-vm-preview` | [Railway VM preview](https://docs.railway.com/pricing/free-plan) | ephemeral | 2 vCPU, 2 GB RAM, 60 build minutes and 24 hours to claim | no |  | verified |

## App hosting, serverless and containers (79)

| ID | Provider | Offer | Free tier / price | Card | CLI | Confidence |
|---|---|---|---|---|---|---|
| `aeonfree` | [AeonFree](https://aeonfree.com/) | always-free | 5 GB disk, unlimited bandwidth; PHP 8.2, MySQL 8.0, 400 databases, 1 FTP account | no |  | verified |
| `alwaysdata` | [alwaysdata](https://www.alwaysdata.com/en/pricing/) | always-free | Free plan for life: 1 GB SSD, 256 MB RAM, 1/4 CPU; SSH access, databases, email, alwaysdata.net subdomain or own domain | no |  | verified |
| `applybuild` | [Apply.Build](https://www.apply.build/pricing) | always-free | Free tier: 0.5 vCPU, 512 MiB memory, 5 GB storage, shared across apps and databases; No usage billing; free tier stays active alongside or after paid packages | no |  | verified |
| `awardspace` | [AwardSpace](https://www.awardspace.com/free-hosting/) | always-free | 1 domain + 3 subdomains; 5 GB monthly traffic | no |  | likely |
| `aws-lambda` | [AWS Lambda](https://aws.amazon.com/lambda/pricing/) | always-free | 1M requests and 400,000 GB-seconds per month (Always Free, all accounts) | yes | `aws` | verified |
| `azure-app-service` | [Azure App Service (F1 Free plan)](https://azure.microsoft.com/en-us/pricing/details/app-service/linux/) | always-free | F1 plan: shared compute, 60 CPU-minutes/day, 1 GB RAM, 1 GB storage | yes | `az` | verified |
| `byethost` | [ByetHost](https://byet.host/free-hosting) | always-free | 5 GB NVMe disk, unlimited bandwidth; PHP 8.3, unlimited MySQL 8 / MariaDB 11.4 | no |  | verified |
| `cloudflare` | [Cloudflare (Workers, Pages, D1, R2)](https://developers.cloudflare.com/workers/platform/pricing/) | always-free | Workers Free: 100,000 requests/day, 10 ms CPU per request, 128 MB memory, 50 subrequests/request, 100 Workers per account; Static asset requests (Workers stati… | no | `wrangler` | verified |
| `codeberg-pages` | [Codeberg Pages](https://codeberg.page/) | always-free | Static sites at USERNAME.codeberg.page or a custom domain (TXT + CNAME/ALIAS); Deploy via git-pages webhook on a public 'pages' branch or Forgejo Actions | no |  | verified |
| `deplexo` | [Deplexo](https://deplexo.com/plans) | always-free | Free: 1 app, 0.25 CPU, 128 MB RAM, 250 MB disk, 1 GB build cache; 100 GB/month transfer, 10 Mbit/s per app | no |  | verified |
| `edgeone-pages` | [Tencent EdgeOne Pages (Makers)](https://pages.edgeone.ai/pricing) | always-free | Unlimited acceleration requests and bandwidth (no SLA); Edge Functions: 3M invocations and 3M ms CPU/month | ? | `edgeone` | verified |
| `freehosting-com` | [FreeHosting.com](https://www.freehosting.com/free-hosting.html) | always-free | 1 website on your own domain; 10 GB storage, unmetered bandwidth (fair use) | no |  | verified |
| `gcp-app-engine` | [Google App Engine (standard)](https://cloud.google.com/appengine/pricing) | always-free | 28 F1 instance-hours per day; 9 B1 instance-hours per day | yes | `gcloud` | verified |
| `gigalixir` | [Gigalixir](https://www.gigalixir.com/pricing) | always-free | Free tier: 1 app replica with 0.5 GB memory; Free-tier PostgreSQL limited to 10k rows | ? |  | likely |
| `github-pages` | [GitHub Pages](https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits) | always-free | Public repos on GitHub Free (private repos need Pro/Team); Published site max 1 GB; source repo recommended max 1 GB | no | `gh` | verified |
| `gitlab-pages` | [GitLab Pages](https://about.gitlab.com/pricing/) | always-free | Pages on GitLab.com Free tier, built by GitLab CI; Max site size 1 GB (artifact limit) on GitLab.com | ? | `glab` | likely |
| `infinityfree` | [InfinityFree](https://www.infinityfree.com/) | always-free | 5 GB disk, unlimited bandwidth; PHP 8.4, MySQL 8.0 / MariaDB 11.4, up to 400 databases | no |  | verified |
| `koyeb` | [Koyeb](https://www.koyeb.com/pricing) | always-free | 1 free web service per organization: 512 MB RAM, 0.1 vCPU, 2 GB SSD (Frankfurt or Washington, D.C.); 1 free Postgres database: 5 hours of active time/month, 1… | yes | `koyeb` | verified |
| `neocities` | [Neocities](https://neocities.org/supporter) | always-free | 1 GB storage; 200 GB bandwidth/month | no | `neocities` | verified |
| `oracle-functions` | [Oracle Cloud Functions](https://www.oracle.com/cloud/price-list/) | always-free | 2M invocations per month; 400,000 GB-seconds per month | yes | `oci` | verified |
| `pythonanywhere` | [PythonAnywhere (Beginner)](https://www.pythonanywhere.com/pricing/) | always-free | 1 web app at username.pythonanywhere.com with 1 web worker; 2 consoles, 100 CPU-seconds/day for consoles and tasks | no |  | verified |
| `serv00` | [Serv00](https://www.serv00.com/) | always-free | 3 GB NVMe SSD, unlimited transfer; Up to 100 websites and 16 databases | no |  | verified |
| `sevalla` | [Sevalla (incl. former Kinsta static hosting)](https://sevalla.com/pricing/) | always-free | Static sites free: up to 100 sites; 600 build minutes/month, 100 GB bandwidth/month per account | yes |  | verified |
| `statichost-eu` | [statichost.eu](https://www.statichost.eu/pricing/) | always-free | Hobby: 1 site; 10 GB bandwidth/month | no |  | verified |
| `streamlit` | [Streamlit Community Cloud](https://docs.streamlit.io/deploy/streamlit-community-cloud/manage-your-app) | always-free | Free hosting of Streamlit apps from GitHub repos (*.streamlit.app); Per app: up to about 2 CPU cores, 2.7 GB RAM, 50 GB storage (limits as of Feb 2024) | no |  | verified |
| `streamlit-community-cloud` | [Streamlit Community Cloud](https://streamlit.io/cloud) | always-free | Free hosting of Streamlit apps from GitHub; Per-app limits ~0.078-2 CPU cores, 690 MB-2.7 GB RAM, up to 50 GB storage | no |  | verified |
| `surge` | [Surge](https://surge.sh/pricing) | always-free | Unlimited projects and custom domains with auto TLS; No bandwidth metering or overage charges | no | `surge` | verified |
| `wasmer-edge` | [Wasmer Edge](https://wasmer.io/pricing) | always-free | Hobby: up to 100 apps, 500 deployments/month; 1M requests, 150 GB bandwidth, 6 active CPU hours, 400 GB-hours memory per month | no | `wasmer` | verified |
| `apify` | [Apify](https://apify.com/pricing) | monthly-free | $5 per billing month for running your own Actors or using Apify Store tools; Web extraction, scheduled tasks and datasets share this allowance | no | `apify` | verified |
| `azure-container-apps` | [Azure Container Apps](https://azure.microsoft.com/en-us/pricing/details/container-apps/) | monthly-free | Consumption plan: 180,000 vCPU-seconds, 360,000 GiB-seconds and 2M requests per subscription per month | yes | `az` | verified |
| `azure-functions` | [Azure Functions](https://azure.microsoft.com/en-us/pricing/details/functions/) | monthly-free | Consumption plan: 1M executions and 400,000 GB-s per subscription per month; Flex Consumption: 250,000 executions and 100,000 GB-s per subscription per month (… | yes | `az` | verified |
| `cloudflare-browser-run` | [Cloudflare Browser Run](https://developers.cloudflare.com/browser-run/pricing/) | monthly-free | 10 browser minutes/day on Workers Free | no | `wrangler` | verified |
| `cloudflare-hyperdrive` | [Cloudflare Hyperdrive](https://developers.cloudflare.com/hyperdrive/platform/pricing/) | monthly-free | 100,000 queries/day on Workers Free | no | `wrangler` | verified |
| `deno` | [Deno Deploy](https://deno.com/deploy/pricing) | monthly-free | Free: 1M requests/month, 20 GiB egress, 10 active CPU-hours, 150 GiB-hours memory; 10 apps, 5 custom domains, 10 GiB revision storage | no |  | verified |
| `fastly` | [Fastly Compute](https://www.fastly.com/pricing) | monthly-free | 10M Compute requests/month; 100M Compute vCPU-ms/month | ? | `fastly` | likely |
| `fly` | [Fly.io](https://fly.io/docs/about/pricing/) | monthly-free | Free plan (personal org): $5 of usage every month once a card is added; $1 one-time credit (7 days) without a card; Limits: up to 3 Machines, volumes up to 5 G… | yes | `flyctl` | verified |
| `gcp-cloud-run` | [Google Cloud Run (incl. Cloud Run functions)](https://cloud.google.com/run/pricing) | monthly-free | Request-based services: 2M requests, 180,000 vCPU-seconds, 360,000 GiB-seconds per month; Instance-based services and jobs: 240,000 vCPU-seconds, 450,000 GiB-s… | yes | `gcloud` | verified |
| `huawei-functiongraph` | [Huawei Cloud FunctionGraph](https://support.huaweicloud.com/intl/en-us/price-functiongraph/functiongraph_00_0012.html) | monthly-free | 1M requests per month; 400,000 GB-seconds execution per month (shared with IAM users) | ? |  | verified |
| `ibm-code-engine` | [IBM Cloud Code Engine](https://www.ibm.com/products/code-engine/pricing) | monthly-free | 100,000 vCPU-seconds per month; 200,000 GB-seconds per month | yes | `ibmcloud` | likely |
| `leapcell` | [Leapcell](https://leapcell.io/pricing) | monthly-free | Hobby: 20 projects, up to 3 vCPU / 4 GB RAM per project; 100,000 serverless invocations and 3 GB-hours per month | ? |  | verified |
| `netlify` | [Netlify](https://www.netlify.com/pricing/) | monthly-free | Free plan: 300 credits/month with a hard limit (never billed); Credit costs: production deploy 15, web bandwidth 20/GB, compute 10/GB-hour, web requests 2/10k… | no | `netlify` | verified |
| `railway` | [Railway](https://railway.com/pricing) | monthly-free | Free plan: $1 of usage credit every month; 1 project, 3 services per project, up to 1 vCPU / 0.5 GB RAM per service | no | `railway` | verified |
| `render` | [Render](https://render.com/pricing) | monthly-free | 750 free instance hours/month per workspace for free web services (512 MB RAM, <1 CPU); Static sites free | no | `render` | verified |
| `scaleway-serverless` | [Scaleway Serverless (Containers, Functions, Jobs)](https://www.scaleway.com/en/pricing/serverless/) | monthly-free | Serverless Containers and Jobs: 400,000 GB-s memory and 200,000 vCPU-s per account per month | ? | `scw` | likely |
| `vercel` | [Vercel](https://vercel.com/docs/plans/hobby) | monthly-free | Hobby: 1M function invocations, 4 active CPU-hours, 360 GB-hours provisioned memory per month; 100 GB Fast Data Transfer, 10 GB Fast Origin Transfer, 1M CDN re… | no | `vercel` | verified |
| `yandex-cloud-serverless` | [Yandex Cloud Functions and Serverless Containers](https://yandex.cloud/en/docs/functions/pricing) | monthly-free | Functions: 1M invocations and 10 GB-hours execution per month; Serverless Containers: 1M invocations, 10 GB-hours RAM and 5 vCPU-hours per month | ? | `yc` | verified |
| `aws-amplify` | [AWS Amplify Hosting](https://aws.amazon.com/amplify/pricing/) | free-plan | Basic plan $0: up to 25 apps (2 environments each) and 2 backends; 5 vCPU-hours compute and 400 GB-hours memory for hosting | yes | `aws` | verified |
| `azure-static-web-apps` | [Azure Static Web Apps](https://azure.microsoft.com/en-us/pricing/details/app-service/static/) | free-plan | Free plan: 100 GB bandwidth per subscription; 2 custom domains per app, free SSL | yes | `az` | verified |
| `choreo` | [WSO2 Choreo](https://wso2.com/choreo/pricing/) | free-plan | Developer plan: up to 5 components free (plus resource usage), per Choreo pricing listing | ? |  | unverified |
| `digitalocean-app-platform` | [DigitalOcean App Platform](https://www.digitalocean.com/pricing/app-platform) | free-plan | 3 static-site apps free; 1 GiB data transfer per static app | yes | `doctl` | verified |
| `encore` | [Encore Cloud](https://encore.dev/pricing) | free-plan | Starter (free): 2 free dev environments on Encore Cloud (fair use); 1M tracing events/month, 7-day retention | no |  | verified |
| `fermyon-cloud` | [Fermyon Cloud (Akamai)](https://www.fermyon.com/pricing) | free-plan | Starter $0: up to 5 apps, 100,000 requests/month; 5 GB egress, 1 GB key-value storage, 1 GB SQLite storage, 1 region | ? | `spin` | likely |
| `northflank` | [Northflank](https://northflank.com/pricing) | free-plan | Sandbox plan: 2 services, 2 jobs and 1 database; Up to $20/month of resources on Northflank Cloud | yes | `northflank` | verified |
| `pantheon` | [Pantheon (sandbox)](https://pantheon.io/plans/pricing) | free-plan | Workspace with two free sandbox sites (WordPress, Drupal, Next.js); Git-based CI/CD, Terminus CLI, basic chat support | ? |  | likely |
| `posit-connect-cloud` | [Posit Connect Cloud](https://connect.posit.cloud/plans) | free-plan | Free: up to 5 applications, unlimited documents; 4 GB RAM, 1 CPU per app; 20 monthly usage credits | no |  | likely |
| `qoddi` | [Qoddi](https://qoddi.com/pricing/) | free-plan | First 3 static sites free: Git deploys, unlimited bandwidth | yes |  | verified |
| `supabase-edge-functions` | [Supabase Edge Functions](https://supabase.com/pricing) | free-plan | 500,000 Edge Function invocations/month on the Free plan; Shared with Free project: 500 MB database, 1 GB file storage, 5 GB egress + 5 GB cached egress | no | `supabase` | verified |
| `tiiny-host` | [Tiiny Host](https://tiiny.host/pricing) | free-plan | 1 live project; 3 MB upload per project (0.5 MB PDFs), 3 uploads/day | no |  | verified |
| `zeabur` | [Zeabur](https://zeabur.com/pricing) | free-plan | Free plan: manage 1 server you own (bring your own server) from the Zeabur dashboard; Shared 2C4G CI build machine, 48 h log retention | ? |  | likely |
| `coolify-cloud` | [Coolify Cloud](https://coolify.io/pricing/) | cheap-paid | Self-hosted Coolify is free and open source with all features | yes |  | verified |
| `dokploy` | [Dokploy Cloud](https://dokploy.com/pricing) | cheap-paid | Self-hosted Dokploy is free | yes |  | verified |
| `heroku` | [Heroku](https://www.heroku.com/pricing) | cheap-paid | Eco dynos $5/month for a shared pool of 1,000 dyno hours | yes | `heroku` | verified |
| `sliplane` | [Sliplane](https://sliplane.io/pricing) | cheap-paid | Starter server EUR 9/month (1 vCPU, 1 GB RAM, 20 GB), unlimited containers per server | yes |  | likely |
| `akamai-edgeworkers` | [Akamai EdgeWorkers](https://techdocs.akamai.com/edgeworkers/docs/edgeworkers-free-trial) | credits | 30-day free trial of an EdgeWorkers tier after an approved Akamai (ION) trial account | ? |  | verified |
| `alibaba-function-compute` | [Alibaba Cloud Function Compute](https://www.alibabacloud.com/help/en/functioncompute/fc-3-0/product-overview/billing-overview-of-fc) | credits | New-user trial: 150,000 CU per calendar month for 3 months | ? | `aliyun` | verified |
| `civo` | [Civo](https://www.civo.com/pricing) | credits | $250 signup credit; Kubernetes control plane free; pay only for nodes | ? | `civo` | verified |
| `clever-cloud` | [Clever Cloud](https://www.clever.cloud/pricing/) | credits | Free credits on sign-up, no payment card required (commonly EUR 20) | no |  | likely |
| `scalingo` | [Scalingo](https://scalingo.com/pricing) | credits | 30-day free trial: up to 5 containers (S or M) plus one smallest-plan PostgreSQL, MySQL and Redis instance | yes | `scalingo` | likely |
| `sealos` | [Sealos Cloud](https://sealos.io/pricing) | credits | 7-day trial with 4 vCPU / 4 GB RAM, no credit card (per Sealos comparison pages) | no |  | unverified |
| `tencent-scf` | [Tencent Cloud Serverless Cloud Function (SCF)](https://www.tencentcloud.com/document/product/583/12284) | credits | First 3 months after activation: monthly free tier (resets monthly, does not roll over) | ? | `tccli` | verified |
| `upsun` | [Upsun (formerly Platform.sh)](https://upsun.com/pricing/) | credits | 15-day free trial, no credit card; Ongoing monthly credit covering 1 project fee + 1 user license (~$19/month) after the trial | no | `upsun` | verified |
| `akamai-lke` | [Akamai Cloud (Linode) Kubernetes Engine](https://www.linode.com/pricing/) | component | LKE (non-Enterprise) control plane at no additional cost | ? | `linode-cli` | verified |
| `azure-aks` | [Azure Kubernetes Service (Free tier)](https://azure.microsoft.com/en-us/pricing/details/kubernetes-service/) | component | Free tier control plane: no management fee, no SLA | yes | `az` | verified |
| `digitalocean-kubernetes` | [DigitalOcean Kubernetes (DOKS)](https://www.digitalocean.com/pricing/kubernetes) | component | Control plane free; Container Registry free up to 500 MiB | yes | `doctl` | verified |
| `exoscale-sks` | [Exoscale SKS (Starter)](https://www.exoscale.com/pricing/) | component | SKS Starter cluster control plane free (no SLA) | ? |  | verified |
| `gcp-gke` | [Google Kubernetes Engine](https://cloud.google.com/kubernetes-engine/pricing) | component | $74.40/month credit per billing account = one zonal Standard or Autopilot cluster's management fee | yes | `gcloud` | verified |
| `oracle-oke` | [Oracle Kubernetes Engine (OKE)](https://www.oracle.com/cloud/price-list/) | component | Basic cluster control plane: free; Always Free Ampere A1: 1,500 OCPU-hours and 9,000 GB-hours/month (2 OCPU, 12 GB) shared across eligible deployments | yes | `oci` | verified |
| `ovh-managed-kubernetes` | [OVHcloud Managed Kubernetes (Free plan)](https://www.ovhcloud.com/en/public-cloud/kubernetes/) | component | Free plan: managed control plane at no cost, 99.5% SLO, etcd up to 400 MB, up to 100 nodes; US$200 Public Cloud trial credit for first project | ? |  | verified |
| `vultr-kubernetes` | [Vultr Kubernetes Engine (VKE)](https://www.vultr.com/kubernetes/) | component | Managed control plane at no additional cost | ? |  | likely |

## Code sandboxes and remote browsers (5)

| ID | Provider | Offer | Free tier / price | Card | CLI | Confidence |
|---|---|---|---|---|---|---|
| `browserless` | [Browserless](https://www.browserless.io/pricing) | monthly-free | 1,000 units/month for headless browser automation; 2 concurrent browsers and a 2-minute session limit | no |  | verified |
| `freestyle` | [Freestyle VMs](https://www.freestyle.sh/pricing) | monthly-free | 200 vCPU-hours, 400 GiB-hours of memory, 60,000 GiB-hours of storage and 50 GB transfer per month; Up to 10 concurrent VMs, 10 saved VMs and 10 snapshots | ? | `freestyle` | verified |
| `vercel-sandbox` | [Vercel Sandbox](https://vercel.com/docs/sandbox/pricing) | monthly-free | Hobby includes 5 active CPU-hours, 420 GB-hours memory, 5,000 sandbox creations and 20 GB data transfer per month; 10 concurrent sandboxes, 45 minutes per sess… | ? | `vercel` | verified |
| `browserbase` | [Browserbase](https://www.browserbase.com/pricing) | free-plan | Free plan includes 1 browser hour, 3 concurrent browsers and 15 minutes per session; 3 agent runs, 1,000 Search calls and 1,000 Fetch calls | ? | `browse` | verified |
| `tensorlake` | [Tensorlake](https://www.tensorlake.ai/pricing) | free-plan | One code sandbox at a time with unmetered sessions up to 2 hours each; 1 vCPU, 1 GB RAM and 10 GB disk | no | `tl` | verified |

## Databases (83)

| ID | Provider | Offer | Free tier / price | Card | CLI | Confidence |
|---|---|---|---|---|---|---|
| `aiven` | [Aiven](https://aiven.io/free-tier) | always-free | PostgreSQL: 1 CPU, 1 GB RAM, 1 GB storage (1 service); Valkey: 1 GB RAM | no | `avn` | verified |
| `algolia` | [Algolia](https://www.algolia.com/pricing/) | always-free | 10K search requests/month; 50K records | no | `algolia` | verified |
| `appwrite` | [Appwrite Cloud](https://appwrite.io/pricing) | always-free | 2 projects (shared resources), unlimited Sites; Per project: 1 database, 1 bucket, 2 functions | no | `appwrite` | verified |
| `aws-aurora-dsql` | [Amazon Aurora DSQL](https://aws.amazon.com/rds/aurora/dsql/pricing/) | always-free | 100,000 DPUs/month; 1 GB storage/month | yes | `aws` | verified |
| `aws-dynamodb` | [Amazon DynamoDB](https://aws.amazon.com/dynamodb/pricing/) | always-free | 25 GB storage; 25 WCU + 25 RCU provisioned (about 200M requests/month) | yes | `aws` | verified |
| `azure-cosmos-db` | [Azure Cosmos DB (free tier)](https://learn.microsoft.com/en-us/azure/cosmos-db/free-tier) | always-free | First 1000 RU/s and 25 GB storage free for the account lifetime; 1 free-tier account per Azure subscription (opt in at creation) | yes | `az` | verified |
| `back4app` | [Back4App (Parse backend)](https://www.back4app.com/pricing/backend-as-a-service) | always-free | Backend (Parse): 1 app, 25K requests/month, 250 MB database, 1 GB file storage, 1 GB transfer; Containers: 1 free container (0.25 shared CPU, 256 MB RAM), 100… | no |  | verified |
| `bigquery-sandbox` | [Google BigQuery sandbox](https://cloud.google.com/bigquery/docs/sandbox) | always-free | 10 GiB storage (lifetime limit, not refunded on delete); 1 TiB queries/month | no | `bq` | verified |
| `cloudflare-d1` | [Cloudflare D1](https://developers.cloudflare.com/d1/platform/pricing/) | always-free | 10 databases, 500 MB max per database, 5 GB total; 5M rows read/day | no | `wrangler` | verified |
| `cloudflare-durable-objects` | [Cloudflare Durable Objects (SQLite storage)](https://developers.cloudflare.com/durable-objects/platform/pricing/) | always-free | 100,000 requests/day; 13,000 GB-s duration/day | no |  | verified |
| `cloudflare-kv` | [Cloudflare Workers KV](https://developers.cloudflare.com/kv/platform/pricing/) | always-free | 100,000 key reads/day; 1,000 writes, deletes and lists/day each | no | `wrangler` | verified |
| `cloudflare-web-analytics` | [Cloudflare Web Analytics](https://www.cloudflare.com/web-analytics/) | always-free | Free, privacy-focused website analytics via a JS beacon or for proxied sites | no |  | likely |
| `convex` | [Convex](https://www.convex.dev/pricing) | always-free | 0.5 GB database storage, 1 GB database I/O/month; 1M function calls/month | no | `convex` | verified |
| `couchbase-capella` | [Couchbase Capella](https://www.couchbase.com/pricing/) | always-free | 1 free-tier operational cluster per organization (1 node, ~8 GB); SQL++, key-value, vector/full-text/geo search | no |  | verified |
| `cratedb-cloud` | [CrateDB Cloud](https://cratedb.com/pricing) | always-free | Free plan: 2 vCPUs, 2 GB RAM, 8 GB storage; Single node, shared environment | no |  | verified |
| `deno-kv` | [Deno KV (Deno Deploy)](https://deno.com/deploy/pricing) | always-free | 1 GiB KV storage; 1M read units/month (4 KiB) | no |  | verified |
| `filess` | [Filess.io](https://filess.io/) | always-free | Hobby plan: 2 databases; 10 MB storage per database | no |  | likely |
| `firebase` | [Firebase (Firestore, Realtime Database, Auth)](https://firebase.google.com/pricing) | always-free | Firestore: 1 GiB stored, 50K reads/day, 20K writes/day, 20K deletes/day, 10 GiB egress/month; Realtime Database: 1 GB stored, 10 GB/month downloaded, 100 simul… | no | `firebase` | verified |
| `goatcounter` | [GoatCounter](https://www.goatcounter.com/) | always-free | Free hosted analytics for reasonable public use (personal sites, small-to-medium businesses) | no |  | verified |
| `google-analytics` | [Google Analytics 4](https://marketingplatform.google.com/about/analytics/) | always-free | Standard GA4 property at no cost | no |  | likely |
| `influxdb-cloud` | [InfluxDB Cloud (TSM) Free Plan](https://docs.influxdata.com/influxdb/cloud/account-management/pricing-plans/) | always-free | Writes: 5 MB per 5 minutes; Reads: 300 MB per 5 minutes | no | `influx` | likely |
| `koyeb-postgres` | [Koyeb Serverless Postgres](https://www.koyeb.com/pricing) | always-free | 1 free Postgres instance: 0.25 vCPU, 1 GB RAM, 1 GB storage; 5 hours of active compute per month | ? |  | likely |
| `mongodb` | [MongoDB Atlas](https://www.mongodb.com/pricing) | always-free | 1 free M0 cluster per project: 512 MB storage, shared RAM and vCPU; Up to 500 connections | no | `atlas` | verified |
| `motherduck` | [MotherDuck (cloud DuckDB)](https://motherduck.com/product/pricing/) | always-free | Lite plan: 10 GB storage; 10 hours Pulse compute/month | no |  | verified |
| `neo4j-aura` | [Neo4j AuraDB](https://neo4j.com/pricing/) | always-free | 1 AuraDB Free instance per account; 200,000 nodes, 400,000 relationships | no | `aura-cli` | verified |
| `neon` | [Neon (Lakebase Postgres)](https://neon.com/pricing) | always-free | 100 projects; 100 CU-hours/month per project (up to 2 CU / 8 GB RAM) | no | `neon` | verified |
| `nhost` | [Nhost](https://nhost.io/pricing) | always-free | 1 project; 1 GB Postgres database | no |  | verified |
| `nile` | [Nile (multi-tenant Postgres)](https://www.thenile.dev/pricing) | always-free | Unlimited databases and tenant DBs; 50M query tokens/month | no |  | verified |
| `oracle-always-free-db` | [Oracle Cloud Always Free databases](https://www.oracle.com/cloud/free/) | always-free | 2 Autonomous AI Databases: 1 OCPU, 20 GB each, 20 sessions (ATP, JSON, APEX or Lakehouse); MySQL HeatWave: 1 standalone DB system, 50 GB storage + 50 GB backup | yes |  | verified |
| `pinecone` | [Pinecone](https://www.pinecone.io/pricing/) | always-free | Starter: up to 2 GB storage; 2M write units and 1M read units/month | no | `pc` | verified |
| `prisma-postgres` | [Prisma Postgres](https://www.prisma.io/pricing) | always-free | 50 databases; 2 GB storage | no |  | verified |
| `qdrant` | [Qdrant Cloud](https://qdrant.tech/pricing/) | always-free | 1 free single-node cluster: 0.5 vCPU, 1 GB RAM, 4 GB disk (~1M 768-dim vectors); Free cloud inference with selected embedding models | no |  | verified |
| `redis-cloud` | [Redis Cloud](https://redis.io/pricing/) | always-free | 1 database, 30 MB; Shared deployment on AWS, GCP or Azure | no |  | verified |
| `singlestore` | [SingleStore Helios](https://www.singlestore.com/pricing/) | always-free | 1 free Shared cluster for evaluation and development; All SQL features, monitoring, self-support | no |  | likely |
| `supabase` | [Supabase](https://supabase.com/pricing) | always-free | 2 active projects; 500 MB database per project, shared CPU / 500 MB RAM | no | `supabase` | verified |
| `surrealdb-cloud` | [SurrealDB Cloud (Earth serverless)](https://surrealdb.com/pricing) | always-free | 3M requests/month; 10 GB storage | no |  | verified |
| `tinybird` | [Tinybird](https://www.tinybird.co/pricing) | always-free | Shared 0.25 vCPU; 1,000 API requests/day | no |  | verified |
| `turso` | [Turso (libSQL / SQLite)](https://turso.tech/pricing) | always-free | 100 databases; 5 GB storage | no | `turso` | verified |
| `umami-cloud` | [Umami Cloud](https://umami.is/pricing) | always-free | Hobby: up to 100K events/month; 1 website, 6-month data retention | no |  | verified |
| `upstash` | [Upstash (Redis, Vector, QStash)](https://upstash.com/pricing/redis) | always-free | Redis: 1 database, 250 MB data, 500K commands/month, 10 GB bandwidth; Vector: 1 index, 10K queries+updates/day, up to 200M vectors x dimensions, 1 GB metadata | no | `upstash` | verified |
| `weaviate-cloud` | [Weaviate Cloud](https://weaviate.io/pricing) | always-free | 1 cluster per user; 100,000 objects, 1 GB memory, 10 GB disk | no |  | verified |
| `xano` | [Xano](https://www.xano.com/pricing/) | always-free | Postgres database up to 100K records; Unlimited REST APIs, rate limited to 10 requests per 20 seconds | no |  | verified |
| `zilliz-cloud` | [Zilliz Cloud (managed Milvus)](https://zilliz.com/pricing) | always-free | 5 GB storage; 2.5M vCUs/month | no |  | verified |
| `astra-db` | [DataStax Astra DB (IBM)](https://docs.datastax.com/en/astra-db-serverless/administration/subscription-plans.html) | monthly-free | Free plan: fixed monthly credits (historically $25/month), reset monthly; Up to 5 Astra DB Serverless databases | no |  | likely |
| `azure-sql-free` | [Azure SQL Database free offer](https://learn.microsoft.com/en-us/azure/azure-sql/database/free-offer) | monthly-free | Up to 10 General Purpose serverless databases per subscription; Per database each month: 100,000 vCore-seconds, 32 GB data, 32 GB backup storage | yes | `az` | verified |
| `cloudflare-vectorize` | [Cloudflare Vectorize](https://developers.cloudflare.com/vectorize/platform/pricing/) | monthly-free | 5M stored dimensions and 30M queried dimensions/month | no | `wrangler` | verified |
| `firecrawl` | [Firecrawl](https://www.firecrawl.dev/pricing) | monthly-free | 1,000 credits/month shared across web search, scraping and page extraction; Optional OAuth MCP connection for Claude Code and Codex | no | `firecrawl` | verified |
| `posthog` | [PostHog](https://posthog.com/pricing) | monthly-free | 1M product-analytics events/month; 5K session recordings, 1M feature-flag requests | no |  | verified |
| `railway-db` | [Railway databases](https://railway.com/pricing) | monthly-free | Trial: $5 credit for the first 30 days; Free plan: $1/month usage credit, up to 1 vCPU / 0.5 GB RAM per service, 0.5 GB volume | no |  | likely |
| `spacetimedb` | [SpacetimeDB Maincloud](https://spacetimedb.com/pricing) | monthly-free | 2,500 TeV credits per month | ? | `spacetime` | verified |
| `tavily` | [Tavily](https://www.tavily.com/pricing) | monthly-free | 1,000 API credits/month for web search, extraction and research; Optional OAuth MCP connection for Claude Code and Codex | no | `tvly` | verified |
| `tidb-cloud` | [TiDB Cloud Starter](https://www.pingcap.com/pricing/) | monthly-free | Per organization, across up to 5 instances: 25 GiB row storage; 25 GiB columnar storage | no | `ticloud` | verified |
| `bunny-database` | [Bunny Database](https://bunny.net/database/) | free-plan | Free while in public preview; 14-day free trial of bunny.net account, no card | no |  | likely |
| `clever-cloud-db` | [Clever Cloud databases (DEV plans)](https://www.clever.cloud/pricing/) | free-plan | Free DEV plan for PostgreSQL (shared, for testing only); Free sign-up credits with no card | no |  | likely |
| `falkordb-cloud` | [FalkorDB Cloud](https://www.falkordb.com/plans/) | free-plan | Fully managed graph DB, free to start (free tier listed on plans page) | ? |  | unverified |
| `firebase-firestore` | [Cloud Firestore](https://docs.cloud.google.com/free/docs/free-cloud-features) | free-plan | 1 GiB per project, 50k reads and 20k writes and deletes each per day | no | `firebase` | verified |
| `freedb` | [FreeDB](https://freedb.tech/) | free-plan | Up to 2 MySQL 8 databases (or 1 PostgreSQL database); 100 MB total storage | no |  | verified |
| `insforge` | [InsForge](https://insforge.dev/pricing) | free-plan | 500 MB Postgres database, 1 GB files, 5 GB bandwidth | ? | `insforge` | verified |
| `render-key-value` | [Render Key Value](https://render.com/docs/free) | free-plan | One free in-memory instance per workspace | no |  | verified |
| `yugabyte-aeon` | [YugabyteDB Aeon](https://www.yugabyte.com/pricing/) | free-plan | Free trial of YugabyteDB Aeon; Free Sandbox cluster for development (documented in Aeon docs) | no |  | unverified |
| `bonsai` | [Bonsai (managed OpenSearch/Elasticsearch)](https://bonsai.io/pricing) | cheap-paid | Staging $15/month (1 GB disk, 256 MB memory, 100k docs) | yes |  | verified |
| `crunchy-bridge` | [Crunchy Bridge](https://www.crunchydata.com/pricing) | cheap-paid | Hobby-0 $9/month (2 shared cores, 0.5 GB RAM) + $0.10/GB storage | yes |  | likely |
| `planetscale` | [PlanetScale (Postgres, Vitess MySQL, Neki)](https://planetscale.com/pricing) | cheap-paid | PlanetScale Postgres single node from $5/month; Metal from $50/month | yes | `pscale` | verified |
| `plausible` | [Plausible Analytics](https://plausible.io/#pricing) | cheap-paid | $9/month | no |  | verified |
| `pockethost` | [PocketHost (hosted PocketBase)](https://pockethost.io/pricing) | cheap-paid | $9.99/instance/month, $59.99/year or $149.99 lifetime (10 GB storage per paid instance) | yes |  | verified |
| `sevalla-db` | [Sevalla database hosting (formerly Kinsta)](https://sevalla.com/pricing/) | cheap-paid | Free trial available | ? |  | likely |
| `turbopuffer` | [turbopuffer](https://turbopuffer.com/pricing) | cheap-paid | Launch plan $16/month minimum usage | yes |  | verified |
| `lancedb-cloud` | [LanceDB Cloud](https://lancedb.com/pricing) | pay-as-you-go |  | ? |  | unverified |
| `xata` | [Xata (Postgres with branching)](https://xata.io/pricing) | pay-as-you-go | $0.012/hour micro instance (~$9/month) + $0.28/GB-month storage | ? |  | verified |
| `alibaba-cloud-db-trial` | [Alibaba Cloud database free trials (PolarDB, ApsaraDB RDS)](https://www.alibabacloud.com/campaign/benefits) | credits | PolarDB free-trial program: one instance per month for a 30-day trial in selected regions; ApsaraDB RDS for MySQL: 1-month trial instance for first-time buyers | yes |  | unverified |
| `arangodb` | [Arango Managed Platform (ArangoDB)](https://arango.ai/pricing/) | credits | Free trial of the managed platform (AWS or GCP) | ? |  | unverified |
| `chroma-cloud` | [Chroma Cloud](https://www.trychroma.com/pricing) | credits | Starter plan $0/month + $5 free credits; Up to 10 databases, 10 team members | ? |  | likely |
| `clickhouse-cloud` | [ClickHouse Cloud](https://clickhouse.com/pricing) | credits | $300 trial credits for 30 days | no |  | verified |
| `cockroachdb` | [CockroachDB Cloud (Cockroach Continuum)](https://www.cockroachlabs.com/pricing/) | credits | $400 credit for 30 days (new organizations) | no |  | verified |
| `elastic-cloud` | [Elastic Cloud](https://www.elastic.co/pricing) | credits | 14-day free trial (Serverless or Hosted) | no |  | likely |
| `huawei-cloud-db-trial` | [Huawei Cloud database free packages (RDS, GaussDB)](https://activity-intl.huaweicloud.com/en-us/free_packages/index.html) | credits | New accounts (registered from 1 Jan 2025) get free usage of specified products for 12 months, region-limited; RDS free-instance promotion and GaussDB(DWS) one-… | yes |  | unverified |
| `meilisearch-cloud` | [Meilisearch Cloud](https://www.meilisearch.com/pricing) | credits | 14-day free trial, no credit card | no |  | verified |
| `memgraph-cloud` | [Memgraph Cloud](https://memgraph.com/pricing) | credits | Free trial of fully managed Memgraph Cloud (AWS, 1-32 GB RAM); 30-day Enterprise trial on request | ? |  | likely |
| `scylladb-cloud` | [ScyllaDB Cloud](https://www.scylladb.com/pricing/) | credits | 30-day developer free trial on small instances (e.g. t3.micro); 48-hour production-grade evaluation | ? |  | verified |
| `snowflake-trial` | [Snowflake (trial)](https://www.snowflake.com/en/pricing-options/) | credits | 30-day trial with a free usage balance (credits consumed by warehouses and storage) | no |  | verified |
| `tiger-cloud` | [Tiger Cloud (Timescale)](https://www.tigerdata.com/pricing) | credits | 30-day free trial of the Performance plan, no credit card | no |  | verified |
| `typesense-cloud` | [Typesense Cloud](https://cloud.typesense.org/pricing) | credits | Free credits to start a small cluster, no credit card | no |  | likely |
| `render-postgres` | [Render Postgres](https://render.com/docs/free) | ephemeral | 1 free Postgres per workspace: 256 MB RAM, 1 GB storage, 100 connections; Free Postgres expires 30 days after creation (14-day grace to upgrade, then deleted) | no |  | verified |

## Storage, drives and datasets (84)

| ID | Provider | Offer | Free tier / price | Card | CLI | Confidence |
|---|---|---|---|---|---|---|
| `b2` | [Backblaze B2](https://www.backblaze.com/cloud-storage/pricing) | always-free | First 10 GB storage always free; Free egress up to 3x average monthly storage, then $0.01/GB | no | `b2` | verified |
| `borgbase` | [BorgBase](https://www.borgbase.com/pricing) | always-free | 10 GB free forever; Encrypted Borg/Restic repositories with your own key | no |  | verified |
| `box` | [Box](https://www.box.com/pricing/individual) | always-free | Individual: 10 GB storage; 250 MB max file upload, 1 file version | no | `box` | likely |
| `cloudinary` | [Cloudinary](https://cloudinary.com/pricing) | always-free | 25 monthly credits (1 credit ~ 1 GB storage, 1 GB bandwidth or 1,000 transformations); 3 users / 1 account | no | `cld` | verified |
| `codeberg` | [Codeberg](https://blog.codeberg.org/new-storage-limits-on-codeberg-what-you-need-to-know.html) | always-free | Default quota: 750 MiB Git repositories + 1.5 GiB for LFS, packages, releases and attachments; Increases available on request | no |  | likely |
| `cubepath-object-storage` | [CubePath Object Storage](https://cubepath.com/object-storage) | always-free | 5 GiB-month storage per organization and tier, every month; 5 GiB egress/month | ? |  | verified |
| `dropbox` | [Dropbox](https://www.dropbox.com/plans) | always-free | Dropbox Basic: 2 GB storage; Up to 3 devices | no |  | verified |
| `figshare` | [Figshare](https://info.figshare.com/user-guide/account-limits/) | always-free | 20 GB private storage quota; 20 GB max file size | no |  | likely |
| `filen` | [Filen](https://filen.io/pricing) | always-free | 10 GB free (end-to-end encrypted); +10 GB per referral, up to 50 GB | no |  | verified |
| `gcs` | [Google Cloud Storage](https://cloud.google.com/free/docs/free-cloud-features) | always-free | 5 GB-months Standard storage (us-east1, us-west1, us-central1 only); 5,000 Class A + 50,000 Class B operations/month | yes | `gcloud` | verified |
| `github-releases-lfs` | [GitHub Releases, LFS and Packages](https://docs.github.com/en/billing/concepts/product-billing/git-lfs) | always-free | Git LFS: 10 GiB storage + 10 GiB bandwidth/month (Free and Pro personal accounts); Release assets: no total quota, 2 GiB per file | no | `gh` | likely |
| `google-drive` | [Google Drive](https://one.google.com/about/plans) | always-free | Up to 15 GB shared across Drive, Gmail and Photos; Some new accounts in select regions get 5 GB until a phone number is linked (test since 2026-05) | no |  | verified |
| `harvard-dataverse` | [Harvard Dataverse](https://support.dataverse.harvard.edu/researchers) | always-free | Up to 1 TB per researcher (anyone, not only Harvard); 2.5 GB per file via browser upload | no |  | likely |
| `huggingface-hub` | [Hugging Face Hub (repos + Storage Buckets)](https://huggingface.co/docs/hub/storage-limits) | always-free | Public models/datasets/buckets: best-effort free storage (use responsibly beyond the first few GB); Free users/orgs: 100 GB private storage | no | `hf` | verified |
| `icedrive` | [Icedrive](https://icedrive.net/pricing) | always-free | 10 GB free | no |  | likely |
| `icloud-drive` | [iCloud Drive](https://www.apple.com/icloud/) | always-free | 5 GB free with an Apple Account (shared with device backups and Photos) | no |  | likely |
| `imagekit` | [ImageKit](https://imagekit.io/plans/) | always-free | 20 GB bandwidth/month; 3 GB DAM storage | no |  | verified |
| `internet-archive` | [Internet Archive](https://archive.org/) | always-free | Free public uploads with no stated total quota; S3-like API (IA-S3) and rclone backend | no | `ia` | likely |
| `internxt` | [Internxt (Drive + S3)](https://internxt.com/pricing) | always-free | 1 GB encrypted cloud storage free | no | `internxt` | verified |
| `jottacloud` | [Jottacloud](https://www.jottacloud.com/en/pricing) | always-free | 5 GB free (individuals) | no |  | likely |
| `jsdelivr` | [jsDelivr](https://www.jsdelivr.com/) | always-free | Free public CDN for npm packages and GitHub repos, no account; No bandwidth limits | no |  | verified |
| `kaggle-datasets` | [Kaggle Datasets](https://www.kaggle.com/docs/datasets) | always-free | Free public and private datasets; Reported limits: ~200 GB per dataset and 200 GB private quota (size counted uncompressed) | no | `kaggle` | likely |
| `kdrive` | [Infomaniak kDrive](https://www.infomaniak.com/en/kdrive/prices) | always-free | 15 GB kDrive free for life (with free kSuite: plus 20 GB mail) | no |  | likely |
| `koofr` | [Koofr](https://koofr.eu/pricing/) | always-free | 10 GB free forever; Paid plans add on top of the free 10 GB | no |  | verified |
| `mailru-cloud` | [Mail.ru Cloud (VK Cloud Mail Space)](https://cloud.mail.ru/) | always-free | 8 GB free, shared with Mail.ru mail | no |  | likely |
| `mega` | [MEGA (Cloud Drive + S4)](https://mega.io/pricing) | always-free | 20 GB free cloud drive storage; Transfer quota limits on free accounts (dynamic) | no |  | likely |
| `mendeley-data` | [Mendeley Data](https://data.mendeley.com/faq) | always-free | 10 GB per dataset; Free DOI on publish | no |  | likely |
| `nextcloud-providers` | [Nextcloud hosted providers (simple signup)](https://nextcloud.com/sign-up/) | always-free | Certified partner providers offer free home accounts with 2-5 GB storage | no |  | verified |
| `onedrive` | [Microsoft OneDrive](https://www.microsoft.com/en-us/microsoft-365/onedrive/compare-onedrive-plans) | always-free | 5 GB free with a Microsoft account | no |  | likely |
| `oracle-block-volume` | [Oracle Block Volumes](https://docs.oracle.com/en-us/iaas/Content/FreeTier/freetier_topic-Always_Free_Resources.htm) | always-free | 200 GB combined boot and data volumes and 5 volume backups in the home region | yes | `oci` | verified |
| `oracle-object-storage` | [Oracle Cloud Object Storage](https://docs.oracle.com/en-us/iaas/Content/FreeTier/freetier_topic-Always_Free_Resources.htm) | always-free | 20 GB combined Standard + Infrequent Access + Archive (Always Free); 50,000 Object Storage API requests/month | yes | `oci` | verified |
| `osf` | [OSF (Open Science Framework)](https://help.osf.io/article/137-osf-storage-caps) | always-free | Private projects: 5 GB in OSF Storage; Public projects: 50 GB in OSF Storage | no |  | verified |
| `pcloud` | [pCloud](https://www.pcloud.com/cloud-storage-pricing-plans.html) | always-free | Up to 10 GB free (starts smaller, extra GB unlocked via setup tasks and referrals) | no |  | likely |
| `pikpak` | [PikPak](https://mypikpak.com/) | always-free | 6 GB free storage | no |  | likely |
| `pinata` | [Pinata (IPFS)](https://pinata.cloud/pricing) | always-free | 1 GB storage, 500 files; 10 GB bandwidth/month | no |  | verified |
| `proton-drive` | [Proton Drive](https://proton.me/drive/pricing) | always-free | Proton Free: 5 GB (starts at 2 GB; full 5 GB after completing the welcome checklist) | no |  | verified |
| `qiniu-kodo` | [Qiniu Kodo](https://www.qiniu.com/prices/kodo) | always-free | 10 GB Standard storage/month; 10 GB/month free CDN origin (back-to-source) traffic | no |  | verified |
| `statically` | [Statically](https://statically.io/) | always-free | Free CDN for Git repositories (GitHub, GitLab, Bitbucket), npm and WordPress assets, no account | no |  | likely |
| `sync-com` | [Sync.com](https://www.sync.com/pricing-individual/) | always-free | 5 GB free (end-to-end encrypted) | no |  | likely |
| `terabox` | [TeraBox](https://www.terabox.com/) | always-free | Up to 1 TB free storage | no |  | likely |
| `tigris` | [Tigris Object Storage](https://www.tigrisdata.com/pricing/) | always-free | 5 GB Standard storage/month; 10,000 Class A (PUT/COPY/POST/LIST) + 100,000 Class B (GET etc.) requests/month | no | `tigris` | verified |
| `uploadcare` | [Uploadcare](https://uploadcare.com/pricing/) | always-free | 1,000 operations/month; 500 MB max file size | no |  | verified |
| `yandex-disk` | [Yandex Disk](https://360.yandex.com/disk/) | always-free | 5 GB free | no |  | likely |
| `zenodo` | [Zenodo](https://support.zenodo.org/help/en-gb/1-upload-deposit/80-what-are-the-size-limitations-of-zenodo) | always-free | Up to 50 GB per record, max 100 files; One-time quota increase up to 200 GB for a single record on request | no |  | likely |
| `cloudflare-r2` | [Cloudflare R2 Standard](https://developers.cloudflare.com/r2/pricing/) | monthly-free | 10 GB-months Standard, 1M Class A and 10M Class B operations per month. Free internet egress. | yes | `wrangler` | verified |
| `firebase-storage` | [Cloud Storage for Firebase](https://firebase.google.com/pricing) | monthly-free | No-cost usage on Blaze plan: 5 GB stored (legacy *.appspot.com buckets: 1 GB/day download, 20,000 uploads + 50,000 downloads/day); New default buckets follow G… | yes | `firebase` | verified |
| `roboflow` | [Roboflow](https://roboflow.com/pricing) | monthly-free | 10 credits/month (about 30 training runs or 80,000 inferences); no rollover; Private projects, model-weights download, unlimited admin seats | no | `roboflow` | verified |
| `baidu-netdisk` | [Baidu Netdisk (百度网盘)](https://pan.baidu.com/buy/center) | free-plan | Free account with storage quota; non-members heavily throttled on download | no |  | unverified |
| `cvat` | [CVAT Online (cvat.ai)](https://www.cvat.ai/pricing/cvat-online) | free-plan | Free personal workspace: 1 GB internal storage; 1 project, 3 tasks | no |  | verified |
| `filebase` | [Filebase](https://filebase.com/pricing/) | free-plan | 5 GB storage shared across S3 object storage and IPFS; Object egress free | no |  | verified |
| `huggingface` | [Hugging Face (Hub, Spaces, Inference Providers)](https://huggingface.co/pricing) | free-plan | Hub: best-effort public storage, 100 GB private storage (free user/org); Free CPU Basic Spaces (2 vCPU, 16 GB); static Spaces free | no | `hf` | verified |
| `neon-object-storage` | [Neon Object Storage](https://neon.com/pricing) | free-plan | 5 GB per free project | no | `neon` | verified |
| `supabase-storage` | [Supabase Storage](https://supabase.com/pricing) | free-plan | 1 GB file storage; 5 GB egress + 5 GB cached egress/month | no | `supabase` | verified |
| `supervisely` | [Supervisely Community](https://supervisely.com/pricing/) | free-plan | Community: 2 members; 5 GB storage, 10,000 files | no |  | verified |
| `uploadthing` | [UploadThing](https://uploadthing.com/pricing) | free-plan | 2 GB storage shared across apps; Unlimited uploads and downloads | no |  | verified |
| `vercel-blob` | [Vercel Blob](https://vercel.com/docs/vercel-blob/usage-and-pricing) | free-plan | Hobby includes 1 GB storage, 10,000 simple and 2,000 advanced operations and 10 GB transfer | no | `vercel` | verified |
| `rclone` | [rclone](https://rclone.org/) | local-tool | Open-source local CLI (MIT), no account; 70+ backends: S3-compatible, drives, B2, GCS, Azure, WebDAV, SFTP | ? | `rclone` | verified |
| `upyun-uss` | [UpYun USS (Youpai Cloud)](https://www.upyun.com/league) | application | UpYun Alliance (又拍云联盟): free storage + CDN traffic for sites displaying the UpYun logo (historically 10 GB storage + 15 GB/month CDN) | no |  | unverified |
| `115-cloud` | [115 Cloud (115网盘)](https://115.com/) | cheap-paid | VIP membership | ? |  | unverified |
| `bunny` | [bunny.net (Storage + CDN)](https://bunny.net/pricing/storage/) | cheap-paid | 14-day free trial, no credit card; Free egress from Bunny Storage to Bunny CDN | no |  | verified |
| `bunny-storage` | [Bunny Storage](https://bunny.net/pricing/storage/) | cheap-paid | $1/month minimum | no |  | verified |
| `contabo-object-storage` | [Contabo Object Storage](https://contabo.com/en/object-storage/) | cheap-paid | Unlimited free data transfer included in the flat price | yes |  | verified |
| `digitalocean-spaces` | [DigitalOcean Spaces](https://www.digitalocean.com/pricing/spaces-object-storage) | cheap-paid | $5/month (250 GiB storage + 1 TiB outbound, built-in CDN) | yes | `doctl` | verified |
| `hetzner-object-storage` | [Hetzner Object Storage](https://www.hetzner.com/storage/object-storage/) | cheap-paid | EUR 6.49/month (includes 1 TB storage + 1 TB egress) | yes |  | verified |
| `hetzner-storage-box` | [Hetzner Storage Box](https://www.hetzner.com/storage/storage-box/) | cheap-paid | EUR 3.20/month (BX11, 1 TB) | yes |  | likely |
| `idrive-e2` | [IDrive e2](https://www.idrive.com/s3-storage-e2/pricing) | cheap-paid | Free 10 GB to try; Free egress up to 3x stored volume, then $0.01/GB | ? |  | likely |
| `impossible-cloud` | [Impossible Cloud](https://www.impossiblecloud.com/en-us/pricing) | cheap-paid | 30-day free trial (1 TB), no payment details; No egress or API call fees | no |  | likely |
| `linode-object-storage` | [Akamai (Linode) Object Storage](https://www.akamai.com/cloud/pricing/object-storage) | cheap-paid | $5/month (250 GB storage + 1 TB transfer) | yes | `linode-cli` | likely |
| `rsync-net` | [rsync.net](https://www.rsync.net/pricing.html) | cheap-paid | $0.015/GB-month (800 GB minimum); borg accounts $0.01/GB-month (200 GB minimum) | yes |  | verified |
| `vultr-object-storage` | [Vultr Object Storage](https://docs.vultr.com/support/products/storage/pricing-and-billing) | cheap-paid | $6/month Archive tier (1000 GB archival + 1 TB bandwidth); Standard $18/month (1 TB + 1 TB) | yes | `vultr-cli` | likely |
| `wasabi` | [Wasabi Hot Cloud Storage](https://wasabi.com/pricing) | cheap-paid | 30-day free trial (1 TB); No egress or API request fees (fair-use: egress <= stored volume) | no |  | likely |
| `huawei-obs` | [Huawei Cloud OBS](https://www.huaweicloud.com/intl/en-us/product/obs.html) | pay-as-you-go |  | yes |  | unverified |
| `ovh-object-storage` | [OVHcloud Object Storage](https://www.ovhcloud.com/en/public-cloud/prices/) | pay-as-you-go | No egress fees (per OVHcloud product page); Ingress, internal traffic and API calls free | yes |  | likely |
| `scaleway-object-storage` | [Scaleway Object Storage](https://www.scaleway.com/en/pricing/storage/) | pay-as-you-go | 75 GB egress free every month, then EUR 0.01/GB | yes | `scw` | verified |
| `telnyx-storage` | [Telnyx Cloud Storage](https://telnyx.com/pricing/storage) | pay-as-you-go | No egress fees; $0 platform fee | ? |  | verified |
| `alibaba-oss` | [Alibaba Cloud OSS](https://www.alibabacloud.com/help/en/oss/free-quota-for-new-users) | credits | New users: 500 GB Standard LRS for 1 month (individual) or 1 TB (enterprise); 5 GB/month free Standard LRS quota in supported regions | yes | `aliyun` | verified |
| `aws-s3` | [Amazon S3](https://aws.amazon.com/s3/pricing/) | credits | New accounts (since 2025-07-15): $100 credits + up to $100 more for activities, Free plan lasts 6 months; 100 GB/month data transfer out to internet free (all… | yes | `aws` | verified |
| `azure-blob` | [Azure Blob Storage](https://azure.microsoft.com/en-us/pricing/free-services) | credits | New accounts: $200 credit for 30 days; 12 months free: 5 GB LRS hot block blob storage, 20,000 read + 10,000 write ops/month (new customers only) | yes | `az` | likely |
| `ibm-cos` | [IBM Cloud Object Storage](https://www.ibm.com/products/cloud-object-storage/pricing) | credits | Standard plan Free Tier: 5 GB Smart Tier storage for 12 months; Up to 20,000 GET requests/month during the 12 months | yes | `ibmcloud` | likely |
| `label-studio` | [Label Studio (HumanSignal)](https://humansignal.com/pricing/) | credits | Community Edition: open source, self-hosted, free (no hosted free plan); Starter Cloud (hosted): free trial only | ? |  | likely |
| `storacha` | [Storacha](https://storacha.network/pricing) | credits | 1 TB free for 30 days, no card; No API charges or retrieval fees | no |  | verified |
| `storj` | [Storj](https://www.storj.io/pricing) | credits | 30-day free trial (25 GB), no card; 2 free Object Mount licenses during trial | no | `uplink` | verified |
| `synology-c2` | [Synology C2 Storage](https://c2.synology.com/en-us/object-storage/pricing) | credits | 30-day free trial with a Synology account | ? |  | likely |
| `tencent-cos` | [Tencent Cloud COS](https://www.tencentcloud.com/document/product/436/6240) | credits | New COS users: 50 GB STANDARD storage for 6 months (180 days) | yes |  | likely |

## Networking, DNS and tunnels (45)

| ID | Provider | Offer | Free tier / price | Card | CLI | Confidence |
|---|---|---|---|---|---|---|
| `aws-gateway-endpoint` | [AWS gateway endpoints](https://docs.aws.amazon.com/vpc/latest/privatelink/gateway-endpoints.html) | always-free | No extra endpoint charge for S3 and DynamoDB gateway endpoints | yes | `aws` | verified |
| `aws-vpc` | [Amazon VPC](https://aws.amazon.com/vpc/pricing/) | always-free | No additional base VPC charge | yes | `aws` | verified |
| `azure-vnet` | [Azure Virtual Network](https://azure.microsoft.com/en-us/pricing/details/virtual-network/) | always-free | No base VNet charge | yes | `az` | verified |
| `cloudflare-dns` | [Cloudflare DNS (Free plan)](https://www.cloudflare.com/plans/) | always-free | Authoritative DNS, DNSSEC and proxied CDN/SSL on the Free website plan | no |  | likely |
| `cloudflare-tunnel` | [Cloudflare Tunnel and Zero Trust (Cloudflare One)](https://www.cloudflare.com/plans/zero-trust-services/) | always-free | Zero Trust Free plan: up to 50 users, $0 forever; Tunnel connector (cloudflared) and WARP device client included | ? | `cloudflared` | verified |
| `cloudns` | [ClouDNS](https://www.cloudns.net/premium/) | always-free | Free DNS: 1 zone, 50 records; 500K DNS queries/month on 4 unicast servers | no |  | verified |
| `desec` | [deSEC](https://desec.io/) | always-free | Free managed authoritative DNS with DNSSEC; REST API for domains and records | no |  | likely |
| `dev-tunnels` | [Microsoft Dev Tunnels](https://learn.microsoft.com/en-us/azure/azure-resource-manager/management/azure-subscription-service-limits#dev-tunnels-limits) | always-free | 5 GB bandwidth per user per month; 10 tunnels per user, 10 ports per tunnel | no | `devtunnel` | verified |
| `digitalocean-vpc` | [DigitalOcean VPC](https://docs.digitalocean.com/products/networking/vpc/details/pricing/) | always-free | Free traffic within a VPC or between same-datacenter peers | yes | `doctl` | verified |
| `digitalplat` | [DigitalPlat FreeDomain](https://github.com/DigitalPlatDev/FreeDomain) | always-free | Free domains under .dpdns.org, .us.kg, .qzz.io, .xx.kg and .qd.je; Point to any DNS provider through custom nameservers | no |  | verified |
| `duckdns` | [Duck DNS](https://www.duckdns.org/about.jsp) | always-free | Free dynamic DNS subdomains under duckdns.org; IP updates over HTTP(S) with a token | no |  | verified |
| `dynu` | [Dynu](https://www.dynu.com/en-US/DynamicDNS) | always-free | Free dynamic DNS with a free third-level domain or your own domain; Free dynamic DNS update client | no |  | likely |
| `eu-org` | [EU.org](https://nic.eu.org/) | always-free | Free subdomains of eu.org and its geographic subdomains (running since 1996) | no |  | verified |
| `freedns-afraid` | [FreeDNS (afraid.org)](https://freedns.afraid.org/) | always-free | Free DNS hosting for your domains; Dynamic DNS and shared subdomains | no |  | likely |
| `gradio` | [Gradio share links](https://www.gradio.app/guides/sharing-your-app) | always-free | demo.launch(share=True) creates a public *.gradio.live URL that proxies to your local app; Share links expire after 1 week | no |  | verified |
| `he-dns` | [Hurricane Electric Free DNS](https://dns.he.net/) | always-free | Free authoritative DNS hosting for forward and reverse zones; Dual-stack IPv4/IPv6 nameservers; A, AAAA, ALIAS, CAA, SSHFP, SRV and more | no |  | verified |
| `hetzner-network` | [Hetzner Cloud Networks](https://docs.hetzner.com/networking/networks/overview/) | always-free | Free private networks | yes | `hcloud` | verified |
| `is-a-dev` | [is-a.dev](https://www.is-a.dev/) | always-free | Free *.is-a.dev subdomain, requested by GitHub pull request | no |  | verified |
| `js-org` | [JS.ORG](https://js.org/) | always-free | Free *.js.org subdomain pointing at a GitHub Pages site | no |  | verified |
| `localhost-run` | [localhost.run](https://localhost.run/) | always-free | No signup or install: ssh -R 80:localhost:PORT localhost.run; Temporary *.lhr.life HTTPS URLs with automatic TLS | no |  | verified |
| `localxpose` | [LocalXpose](https://localxpose.io/pricing) | always-free | Starter: 2 active HTTP/HTTPS tunnels; SSL/TLS and unique subdomains | no |  | verified |
| `netbird` | [NetBird](https://netbird.io/pricing) | always-free | Cloud Free: up to 5 users and 100 machines; P2P WireGuard mesh, network routes, private DNS, NetBird SSH | ? | `netbird` | verified |
| `netlify-dns` | [Netlify DNS](https://www.netlify.com/pricing/) | always-free | Managed DNS for domains added to a Netlify team | no |  | likely |
| `oracle-load-balancer` | [Oracle Load Balancer](https://docs.oracle.com/en-us/iaas/Content/FreeTier/freetier_topic-Always_Free_Resources.htm) | always-free | One eligible flexible load balancer at 10 Mbps | yes | `oci` | verified |
| `oracle-vcn` | [Oracle Virtual Cloud Network](https://docs.oracle.com/en-us/iaas/Content/FreeTier/freetier_topic-Always_Free_Resources.htm) | always-free | Up to two VCNs on eligible Free Tier tenancies without trial credits | yes | `oci` | verified |
| `pangolin` | [Pangolin](https://pangolin.net/pricing) | always-free | Cloud Basic: up to 5 users, 5 sites, 5 domains; Custom domains, all resource types, peer-to-peer connections | no |  | verified |
| `pinggy` | [Pinggy](https://pinggy.io/#prices) | always-free | Unlimited data transfer; HTTP(S), TCP, UDP and TLS tunnels from a single ssh command | no |  | verified |
| `pp-ua` | [.pp.ua (NIC.UA)](https://nic.ua/en/domains/.pp.ua) | always-free | .pp.ua domain at 0.00 UAH for 1-year registration and renewal | no |  | likely |
| `tailscale` | [Tailscale](https://tailscale.com/pricing) | always-free | Personal mesh VPN for up to 6 users with unlimited user devices; 50 tagged resources, 3 ACL groups and 1,000 ephemeral resource minutes/month for CI runners or… | no | `tailscale` | verified |
| `tunnelmole` | [Tunnelmole](https://tunnelmole.com/) | always-free | No signup: npx tunnelmole PORT gives a public HTTPS URL; Open-source client and server, self-hostable | no | `tmole` | likely |
| `twingate` | [Twingate](https://www.twingate.com/pricing) | always-free | Starter: up to 5 users; Peer-to-peer connections and split tunneling | ? |  | verified |
| `zerotier` | [ZeroTier](https://www.zerotier.com/pricing/) | always-free | Personal: 10 devices on one network; One network admin | ? | `zerotier-cli` | verified |
| `zrok` | [zrok (NetFoundry)](https://zrok.io/pricing/) | always-free | 5 GB/day transfer; 25 environments | no | `zrok` | verified |
| `nextdns` | [NextDNS](https://nextdns.io/pricing) | monthly-free | 300,000 DNS queries/month; Unlimited devices and configurations | no |  | verified |
| `cloudflare-zero-trust` | [Cloudflare Zero Trust](https://www.cloudflare.com/plans/zero-trust-services/) | free-plan | Access and Gateway for up to 50 users on Zero Trust Free | yes |  | verified |
| `firezone` | [Firezone](https://www.firezone.dev/pricing) | free-plan | Starter includes 6 users and 10 service accounts for private network access; Resource policies, audit logs, REST API and gateway failover | no |  | verified |
| `openvpn-cloudconnexa` | [OpenVPN CloudConnexa](https://openvpn.net/cloud-vpn/pricing/) | free-plan | Starter includes 3 seats shared by users and connectors for private network access | no |  | verified |
| `bunny-dns` | [Bunny DNS](https://bunny.net/pricing/dns/) | cheap-paid | Up to 500 DNS zones with no per-query fees; Smart (scriptable) records and built-in monitoring | ? |  | verified |
| `ngrok` | [ngrok](https://ngrok.com/pricing) | credits | $5 one-time usage credit, valid 1 year and only on the Free plan; Up to 3 online endpoints, 1 GB data transfer, 20k HTTP/S requests | no | `ngrok` | verified |
| `azure-bastion` | [Azure Bastion Developer](https://learn.microsoft.com/en-us/azure/bastion/bastion-sku-comparison) | component | Free Developer SKU for remote access to one VM at a time within the same virtual network | yes |  | verified |
| `fly-private-network` | [Fly private IPv6 mesh](https://docs.fly.io/about/free-plan) | component | Private 6PN connectivity within an organization | yes | `flyctl` | verified |
| `gcp-direct-vpc-egress` | [Cloud Run Direct VPC egress](https://cloud.google.com/vpc/network-pricing) | component | No dedicated connector required | yes | `gcloud` | verified |
| `gcp-iap` | [Google Cloud Identity-Aware Proxy](https://cloud.google.com/iap/pricing) | component | Standard IAP access control for Google Cloud hosted apps and resources at no additional charge | yes |  | verified |
| `gcp-vpc` | [Google Cloud VPC](https://cloud.google.com/vpc/network-pricing) | component | Same-zone internal IPv4 traffic within a VPC has no charge | yes | `gcloud` | verified |
| `cloudflare-workers-vpc` | [Cloudflare Workers VPC](https://developers.cloudflare.com/workers-vpc/platform/pricing/) | beta | Free during open beta | no | `wrangler` | verified |

## Monitoring, logs and experiment tracking (34)

| ID | Provider | Offer | Free tier / price | Card | CLI | Confidence |
|---|---|---|---|---|---|---|
| `axiom` | [Axiom](https://axiom.co/pricing) | always-free | Personal: 500 GB/month data loading compute; 10 GB-hours/month query compute | no | `axiom` | verified |
| `better-stack` | [Better Stack (Uptime, Telemetry, formerly Logtail)](https://betterstack.com/pricing) | always-free | 10 monitors and heartbeats, 1 status page; 3 GB logs and 3 GB traces retained 3 days; 30 GB metrics | ? |  | verified |
| `bugsnag` | [BugSnag](https://www.bugsnag.com/pricing/) | always-free | 1 user; 7.5K error events and 1M performance spans/month | ? |  | verified |
| `checkly` | [Checkly](https://www.checklyhq.com/pricing/) | always-free | Hobby: 10 uptime monitors, 2-minute max frequency, 6 locations; 1,000 Playwright browser check runs and 10,000 API check runs/month | ? | `checkly` | verified |
| `databricks-free` | [Databricks Free Edition (incl. managed MLflow)](https://www.databricks.com/learn/free-edition) | always-free | Serverless-only workspace: notebooks with a daily fair-use quota; 1 SQL warehouse, 2X-Small | no | `databricks` | verified |
| `datadog` | [Datadog](https://www.datadoghq.com/pricing/) | always-free | Up to 5 Basic infrastructure hosts; 1-day metric retention | ? |  | verified |
| `glitchtip` | [GlitchTip](https://glitchtip.com/pricing) | always-free | Hobby: 1,000 events/month; Error tracking with 30-day retention | ? |  | verified |
| `grafana` | [Grafana Cloud](https://grafana.com/pricing/) | always-free | 10k active metrics series/month; 50 GB logs, 50 GB traces and 50 GB profiles ingested/month | no |  | verified |
| `honeybadger` | [Honeybadger](https://www.honeybadger.io/plans/) | always-free | Developer: 5,000 errors/month, 1 user; 50 MB/day Insights logs/events | ? |  | verified |
| `honeycomb` | [Honeycomb](https://www.honeycomb.io/pricing) | always-free | Up to 20M events/month; Up to 100M metrics data points/month | ? |  | verified |
| `hyperping` | [Hyperping](https://hyperping.com/pricing) | always-free | 20 monitors; No credit card required | no |  | verified |
| `instatus` | [Instatus](https://instatus.com/pricing) | always-free | Starter: 15 monitors with 2-minute checks; Hosted status page | ? |  | verified |
| `new-relic` | [New Relic](https://newrelic.com/pricing) | always-free | 100 GB/month data ingest; 1 full platform user plus unlimited basic users | no | `newrelic` | verified |
| `openstatus` | [OpenStatus](https://www.openstatus.dev/pricing) | always-free | Hobby: 1 monitor, 10-minute minimum interval; 1 status page with 3 components | no |  | verified |
| `rollbar` | [Rollbar](https://rollbar.com/pricing/) | always-free | 5K error occurrences/month; 1K session replays/month | ? |  | verified |
| `sentry` | [Sentry](https://sentry.io/pricing/) | always-free | Developer plan: 1 user, 5k errors/month; 5 GB logs, 5 GB application metrics, 5M spans/month | ? | `sentry-cli` | verified |
| `splunk-observability` | [Splunk Observability Cloud Free Edition (incl. Agent Observ…](https://www.splunk.com/en_us/products/pricing.html) | always-free | Free Edition: full platform for up to 15 hosts, no time limit; APM, infrastructure monitoring; log monitoring 'coming soon' | ? |  | likely |
| `statuscake` | [StatusCake](https://www.statuscake.com/pricing/) | always-free | 10 uptime monitors; 5-minute check rate | ? |  | verified |
| `uptimerobot` | [UptimeRobot](https://uptimerobot.com/pricing/) | always-free | 50 monitors at 5-minute intervals; HTTP, port, ping, keyword, API, UDP and DNS monitors | no |  | verified |
| `arize-phoenix` | [Arize AX / Phoenix](https://arize.com/pricing/) | monthly-free | AX Free: 25k trace spans/month; 1 GB ingestion/month | no |  | verified |
| `braintrust` | [Braintrust](https://www.braintrust.dev/pricing) | monthly-free | Starter: 1 GB processed data/month (+$4/GB); 10k scores/month (+$2.50 per 1k) | no |  | verified |
| `helicone` | [Helicone](https://www.helicone.ai/pricing) | monthly-free | Hobby: 10,000 requests/month logged; 1 GB storage, 7-day retention | no |  | verified |
| `laminar` | [Laminar (lmnr)](https://laminar.sh/pricing) | monthly-free | Free: 1 GB trace data/month (after dedup), no overage; 7-day data access | no |  | verified |
| `langfuse` | [Langfuse Cloud](https://langfuse.com/pricing) | monthly-free | Hobby: 50k units/month (traces, observations, scores); 30 days data access | no | `langfuse` | verified |
| `langsmith` | [LangSmith (LangChain)](https://www.langchain.com/pricing) | monthly-free | Developer: 1 seat; 5k base traces/month (14-day retention), then pay as you go | no |  | verified |
| `logfire` | [Pydantic Logfire](https://pydantic.dev/pricing) | monthly-free | Personal (free forever): 10M records/month (logs, spans, metrics), hard-capped at $0; 3 projects, 30-day retention | no | `logfire` | verified |
| `promptlayer` | [PromptLayer](https://www.promptlayer.com/pricing/) | monthly-free | Free: 2.5k logged requests/month; 5 users, 1 workspace, 10 prompts | no |  | verified |
| `traceloop` | [Traceloop (OpenLLMetry)](https://www.traceloop.com/pricing) | monthly-free | Free forever: up to 50K spans/month; Up to 5 seats | no |  | verified |
| `clearml` | [ClearML (hosted)](https://clear.ml/pricing) | free-plan | Community plan: up to 3 users; 100 GB artifact storage | no | `clearml-init` | verified |
| `comet` | [Comet (MLOps experiment management)](https://www.comet.com/site/pricing/) | free-plan | Free: 1 platform user, experiment tracking, dataset versioning, model registry; Training hours under a fair-usage policy | no |  | verified |
| `dagshub` | [DagsHub](https://dagshub.com/pricing/) | free-plan | Individual: unlimited public repos with unlimited collaborators; Unlimited private repos for non-commercial use, up to 2 collaborators | no | `dagshub` | verified |
| `opik` | [Opik by Comet (LLM observability)](https://www.comet.com/site/pricing/) | free-plan | Free Cloud: 25k spans/month; 60-day span retention | no | `opik` | verified |
| `wandb` | [Weights & Biases (CoreWeave Forge)](https://www.coreweave.com/forge-pricing) | free-plan | Free plan: up to 5 model seats; Storage: 5 GB/month (artifacts + run data), extra $0.03/GB on Pro | no | `wandb` | verified |
| `signoz` | [SigNoz Cloud](https://signoz.io/pricing/) | cheap-paid | Teams $49/month including $49 of usage | ? |  | verified |

## Realtime, video and device messaging (5)

| ID | Provider | Offer | Free tier / price | Card | CLI | Confidence |
|---|---|---|---|---|---|---|
| `daily` | [Daily Video](https://www.daily.co/pricing/video-sdk/) | monthly-free | 10,000 participant minutes per month for WebRTC calls | ? |  | verified |
| `emqx` | [EMQX Cloud Serverless](https://www.emqx.com/en/pricing) | monthly-free | Hosted MQTT broker with 1 million session minutes, 1 GB of traffic and 1 million rule actions per month | ? |  | verified |
| `livekit` | [LiveKit Cloud](https://livekit.com/pricing) | monthly-free | Build includes 1,000 agent session minutes, 5,000 WebRTC participant minutes and 50 GB downstream per month; $2.50 per month of LiveKit Inference credits for v… | ? | `lk` | verified |
| `pusher-channels` | [Pusher Channels](https://pusher.com/channels/pricing/) | monthly-free | Sandbox includes 200,000 messages per day and 100 concurrent connections for live web updates | ? |  | verified |
| `ably` | [Ably Realtime](https://ably.com/pricing) | free-plan | Live messaging, presence and chat for up to 500 monthly active users | ? | `ably` | verified |

## Content, maps and application features (7)

| ID | Provider | Offer | Free tier / price | Card | CLI | Confidence |
|---|---|---|---|---|---|---|
| `configcat` | [ConfigCat](https://configcat.com/pricing/) | monthly-free | Forever Free includes 10 feature flags, 2 environments and 2 products; 5 million config downloads and 20 GB network traffic per month | no | `configcat` | verified |
| `maptiler` | [MapTiler Cloud](https://www.maptiler.com/cloud/pricing/) | monthly-free | 5,000 map sessions, 1,000 search sessions, 2,000 3D sessions and 100,000 API requests per month; 5 GB storage with a one-file limit | no |  | verified |
| `novu` | [Novu Cloud](https://www.novu.co/pricing/) | monthly-free | 10,000 notification workflow runs per month with unlimited subscribers; 5 workflows, 2 environments and 3 team members | no |  | verified |
| `cloudflare-turnstile` | [Cloudflare Turnstile](https://developers.cloudflare.com/turnstile/plans/) | free-plan | Unlimited challenges with up to 20 widgets and 10 hostnames per widget | ? |  | verified |
| `contentful` | [Contentful](https://www.contentful.com/pricing/) | free-plan | One Starter Space with 25 content types, 2 environments and 10,000 records; 100,000 API calls and 50 GB of asset bandwidth per month | ? | `contentful` | verified |
| `growthbook` | [GrowthBook Cloud](https://www.growthbook.io/pricing) | free-plan | Starter allows 3 users and 1 project with unlimited feature flags, experiments and traffic | no |  | verified |
| `sanity` | [Sanity](https://www.sanity.io/pricing) | free-plan | 20 seats and 2 public datasets with 10,000 documents; 1 million API CDN requests and 250,000 API requests per month | ? | `sanity` | verified |

## Developer services (84)

| ID | Provider | Offer | Free tier / price | Card | CLI | Confidence |
|---|---|---|---|---|---|---|
| `auth0` | [Auth0 (Okta)](https://auth0.com/pricing) | always-free | Up to 25,000 monthly active users; Unlimited social connections, passwordless, 1 custom domain | no | `auth0` | verified |
| `aws-cloudshell` | [AWS CloudShell](https://aws.amazon.com/cloudshell/pricing/) | always-free | No extra charge for the shell environment (pay only for AWS resources used); 1 GB persistent storage per Region (deleted 120 days after last session) | yes |  | verified |
| `aws-cognito` | [Amazon Cognito](https://aws.amazon.com/cognito/pricing/) | always-free | 10,000 MAU/month on the Lite or Essentials tiers (direct or social sign-in); Does not expire after the 12-month AWS free period | yes | `aws` | verified |
| `azure-cloud-shell` | [Azure Cloud Shell](https://learn.microsoft.com/en-us/azure/cloud-shell/overview) | always-free | Cloud Shell host is free (Bash or PowerShell, az CLI preinstalled); Optional 5 GB Azure Files share for $HOME (regular storage charges) or ephemeral sessions w… | yes |  | verified |
| `azure-pipelines` | [Azure Pipelines](https://azure.microsoft.com/en-us/pricing/details/devops/azure-devops-services/) | always-free | 1 Microsoft-hosted parallel job with 1,800 minutes/month; 1 self-hosted parallel job with unlimited minutes | no | `az` | verified |
| `bitbucket-pipelines` | [Bitbucket Pipelines](https://www.atlassian.com/software/bitbucket/pricing) | always-free | Free workspace for up to 5 users, unlimited private repos; 50 Pipelines build minutes/month | ? |  | verified |
| `brevo` | [Brevo (formerly Sendinblue)](https://www.brevo.com/pricing/) | always-free | Up to 300 emails/day once the account is approved for sending; Transactional API and free SMTP relay | no |  | verified |
| `buildkite` | [Buildkite](https://buildkite.com/pricing) | always-free | Up to 5 active users; Up to 10 concurrent jobs on self-hosted agents | no |  | verified |
| `circleci` | [CircleCI](https://circleci.com/pricing/) | always-free | 30,000 credits/month (up to about 6,000 build minutes on a small Docker resource class); Up to 5 active users | no | `circleci` | verified |
| `clerk` | [Clerk](https://clerk.com/pricing) | always-free | Hobby: 50,000 monthly retained users (MRU) per app; Unlimited applications, up to 3 dashboard seats | no |  | verified |
| `cloudflare-email` | [Cloudflare Email Service (Email Routing and Sending)](https://developers.cloudflare.com/email-service/platform/pricing/) | always-free | Email Routing: unlimited inbound forwarding on Workers Free; Email Sending on Workers Free: only to verified destination addresses | no | `wrangler` | verified |
| `cloudflare-queues` | [Cloudflare Queues and Cron Triggers](https://developers.cloudflare.com/queues/platform/pricing/) | always-free | Queues on Workers Free: 10,000 operations/day, 24-hour message retention; Up to 10,000 queues per account | no | `wrangler` | verified |
| `codeberg-ci` | [Codeberg CI (Woodpecker and Forgejo Actions)](https://docs.codeberg.org/ci/) | always-free | Hosted Woodpecker CI for Codeberg repositories (linux/amd64); Forgejo Actions with your own self-hosted runners | no |  | verified |
| `cron-job-org` | [cron-job.org](https://cron-job.org/en/) | always-free | Free scheduled HTTP calls, as often as once per minute (60x/hour); REST API for managing jobs | no |  | verified |
| `cronitor` | [Cronitor](https://cronitor.io/pricing) | always-free | Hacker plan: 5 monitors; Email and Slack alerts | ? |  | verified |
| `descope` | [Descope](https://www.descope.com/pricing) | always-free | 7,500 monthly active users; 10 monthly active tenants, 3 SSO connections | ? |  | verified |
| `easycron` | [EasyCron](https://www.easycron.com/pricing) | always-free | 200 executions/day; 20-minute minimum interval, 5-second timeout | ? |  | verified |
| `env0` | [env zero (env0)](https://www.envzero.com/pricing) | always-free | 250 runs/month; 30 active environments | ? |  | verified |
| `firebase-auth` | [Firebase Authentication](https://firebase.google.com/pricing) | always-free | No cost up to 50K MAU for standard sign-in providers (with Identity Platform); No cost up to 50 MAU for SAML/OIDC providers | no | `firebase` | verified |
| `gitlab` | [GitLab.com CI/CD](https://about.gitlab.com/pricing/) | always-free | 400 compute minutes per top-level group per month; 5 users per top-level group | ? | `glab` | verified |
| `google-cloud-shell` | [Google Cloud Shell](https://cloud.google.com/shell/pricing) | always-free | Free browser shell VM with gcloud and tools preinstalled; 5 GB persistent $HOME (deleted after 120 days without use) | no | `gcloud` | verified |
| `hanko` | [Hanko Cloud](https://www.hanko.io/pricing) | always-free | Starter: 10,000 MAU; 2 projects | no |  | verified |
| `hcp-terraform` | [HCP Terraform (formerly Terraform Cloud)](https://www.hashicorp.com/en/pricing) | always-free | Up to 500 managed resources; Unlimited users; SSO, policy as code, run tasks and HCP Terraform agents | no | `terraform` | likely |
| `healthchecks` | [Healthchecks.io](https://healthchecks.io/pricing/) | always-free | Hobbyist: monitor 20 cron jobs; 100 log entries per job | no |  | verified |
| `hookdeck` | [Hookdeck](https://hookdeck.com/pricing) | always-free | Developer plan: up to 10,000 events; 3-day retention, 1 user | ? | `hookdeck` | verified |
| `inngest` | [Inngest](https://www.inngest.com/pricing) | always-free | 50k executions/month; 500k events ingested, 100k queue depth | no |  | verified |
| `kinde` | [Kinde](https://www.kinde.com/pricing/) | always-free | 10,500 monthly active users; Email, SMS and social login, MFA, B2B organizations | no |  | verified |
| `logto` | [Logto Cloud](https://logto.io/pricing) | always-free | Up to 50,000 MAU; 50K tokens | no |  | verified |
| `loops` | [Loops](https://loops.so/pricing) | always-free | Up to 1,000 subscribed contacts; 4,000 marketing sends per 30 days | ? |  | verified |
| `mailersend` | [MailerSend](https://www.mailersend.com/pricing) | always-free | 500 emails/month; Email API and SMTP relay | ? |  | verified |
| `mailgun` | [Mailgun](https://www.mailgun.com/pricing/) | always-free | 100 emails/day; 1 custom sending domain, 1 API key, 1 inbound route | ? |  | verified |
| `mailjet` | [Mailjet](https://www.mailjet.com/pricing/) | always-free | 6,000 emails/month, 200 emails/day; 1,000 contacts | ? |  | verified |
| `mailtrap` | [Mailtrap](https://mailtrap.io/pricing/) | always-free | 4,000 emails/month, up to 150/day; 1 domain, 1 user | ? |  | verified |
| `oracle-cloud-shell` | [OCI Cloud Shell](https://docs.oracle.com/en-us/iaas/Content/API/Concepts/cloudshellintro.htm) | always-free | Free browser Linux shell (within tenancy monthly limits) with pre-authenticated OCI CLI, Ansible, podman; 5 GB encrypted persistent $HOME in the home region | yes |  | verified |
| `plunk` | [Plunk](https://www.useplunk.com/pricing) | always-free | 1,000 emails/month; Transactional email, campaigns, workflows and inbound email | no |  | verified |
| `postmark` | [Postmark](https://postmarkapp.com/pricing) | always-free | Developer plan: 100 emails/month, never expires; No overages allowed on the free plan | no |  | verified |
| `propelauth` | [PropelAuth](https://www.propelauth.com/pricing) | always-free | 10,000 MAU; Unlimited organizations and waitlist users | ? |  | verified |
| `pulumi-cloud` | [Pulumi Cloud](https://www.pulumi.com/pricing/) | always-free | 1 user, unlimited projects, stacks, environments and updates; IaC state management, Pulumi Deployments, 1 delivery pipeline | no | `pulumi` | verified |
| `resend` | [Resend](https://resend.com/pricing) | always-free | 3,000 emails/month, capped at 100 emails/day; 3 domains, 3 inboxes | no |  | verified |
| `restate` | [Restate Cloud](https://restate.dev/cloud/) | always-free | 100k durable actions/month; No credit card required | no |  | verified |
| `segfault` | [Segfault.net (THC disposable root servers)](https://thc.org/segfault/) | always-free | Free disposable root server (VM) per SSH login: ssh root@segfault.net (password 'segfault'); Kali Linux tools, encrypted /sec and /home, reverse TCP/UDP port o… | no |  | verified |
| `smtp2go` | [SMTP2GO](https://www.smtp2go.com/pricing/) | always-free | 1,000 emails/month | ? |  | verified |
| `spacelift` | [Spacelift](https://spacelift.io/pricing) | always-free | 2 users, 1 API key; IaC workflows with spaces and VCS integration | no | `spacectl` | verified |
| `stytch` | [Stytch](https://stytch.com/pricing) | always-free | 10,000 monthly active users and AI agents; Unlimited organizations, 5 SSO or SCIM connections | no |  | verified |
| `supabase-auth` | [Supabase Auth](https://supabase.com/pricing) | always-free | 50,000 monthly active users on the Free plan | no | `supabase` | verified |
| `svix` | [Svix](https://www.svix.com/pricing/) | always-free | Up to 50k webhook messages/month; 50 messages/second | ? |  | verified |
| `upstash-qstash` | [Upstash QStash and Workflow](https://upstash.com/pricing/qstash) | always-free | QStash: 1,000 messages/day; Upstash Workflow: 1,000 steps/day | no |  | verified |
| `workos-authkit` | [WorkOS AuthKit](https://workos.com/pricing) | always-free | User management free up to 1 million users; Social auth, MFA, RBAC | ? |  | verified |
| `zitadel` | [ZITADEL Cloud](https://zitadel.com/pricing) | always-free | Unlimited users and organizations; 100 daily active users | ? |  | verified |
| `activepieces` | [Activepieces Cloud](https://www.activepieces.com/pricing) | monthly-free | 1,000 credits/month for automation with flows, agents and tables; Unlimited flows for up to 5 users | no |  | verified |
| `aws-codebuild` | [AWS CodeBuild](https://aws.amazon.com/codebuild/pricing/) | monthly-free | 100 build minutes/month on general1.small or arm1.small (on-demand EC2); 6,000 build seconds/month on Lambda 1 GB compute | yes | `aws` | verified |
| `aws-eventbridge-scheduler` | [EventBridge Scheduler](https://aws.amazon.com/eventbridge/pricing/) | monthly-free | 14M invocations per month | yes | `aws` | verified |
| `aws-sqs` | [Amazon SQS](https://aws.amazon.com/sqs/pricing/) | monthly-free | 1M requests per month | yes | `aws` | verified |
| `blacksmith` | [Blacksmith](https://www.blacksmith.sh/pricing) | monthly-free | 3,000 free GitHub Actions runner minutes/month | no |  | verified |
| `cloudamqp` | [CloudAMQP Little Lemur](https://www.cloudamqp.com/plans/) | monthly-free | Shared RabbitMQ for development with 1 million messages per month and 20 connections; Up to 100 queues and 10,000 queued messages | ? |  | verified |
| `cloudflare-workflows` | [Cloudflare Workflows](https://developers.cloudflare.com/workflows/reference/pricing/) | monthly-free | 3,000 steps/day and 1 GB-month on Workers Free | no | `wrangler` | verified |
| `gcp-artifact-registry` | [Google Cloud Artifact Registry](https://docs.cloud.google.com/free/docs/free-cloud-features) | monthly-free | 0.5 GB storage/month | yes | `gcloud` | verified |
| `gcp-pubsub` | [Google Cloud Pub/Sub](https://docs.cloud.google.com/free/docs/free-cloud-features) | monthly-free | 10 GiB messages/month | yes | `gcloud` | verified |
| `gcp-scheduler` | [Google Cloud Scheduler](https://cloud.google.com/scheduler/pricing) | monthly-free | 3 jobs per billing account | yes | `gcloud` | verified |
| `gcp-workflows` | [Google Cloud Workflows](https://docs.cloud.google.com/free/docs/free-cloud-features) | monthly-free | 5,000 internal steps and 2,000 external HTTP calls per month | yes | `gcloud` | verified |
| `github` | [GitHub (Actions + Codespaces)](https://docs.github.com/en/billing/concepts/product-billing/github-codespaces) | monthly-free | Codespaces (personal Free): 120 core-hours/month (= 60 h on a 2-core machine) + 15 GB-month storage; Pro: 180 core-hours + 20 GB; Actions: standard runners in… | no | `gh` | verified |
| `google-cloud-build` | [Google Cloud Build](https://cloud.google.com/build/pricing) | monthly-free | 2,500 free build-minutes/month per billing account (e2-standard-2, default pool); First 100 GB of extra build SSD free | yes | `gcloud` | verified |
| `hatchet` | [Hatchet Cloud](https://hatchet.run/pricing) | monthly-free | 1M task runs and 1M events free every month; 100 workers, 10 tenants, 50 users | no |  | verified |
| `semaphore` | [Semaphore CI](https://semaphore.io/pricing) | monthly-free | $15 free credits/month (about 2,000 Ubuntu x64 2-vCPU minutes); 20 concurrent jobs | ? | `sem` | verified |
| `trigger-dev` | [Trigger.dev](https://trigger.dev/pricing) | monthly-free | $5/month of free compute credits; 20 concurrent runs, 10 schedules, unlimited tasks | no | `trigger.dev` | verified |
| `agenta` | [Agenta Cloud](https://agenta.ai/pricing) | free-plan | Hobby ($0 forever): 500 bonus credits at signup; 75 free credits/day on up to 10 days a month | no |  | likely |
| `codesandbox` | [CodeSandbox](https://codesandbox.io/pricing) | free-plan | Build (free) plan: unlimited browser and VM sandboxes, up to 5 members; Monthly VM credits on the free plan were documented as 400 credits (~40 h on a Nano VM)… | no |  | unverified |
| `github-container-registry` | [GitHub Container Registry](https://docs.github.com/en/billing/concepts/product-billing/github-packages) | free-plan | Container image storage and bandwidth currently free | no | `gh` | verified |
| `sdf` | [SDF Public Access UNIX System](https://sdf.org/) | free-plan | Free shell account (NetBSD) with basic tools, gopher/web space; Paid ARPA/MetaARPA memberships (one-time donation) unlock compilers, more disk and services | no |  | likely |
| `better-auth` | [Better Auth](https://www.better-auth.com/) | local-tool | Open-source TypeScript auth library that runs inside your own app and database | no |  | likely |
| `opentofu` | [OpenTofu](https://opentofu.org/) | local-tool | Open-source, Terraform-compatible IaC CLI; no account needed | no | `tofu` | verified |
| `sky` | [SkyPilot](https://docs.skypilot.ai/en/latest/) | local-tool | Open-source orchestrator that launches clusters and jobs on your own cloud and Kubernetes credentials | no | `sky` | verified |
| `github-student-pack` | [GitHub Student Developer Pack (cloud offers)](https://education.github.com/pack) | student | Microsoft Azure for Students: 25+ free services + US$100 credit, no credit card (18+); GitHub Codespaces Pro-level quota (180 core-hours, 20 GB) for verified s… | no |  | verified |
| `depot` | [Depot](https://depot.dev/pricing) | cheap-paid | Developer $20/month (2,000 GitHub Actions minutes, 500 container build minutes, 2,000 sandbox minutes, 25 GB cache) | ? | `depot` | verified |
| `amazon-ses` | [Amazon SES](https://aws.amazon.com/ses/pricing/) | pay-as-you-go | New AWS accounts: up to $200 of Free Tier credits usable on SES (free account plan lasts 6 months) | yes | `aws` | verified |
| `namespace` | [Namespace](https://namespace.so/pricing) | pay-as-you-go | Developer plan: no base fee, pay per use (Docker builds $0.05 each); Team $100/month | ? | `nsc` | verified |
| `daytona` | [Daytona](https://www.daytona.io/pricing) | credits | US$200 in free compute on signup, no credit card (not usable for GPU sandboxes); First 5 GiB storage free | no | `daytona` | verified |
| `e2b` | [E2B Sandboxes](https://e2b.dev/pricing) | credits | Hobby: US$100 one-time usage credit, no card required for most accounts; Sessions up to 1 h, 10 concurrent sandboxes, up to 8 vCPU/8 GiB per sandbox, 10 GiB di… | no | `e2b` | verified |
| `temporal-cloud` | [Temporal Cloud](https://temporal.io/pricing) | credits | $150 credits for 90 days | ? |  | verified |
| `zeptomail` | [Zoho ZeptoMail](https://www.zoho.com/zeptomail/pricing.html) | credits | First email credit free: 10,000 emails, valid 6 months | ? |  | likely |
| `cloudflare-preview` | [Workers temporary account](https://developers.cloudflare.com/workers/platform/claim-deployments/) | ephemeral | 60-minute claim window with limited resources including one 100 MB D1 | no | `wrangler` | verified |
| `here-now-preview` | [here.now preview](https://here.now/terms) | ephemeral | 24 hours before claim | ? |  | verified |
| `neon-claimable` | [Claimable Neon](https://neon.com/claimable-neon) | ephemeral | 72 hours, 100 MB storage, 1 GB transfer | no | `neon` | verified |
| `prisma-postgres-temporary` | [Prisma create-db](https://www.prisma.io/docs/postgres/npx-create-db) | ephemeral | Temporary Postgres for 30 minutes or 1–72 hours | no |  | verified |

## Other (6)

| ID | Provider | Offer | Free tier / price | Card | CLI | Confidence |
|---|---|---|---|---|---|---|
| `aws-parameter-store` | [AWS Systems Manager Parameter Store](https://aws.amazon.com/systems-manager/pricing/) | always-free | Standard parameters have no additional base charge | yes | `aws` | verified |
| `bitwarden-secrets` | [Bitwarden Secrets Manager](https://bitwarden.com/products/secrets-manager/) | always-free | Unlimited secrets; Up to 2 users and 3 projects | no | `bws` | verified |
| `doppler` | [Doppler](https://www.doppler.com/pricing) | always-free | Developer plan: free for 3 users; CLI, service tokens, integrations, 5 config syncs | no | `doppler` | verified |
| `infisical` | [Infisical](https://infisical.com/pricing) | always-free | Up to 5 identities (humans or machines); Unlimited projects, 100+ integrations | no | `infisical` | verified |
| `gcp-secret-manager` | [Google Cloud Secret Manager](https://cloud.google.com/secret-manager/pricing) | monthly-free | 6 active versions and 10,000 accesses/month | yes | `gcloud` | verified |
| `1password-cli` | [1Password CLI and Service Accounts](https://1password.com/pricing) | cheap-paid | Requires a paid 1Password account (see pricing) | ? | `op` | likely |
