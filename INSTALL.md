# Install Stackpaca for your coding agent

These instructions are for the agent handling a local installation. The user can paste the [setup prompt](https://github.com/aphoristicartist/stackpaca#get-started) into a project.

1. Identify the current host. Use `codex` for Codex or `claude` for Claude Code. Install only for the requested host. Check that its CLI is on PATH and that Git, Rust and Cargo are available. Explain any missing prerequisite and ask before installing additional software.
2. Check for an existing `stackpaca --version`. If the matching binary is already installed, skip the build. Otherwise install the Rust binary from the public repository. Use the user's normal Cargo install location and ensure its bin directory is on the host's PATH.

   ```sh
   cargo install --git https://github.com/aphoristicartist/stackpaca.git --locked stackpaca
   ```

3. Preview setup. Below, replace `codex` with `claude` when running in Claude Code.

   ```sh
   stackpaca init --host codex --dry-run --json
   ```

   Check the target directory and registration. Setup adds the skill and a local read-only MCP server to that user profile across projects. Preserve conflicting entries and edited files. For a host without the CLI, use `--no-mcp` on both setup commands and report that only the skill is installed.

4. Apply the requested setup and verify it. The second preview should report `current` for the installed integrations. A skill-only setup reports `skipped` for MCP.

   ```sh
   stackpaca init --host codex --json
   stackpaca init --host codex --dry-run --json
   stackpaca guide --json
   stackpaca start web postgres auth storage --no-card --json
   ```

5. Confirm the skill, registration and offline comparison separately. Explain any incomplete step. Have the user start a fresh session to load the integration. In that session, call `get_guide` for the index and `start_goal` for an offline plan to verify the host connection. Use `$stackpaca` in Codex or `/stackpaca` in Claude Code.

Stop after local setup. Leave provider logins, account checks, remote tools and deployments for a separate request. No Stackpaca account or additional model API key is needed.

[Build from a checkout, update an older install or inspect permissions](https://github.com/aphoristicartist/stackpaca/blob/main/CLI.md#install-once)
