use api_types::issues::{ISSUE_COMMENT_ADD, ISSUE_GET, ISSUE_LIST, ISSUE_READY, ISSUE_SEARCH};
use axum::{
    body::{Body, to_bytes},
    http::Request,
};
use bd_example_issues::IssueStore;
use sc_runtime::{Daemon, DaemonConfig, testing::DaemonFixture};
use serde_json::{Value, json};
use tower::ServiceExt;

#[tokio::test]
async fn every_route_response_matches_declared_schema() {
    let store = IssueStore::open(":memory:").await.expect("issue database");
    store
        .import(include_str!("../../../fixtures/issues.jsonl"))
        .await
        .expect("seed issue fixture");
    let built = daemon::ops::build(store.clone()).expect("operations");
    let router = daemon::routes::router(store, built.http);
    let (http, document) = router.clone().split_for_parts();
    let spec = serde_json::to_value(document).expect("OpenAPI JSON");
    let (described, _) = daemon::ops::describe().expect("API description");
    let described = serde_json::to_value(described).expect("API description JSON");
    assert_eq!(described["paths"], spec["paths"]);
    assert_eq!(described["components"], spec["components"]);
    let app = sc_transport::AppName::new(daemon::APP_NAME).expect("app name");
    let config = DaemonConfig::default();
    #[cfg(not(unix))]
    let config = DaemonConfig {
        endpoint_flag: Some("tcp:127.0.0.1:0".to_owned()),
        ..config
    };
    let fixture = DaemonFixture::start_with(
        Daemon::builder(&app, &config)
            .stores(|| async { Ok(()) })
            .routes(move |()| router),
        || async {},
    )
    .await
    .expect("runtime router");

    for (path, item) in spec["paths"].as_object().expect("paths") {
        let Some(operation) = item.get("post") else {
            continue;
        };
        let name = operation["operationId"].as_str().expect("operation name");
        let body = match name {
            name if name == ISSUE_LIST.as_str() => json!({"status": "closed", "limit": 3}),
            name if name == ISSUE_GET.as_str() => json!({"id": "run-phase-j.9.2"}),
            name if name == ISSUE_READY.as_str() => json!({"limit": 1}),
            name if name == ISSUE_SEARCH.as_str() => json!({"text": "npm channel"}),
            name if name == ISSUE_COMMENT_ADD.as_str() => {
                json!({"issue_id": "run-phase-j.9.2", "author": "user-1", "text": "Reviewed."})
            }
            other => panic!("no valid test input for {other}"),
        };

        let reference =
            &operation["responses"]["200"]["content"]["application/json"]["schema"]["$ref"];
        assert!(reference.is_string(), "{name} has no response schema");
        let schema = json!({
            "$schema": "https://json-schema.org/draft/2020-12/schema",
            "$ref": reference,
            "components": spec["components"]
        });
        let validator = jsonschema::validator_for(&schema).expect("compile route response schema");
        let request = Request::post(path)
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .expect("valid request");
        let response = http.clone().oneshot(request).await.expect("response");
        assert!(
            response.status().is_success(),
            "{name}: {}",
            response.status()
        );
        let bytes = to_bytes(response.into_body(), 1024 * 1024)
            .await
            .expect("response body");
        let value: Value = serde_json::from_slice(&bytes).expect("success envelope");
        assert_eq!(value["ok"], true, "{name}: {value}");
        validator
            .validate(&value)
            .unwrap_or_else(|error| panic!("{name} success: {error}"));

        let rejected: Value = fixture
            .client()
            .post(path, &Value::Bool(false))
            .await
            .expect("failure envelope");
        assert_eq!(rejected["ok"], false, "{name}: {rejected}");
        assert_eq!(
            rejected["error"]["code"],
            sc_command::CODE_INPUT_INVALID,
            "{name}"
        );
        validator
            .validate(&rejected)
            .unwrap_or_else(|error| panic!("{name} failure: {error}"));
    }
    fixture.shutdown().await.expect("fixture shutdown");
}
