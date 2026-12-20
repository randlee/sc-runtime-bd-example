# Moving the example to sc-runtime 0.7.0

The example was generated from the wave-4 template at [5aa6a99](https://github.com/randlee/sc-runtime/tree/5aa6a995c9f450d5b23fbf70599c48114286ec4f/template). The exact answers and source revision are in `generation.json`. This is the checkout proof described in the [0.7.0 release notes](https://github.com/randlee/sc-runtime/blob/5aa6a995c9f450d5b23fbf70599c48114286ec4f/docs/releases/0.7.0.md).

## Steps taken

1. Generated `bd-example` with SQLite, MCP, the web and Tauri desktop UI, and the MCP App View enabled. Cron was disabled. Generated Cargo and npm dependencies select 0.7.0 from the registries.
2. Added the pinned Beads JSON Schema and sanitized SQLite import fixture. The example's `just import` uses the same configured SQLite file as the daemon.
3. Replaced the widget operation registrations with `issue.list`, `issue.get`, `issue.ready`, `issue.search`, and `issue.comment.add`. Adapted the CLI command tree and request encoding to those operations. Attached the View to `issue.ready`.
4. Removed the generated widget-only storage crates and slots. Replaced the widget schema check with validation of the actual fixture against the pinned Beads schema, and verified SQLite snapshot and comment persistence across reopen.
5. Replaced the parity inputs with seeded issue reads. Adapted the View smoke test to read the ready list from a daemon backed by the fixture.
6. Ran the supported checkout proof on hosted CI. CI uses the pinned runtime checkout for its temporary Cargo patch and builds the npm UI SDK from that same source. The [first issue parity run](https://github.com/randlee/sc-runtime-bd-example/actions/runs/50674055463) passed HTTP, MCP, and desktop bridge parity. Setup then reached the obsolete WidgetForm and failed because the new API descriptions no longer contain its widget types.

## Remaining release evidence

The tagged 0.7.0 generation and registry-backed run follow publication. The hosted checkout run still needs the integrated issue UI and the complete example suite.

The release notes explain how to generate and test the combined widget fixture. They provide no procedure for replacing that example across the generated surfaces. Filed the missing procedure against the template as `run-phase-j.10.26`, with the TypeScript failure and the affected surfaces.
