# D1 and Neon operations

## Recover or verify

Read `get_operation` or `stackpaca operation get OPERATION_ID --json`. On timeout, failure or `unknown`, reconcile the receipt before retrying. Never repeat an uncertain write or adopt a same-name object.

Use `verify_workload` or `stackpaca verify OPERATION_ID --json` for a fresh listing in the recorded scope. Neon inventory covers organizations and projects. Verification checks branches in the recorded project. If the receipt lacks a resource ID or verification fails, stop and have the operator reconcile the records in the provider console.

Check `verified` and `status`. A verified deletion means absence. Only a verified present resource yields a `binding` for Wrangler D1 or Neon project and branch IDs. Check health, access, expiry and billing separately.

## Create

Check [access, inventory and usage](setup.md). Use `plan_resource` or a scoped CLI plan. These read-only previews last ten minutes and cannot guarantee a cost ceiling.

- Persistent empty D1 database on a Cloudflare account (32 hex digits) · `stackpaca plan --provider cloudflare-d1 --scope ACCOUNT_ID --name preview --json`. Optional `--jurisdiction eu` or `us`. D1 persists until removed.
- Schema-only Neon branch with read-write compute · `stackpaca plan --provider neon --scope PROJECT_ID --parent-branch BRANCH_ID --name preview --ttl-hours 4 --json`. Use a `br-` parent ID and a 1–72 hour TTL. Check compute cost and actual expiry.

## Remove

`get_operation` with `due=true` or `stackpaca cleanup --json` lists uncertain and expired receipts. `plan_teardown` or `stackpaca destroy OPERATION_ID --plan --json` prepares deletion of a verified owned resource. Require separate approval. Never delete a reused resource. Verify absence and check for retained data or charges.

## Apply a reviewed plan

Keep the exact JSON. Explain scope, exposure, cost and cleanup. Stop on a blocked decision, incomplete checks or an unresolved budget ceiling. After specific approval, use `stackpaca apply --plan change.json --approve REVIEWED_DIGEST --json` where authorized. MCP `apply_plan` requires the operator to preauthorize the digest in the server environment. Never set it yourself. Review again on drift or expiry. Verify the resulting operation by ID.

Raw `run_provider_cli` or `stackpaca ID -- ARGS` bypasses receipts. Use only when permitted and separately authorized for those exact arguments. Check documented syntax and output sensitivity first.
