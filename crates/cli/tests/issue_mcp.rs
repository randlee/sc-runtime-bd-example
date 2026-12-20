//! REST, MCP, and CLI against one fixture. This file is omitted when mcp is off.

use cli::APP_NAME;
use sc_runtime::testing::DaemonFixture;
use sc_runtime::{Daemon, DaemonConfig};
use sc_transport::AppName;
use serde_json::{Value, json};

#[tokio::test]
async fn issue_reads_and_errors_match_across_http_mcp_and_cli() {
    let app = AppName::new(daemon::APP_NAME).expect("app");
    let state =
        daemon::composition::RuntimeStores::new(issues::seed().await).expect("registered issues");
    let fixture = DaemonFixture::start_with(
        daemon::composition::wire(
            Daemon::builder(&app, &fixture_config()).stores(move || async { Ok(state) }),
        ),
        || async {},
    )
    .await
    .expect("running fixture");
    let endpoint = fixture.endpoint_str();

    for id in ["run-phase-j.9.2", "missing-issue-id"] {
        let input = json!({"id": id});
        let http = rest(&fixture, "/ops/issue.get", input.clone()).await;
        let mcp = mcp_call(&fixture, "issue_get", input).await;
        let cli = cli_json(&endpoint, &["issue", "get", "--id", id].map(String::from)).await;
        assert_eq!(http, cli);
        assert_eq!(http["ok"], mcp["ok"]);
        if id == "run-phase-j.9.2" {
            assert_eq!(http["ok"], true);
            assert_eq!(http["data"]["issue"]["id"], id);
            assert_eq!(http["data"], mcp["data"]);
        } else {
            assert_eq!(http["ok"], false);
            assert_eq!(http["error"]["code"], "ISSUE.NOT_FOUND");
            assert_eq!(http["error"]["kind"], mcp["error"]["kind"]);
            assert_eq!(http["error"]["code"], mcp["error"]["code"]);
        }
    }
    let mut tools = tool_names(&fixture).await;
    tools.sort();
    assert_eq!(
        tools,
        [
            "issue_comment_add",
            "issue_get",
            "issue_list",
            "issue_ready",
            "issue_search"
        ]
    );
    fixture.shutdown().await.expect("shutdown");
}

fn fixture_config() -> DaemonConfig {
    #[cfg(unix)]
    {
        DaemonConfig::default()
    }
    #[cfg(not(unix))]
    {
        let mut config = DaemonConfig::default();
        // Port 0 binds an ephemeral port. The fixture reads the bound address
        // from the listener after `sc-transport` accepts the socket.
        config.endpoint_flag = Some("tcp:127.0.0.1:0".to_owned());
        config
    }
}

#[path = "support/issues.rs"]
mod issues;

async fn rest(fixture: &DaemonFixture, path: &str, body: Value) -> Value {
    fixture.client().post(path, &body).await.expect("rest")
}

async fn cli_json(endpoint: &str, tail: &[String]) -> Value {
    let mut args = vec!["--json".into(), "--endpoint".into(), endpoint.to_owned()];
    args.extend(tail.iter().cloned());
    match cli::parse(&args) {
        Ok(cli::Command::Op(operation)) => {
            let (_code, text) = cli::execute(operation).await;
            serde_json::from_str(&text).expect("cli json")
        }
        Ok(cli::Command::DaemonStart { .. }) => panic!("expected a report-only operation"),
        Err(error) => serde_json::to_value(error.input_envelope().expect("input failure envelope"))
            .expect("serialize input failure"),
    }
}

async fn tool_names(fixture: &DaemonFixture) -> Vec<String> {
    let body = mcp_rpc(
        fixture,
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/list",
            "params": {}
        }),
    )
    .await;
    body["result"]["tools"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|tool| tool.get("name").and_then(Value::as_str))
        .map(str::to_owned)
        .collect()
}

async fn mcp_call(fixture: &DaemonFixture, name: &str, arguments: Value) -> Value {
    let body = mcp_rpc(
        fixture,
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": { "name": name, "arguments": arguments }
        }),
    )
    .await;
    find_envelope(&body).cloned().expect("envelope")
}

async fn mcp_rpc(fixture: &DaemonFixture, payload: Value) -> Value {
    let endpoint = fixture.endpoint();
    let mut builder = reqwest::Client::builder();
    let url = match endpoint {
        sc_transport::Endpoint::Tcp(addr) => format!("http://{addr}/mcp"),
        sc_transport::Endpoint::Uds(path) => {
            #[cfg(unix)]
            {
                builder = builder.unix_socket(path.clone());
            }
            #[cfg(not(unix))]
            let _ = path;
            "http://localhost/mcp".to_owned()
        }
        _ => "http://localhost/mcp".to_owned(),
    };
    let http = builder.build().expect("client");
    let response = http
        .post(url)
        .header("accept", "application/json, text/event-stream")
        .header("content-type", "application/json")
        .json(&payload)
        .send()
        .await
        .expect("mcp");
    assert!(response.status().is_success(), "{}", response.status());
    response.json().await.expect("mcp json")
}

fn find_envelope(value: &Value) -> Option<&Value> {
    let looks_like_envelope = value.get("version").is_some()
        && value.get("ok").is_some()
        && value.get("data").is_some()
        && value.get("error").is_some();
    if looks_like_envelope {
        return Some(value);
    }
    match value {
        Value::Object(map) => map.values().find_map(find_envelope),
        Value::Array(items) => items.iter().find_map(find_envelope),
        _ => None,
    }
}
