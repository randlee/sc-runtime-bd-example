## MCP App View

The `issue.ready` tool advertises the embedded ready-issue View. The View calls
the same tools as the browser and desktop through `mcpClient`. It passes
`limit` and `cursor` to `issue.ready` and uses `next_cursor` to load another page.

Run `just build-view` before compiling the daemon after changing the View. The
View smoke test seeds an isolated temporary SQLite database and reads ready
issues through the iframe host and the daemon's real MCP route.
