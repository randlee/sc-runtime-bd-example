#![cfg(feature = "ui-desktop")]

use std::cell::Cell;

use sc_runtime::testing::DaemonFixture;
use sc_runtime_desktop::Bridge;
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
struct Case {
    op: String,
    input: Value,
}

#[tokio::test]
async fn desktop_bridge_preserves_http_envelopes() {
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
    let stores =
        daemon::composition::RuntimeStores::new(issue_store).expect("register fixture operations");
    let mut config = sc_runtime::DaemonConfig::default();
    config.endpoint_flag = Some("tcp:127.0.0.1:0".to_owned());
    let app = sc_transport::AppName::new(daemon::APP_NAME).expect("app name");
    let fixture = DaemonFixture::start_with(
        daemon::composition::wire(
            sc_runtime::Daemon::builder(&app, &config).stores(move || async move { Ok(stores) }),
        ),
        || async {},
    )
    .await
    .expect("start fixture daemon");
    let host_called = Cell::new(false);
    let bridge = Bridge::attach_or_host(fixture.endpoint().clone(), |_, _| {
        host_called.set(true);
        async { Err("unused".into()) }
    })
    .await
    .expect("attach to the fixture daemon");
    assert!(
        !host_called.get(),
        "desktop must attach to the existing daemon"
    );

    let cases: Vec<Case> = serde_json::from_str(include_str!("../../../ui/parity.json"))
        .expect("generated parity cases");
    assert!(!cases.is_empty(), "desktop parity must exercise operations");
    for case in cases {
        let input = case.input;
        let path = sc_command::op_path(&case.op).expect("valid parity operation name");
        let http: Value = fixture
            .client()
            .post(&path, &input)
            .await
            .expect("HTTP envelope");
        let desktop = bridge.call(&case.op, input).await;
        assert_eq!(desktop, http, "desktop {}", case.op);
    }
    bridge.shutdown().await.expect("close attached bridge");
    fixture.shutdown().await.expect("fixture shutdown");
}
