pub async fn seed() -> bd_example_issues::IssueStore {
    let store = bd_example_issues::IssueStore::open(":memory:")
        .await
        .expect("SQLite issue store");
    store
        .import(include_str!("../../../../fixtures/issues.jsonl"))
        .await
        .expect("seed issue fixture");
    store
}
