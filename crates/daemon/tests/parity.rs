use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

use tokio::io::AsyncReadExt;
use tokio::process::Command;

fn node() -> PathBuf {
    std::env::var_os("SC_UI_NODE")
        .map(PathBuf::from)
        .filter(|path| path.is_file())
        .expect("PARITY.NODE_MISSING SC_UI_NODE must name the node executable — install Node 22 and set SC_UI_NODE")
}

#[tokio::test]
async fn http_and_mcp_operation_envelopes_match() {
    let node = node();
    let ui = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ui");
    if !ui.join("node_modules/sc-runtime-ui").exists() {
        panic!(
            "PARITY.UI_NOT_INSTALLED ui/node_modules/sc-runtime-ui is missing — run just ui-install"
        );
    }
    let root = tempfile::tempdir().expect("fixture stores root");
    let issue_store = bd_example_issues::IssueStore::open(root.path().join("issues.sqlite"))
        .await
        .expect("open issue store");
    assert_eq!(
        issue_store
            .import(include_str!("../../../fixtures/issues.jsonl"))
            .await
            .expect("import fixture issues"),
        35
    );
    let runtime_stores =
        daemon::composition::RuntimeStores::new(issue_store).expect("register fixture operations");
    const { assert!(daemon::MCP_ENABLED, "parity requires MCP") };
    let mut config = sc_runtime::DaemonConfig::default();
    config.endpoint_flag = Some("tcp:127.0.0.1:0".to_owned());
    let app = sc_transport::AppName::new(daemon::APP_NAME).expect("app name");
    let daemon = sc_runtime::testing::DaemonFixture::start_with(
        daemon::composition::wire(
            sc_runtime::Daemon::builder(&app, &config)
                .stores(move || async move { Ok(runtime_stores) }),
        ),
        || async {},
    )
    .await
    .expect("start fixture daemon");
    let address = match daemon.endpoint() {
        sc_transport::Endpoint::Tcp(address) => address,
        _ => panic!("fixture endpoint must use TCP"),
    };
    let mut command = Command::new(&node);
    command
        .current_dir(&ui)
        .arg("test/parity.mjs")
        .arg(format!("http://{address}"))
        .env_clear()
        .env("PATH", node.parent().expect("node directory"))
        .env("SC_PARITY_MCP", "1")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let mut child = command.spawn().expect("run UI parity client");
    let mut stdout = child.stdout.take().expect("node stdout");
    let mut stderr = child.stderr.take().expect("node stderr");
    let stdout = tokio::spawn(async move {
        let mut bytes = Vec::new();
        stdout
            .read_to_end(&mut bytes)
            .await
            .expect("read node stdout");
        bytes
    });
    let stderr = tokio::spawn(async move {
        let mut bytes = Vec::new();
        stderr
            .read_to_end(&mut bytes)
            .await
            .expect("read node stderr");
        bytes
    });
    // Failure-only hang guard; readiness and completion are driven by child events.
    let status = tokio::time::timeout(Duration::from_secs(1800), child.wait()).await;
    if status.is_err()
        && let Err(error) = child.kill().await
    {
        eprintln!("failed to stop timed-out parity client: {error}");
    }
    let stdout = stdout.await.expect("stdout task");
    let stderr = stderr.await.expect("stderr task");
    let status = status
        .unwrap_or_else(|_| {
            panic!(
                "PARITY.NODE_TIMEOUT stdout: {} stderr: {}",
                String::from_utf8_lossy(&stdout),
                String::from_utf8_lossy(&stderr)
            )
        })
        .expect("wait for UI parity client");
    assert!(
        status.success(),
        "node parity failed: stdout: {}; stderr: {}",
        String::from_utf8_lossy(&stdout),
        String::from_utf8_lossy(&stderr)
    );
    let result: serde_json::Value = serde_json::from_slice(&stdout).expect("parity JSON");
    let http = result["http"].as_array().expect("HTTP results");
    let cases: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("../../../ui/parity.json")).expect("parity cases");
    assert_eq!(http.len(), cases.len());
    for (response, case) in http.iter().zip(&cases) {
        assert_eq!(
            response["ok"], case["expect_ok"],
            "case={case} response={response}"
        );
    }
    let mcp = result["mcp"].as_array().expect("MCP results");
    assert_eq!(http.len(), mcp.len());
    for ((http, mcp), case) in http.iter().zip(mcp).zip(&cases) {
        assert_eq!(http["ok"], mcp["ok"], "case={case} http={http} mcp={mcp}");
        if http["ok"] == true {
            assert_eq!(
                http["data"], mcp["data"],
                "case={case} http={http} mcp={mcp}"
            );
            if let Some(issue) = case.get("expect_issue") {
                assert_eq!(&http["data"]["issue"]["id"], issue, "case={case}");
            }
            if let Some(ids) = case.get("expect_ids") {
                let actual: Vec<_> = http["data"]["items"]
                    .as_array()
                    .expect("page items")
                    .iter()
                    .map(|item| item["id"].clone())
                    .collect();
                assert_eq!(&serde_json::Value::Array(actual), ids, "case={case}");
            }
            if let Some(cursor) = case.get("expect_cursor") {
                assert_eq!(&http["data"]["next_cursor"], cursor, "case={case}");
            }
        } else {
            for field in ["kind", "code"] {
                assert!(http["error"][field].is_string(), "case={case} http={http}");
                assert_eq!(
                    http["error"][field], mcp["error"][field],
                    "case={case} http={http} mcp={mcp}"
                );
            }
        }
    }
    daemon.shutdown().await.expect("fixture shutdown");
}
