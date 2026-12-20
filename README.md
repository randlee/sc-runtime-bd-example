# Beads issue browser

This sc-runtime example opens a local SQLite snapshot of Beads issues. It serves
the same five operations over HTTP, the CLI, and MCP. The browser and Tauri
desktop app show ready issues and their details. The MCP App View starts with
the ready list.

## Run the example

Run `just setup` to install the UI dependencies, generate the API descriptions,
and build the UI. Load the committed, sanitized snapshot before starting the app.

```sh
just import fixtures/issues.jsonl
just serve-web
```

The default endpoint is `http://127.0.0.1:3000`. Use `just desktop-dev` for the
native desktop app. An MCP client can connect to `/mcp` on the same endpoint.

With the daemon running, use the CLI to browse or update the local snapshot.

```sh
cargo run -p bd-example-cli -- issue ready --limit 10
cargo run -p bd-example-cli -- issue get --id run-phase-j.9.2
cargo run -p bd-example-cli -- issue search --text 'npm channel'
cargo run -p bd-example-cli -- issue comment add --issue-id run-phase-j.9.2 --author me --text 'Reviewed'
```

## Refresh from Beads

Run `bd export -o /path/to/issues.jsonl` in the Beads project you want to read.
Run `just import /path/to/issues.jsonl` from this example. Import replaces the
issue snapshot in the configured SQLite database and preserves comments made
locally. It accepts Beads JSONL and the v1 JSON envelope. Comments stay in the
example's database.

## Development

Issue operations are registered in `crates/daemon/src/ops.rs`; request and
response types are in `crates/issue-types`. After a contract change, use
`just api-bless` to regenerate the API descriptions and `just api-check` to
compare them with the code. The integration workflow runs the seeded surface
tests on a hosted runner.

`generation.json` records the template source and the answers used to generate
this app. `fixtures/SOURCE` records the issue export and redaction.
