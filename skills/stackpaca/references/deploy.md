# Deploy a new Cloudflare Worker

## Check locally

Inspect build instructions and dependencies before running trusted commands. Use an authorized directory and a fresh lowercase Worker name. A starter is optional.

| Artifact | Starter | Local check |
|---|---|---|
| Public static site | `stackpaca new web ./dist` | `stackpaca deploy ./dist --name example-site --local --json` |
| Public API | `stackpaca new api ./api` | `stackpaca deploy ./api/worker.mjs --name example-api --local --json` |
| Hourly UTC job | `stackpaca new pipeline ./job` | `stackpaca deploy ./job/worker.mjs --name example-job --schedule '0 * * * *' --local --json` |

Static sites need a dedicated public export containing `index.html`. Modules must be standalone with a default export handling `fetch` or `scheduled`. Build and bundle imports yourself. Inspect every file for credentials and private data. Local checks skip Wrangler, account checks, bindings and upload.

## Preview and publish

1. Check [access and inventory](setup.md) for Cloudflare. Confirm the account, remaining allowances and [Workers pricing](https://developers.cloudflare.com/workers/platform/pricing/). Include traffic, CPU, invocations and bound services. Stop if a hard budget remains unproven.
2. Remove `--local` for a Wrangler dry run and name check. Use `--account ACCOUNT_ID` to disambiguate. For modules, `--d1 OPERATION_ID` grants read-write access as `env.DB` to a verified D1 database in that account. The pipeline starter creates a table when bound.
3. Review `status=review`, account, name, exposure, schedule, bindings, digest, cost and cleanup. The preview lists up to 50 files and hashes all of them. Coordinate other deploys because the name check and upload are separate.
4. Save `deployment_id`. Only after explicit approval, repeat the exact preview command with `--approve TOKEN` using the returned `approve` value within ten minutes. Changed inputs or expiry require fresh review.

## Verify or recover

Use `stackpaca deploy --verify DEPLOYMENT_ID --json`. Reconcile an unknown version in Workers before retrying. Active status verifies traffic assignment only. With permission, test expected content or the API starter’s `/health`. For schedules confirm the trigger and a completed run. Check billing and retention.

Confirm ownership and get separate approval to remove the Worker and triggers in the dashboard. D1 persists independently. Follow [operations](operations.md) for its removal.
