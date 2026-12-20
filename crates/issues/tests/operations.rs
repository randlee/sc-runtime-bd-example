use std::collections::BTreeSet;

use bd_example_issues::{
    AddComment, Issue, IssueFilter, IssueStore, IssueStoreError, Paging, SearchIssues,
};
use serde_json::{Value, json};

const STAMP: &str = "2026-12-10T00:00:00Z";
const FIXTURE: &str = include_str!("../../../fixtures/issues.jsonl");

fn issue(id: &str, status: &str, title: &str) -> Value {
    json!({
        "id": id, "title": title, "status": status, "priority": 2,
        "description": "Generated issue operation test", "created_at": STAMP, "updated_at": STAMP
    })
}

fn dependency(source: &str, target: &str, kind: &str) -> Value {
    json!({"issue_id": source, "depends_on_id": target, "type": kind, "created_at": STAMP})
}

#[tokio::test]
async fn paging_walks_every_record_once_and_accepts_both_export_shapes() {
    let app = IssueStore::open(":memory:").await.unwrap();
    let issues: Vec<_> = (0..13)
        .rev()
        .map(|number| issue(&format!("example-{number:02}"), "open", "Task"))
        .collect();
    let jsonl = issues
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(app.import(&jsonl).await.unwrap(), 13);
    let mut cursor = None;
    let mut visited = Vec::new();
    loop {
        let page = app
            .list(IssueFilter {
                paging: Paging {
                    limit: Some(3),
                    cursor,
                },
                ..IssueFilter::default()
            })
            .await
            .unwrap();
        visited.extend(page.items.into_iter().map(|item| item.id));
        let Some(next) = page.next_cursor else { break };
        cursor = Some(next);
    }
    let expected: Vec<_> = (0..13)
        .map(|number| format!("example-{number:02}"))
        .collect();
    assert_eq!(visited, expected);
    let envelope = json!({"schema_version": 1, "data": issues});
    assert_eq!(app.import(&envelope.to_string()).await.unwrap(), 13);
    assert!(matches!(
        app.ready(Paging {
            limit: Some(201),
            cursor: None
        })
        .await,
        Err(IssueStoreError::InvalidLimit(_))
    ));
}

#[tokio::test]
async fn filters_search_and_ready_use_local_issues_and_blocking_edges() {
    let app = IssueStore::open(":memory:").await.unwrap();
    let mut blocked = issue("blocked", "open", "Fix the API");
    blocked["dependencies"] = json!([dependency("blocked", "gate", "blocks")]);
    let mut ready = issue("ready", "open", "Check API output");
    ready["labels"] = json!(["runtime"]);
    ready["assignee"] = json!("user-1");
    ready["dependencies"] = json!([dependency("ready", "gate", "related")]);
    let gate = issue("gate", "in_progress", "Prepare schema");
    app.import(&json!({"schema_version":1,"data":[blocked,ready,gate]}).to_string())
        .await
        .unwrap();

    let list = app
        .list(IssueFilter {
            status: Some("open".into()),
            label: Some("runtime".into()),
            priority: Some(2),
            assignee: Some("user-1".into()),
            paging: Paging::default(),
        })
        .await
        .unwrap();
    assert_eq!(
        list.items
            .iter()
            .map(|item| item.id.as_str())
            .collect::<Vec<_>>(),
        ["ready"]
    );
    let ready = app.ready(Paging::default()).await.unwrap();
    assert_eq!(
        ready
            .items
            .iter()
            .map(|item| item.id.as_str())
            .collect::<Vec<_>>(),
        ["ready"]
    );
    let found = app
        .search(SearchIssues {
            text: "api".into(),
            paging: Paging::default(),
        })
        .await
        .unwrap();
    assert_eq!(
        found
            .items
            .iter()
            .map(|item| item.id.as_str())
            .collect::<Vec<_>>(),
        ["blocked", "ready"]
    );
    let details = app.get("gate").await.unwrap();
    assert_eq!(details.incoming_dependencies.len(), 2);
    assert_eq!(
        app.get("blocked").await.unwrap().issue.dependencies[0].depends_on_id,
        "gate"
    );
}

#[tokio::test]
async fn local_comments_are_preserved_when_the_snapshot_is_refreshed() {
    let app = IssueStore::open(":memory:").await.unwrap();
    let record = issue("local", "open", "Review notes").to_string();
    app.import(&record).await.unwrap();
    let comment = app
        .add_comment(AddComment {
            issue_id: "local".into(),
            author: "user-1".into(),
            text: "Keep this here.".into(),
        })
        .await
        .unwrap();
    assert!(matches!(
        app.import(&format!("{record}\n{record}")).await,
        Err(IssueStoreError::Database(_))
    ));
    assert_eq!(
        app.get("local").await.unwrap().issue.comments,
        std::slice::from_ref(&comment)
    );
    app.import("").await.unwrap();
    assert!(matches!(
        app.get("local").await,
        Err(IssueStoreError::NotFound(_))
    ));
    app.import(&record).await.unwrap();
    assert_eq!(app.get("local").await.unwrap().issue.comments, [comment]);
}

#[test]
fn schema_matches_fixture() {
    let schema: Value =
        serde_json::from_str(include_str!("../../../schema/beads-v1.4.0.json")).unwrap();
    let validator = jsonschema::options()
        .should_validate_formats(true)
        .build(&schema["types"]["issue"])
        .unwrap();
    let mut records = Vec::new();
    for line in FIXTURE.lines() {
        let row: Value = serde_json::from_str(line).unwrap();
        let issue: Issue = serde_json::from_value(row.clone()).unwrap();
        validator
            .validate(&row)
            .unwrap_or_else(|error| panic!("{}: {error}", issue.id));
        validator
            .validate(&serde_json::to_value(&issue).unwrap())
            .unwrap();
        records.push(issue);
    }
    let ids: BTreeSet<_> = records.iter().map(|issue| issue.id.as_str()).collect();
    assert_eq!(ids.len(), records.len());
    assert!(records.len() <= 300);
    assert!(
        records
            .iter()
            .any(|issue| issue.status.as_deref() == Some("open"))
    );
    assert!(
        records
            .iter()
            .any(|issue| issue.status.as_deref() == Some("closed"))
    );
    assert!(records.iter().any(|issue| !issue.dependencies.is_empty()));
    assert!(records.iter().any(|issue| !issue.comments.is_empty()));
    for issue in &records {
        for edge in &issue.dependencies {
            assert_eq!(edge.issue_id, issue.id);
            assert!(ids.contains(edge.depends_on_id.as_str()));
        }
    }
}

#[test]
fn fixture_has_no_email() {
    for line in FIXTURE.lines() {
        let issue: Issue = serde_json::from_str(line).unwrap();
        let people = [
            issue.owner.as_deref(),
            issue.created_by.as_deref(),
            issue.assignee.as_deref(),
        ]
        .into_iter()
        .flatten()
        .chain(
            issue
                .dependencies
                .iter()
                .filter_map(|edge| edge.created_by.as_deref()),
        )
        .chain(issue.comments.iter().map(|comment| comment.author.as_str()));
        for person in people {
            let number = person.strip_prefix("user-").unwrap_or_default();
            assert!(
                !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit()),
                "{} has an unsanitized identity",
                issue.id
            );
        }
    }
}

#[tokio::test]
async fn issue_list_pages_through_the_real_fixture() {
    let app = IssueStore::open(":memory:").await.unwrap();
    assert_eq!(app.import(FIXTURE).await.unwrap(), FIXTURE.lines().count());
    let mut expected: Vec<_> = FIXTURE
        .lines()
        .map(|line| serde_json::from_str::<Issue>(line).unwrap().id)
        .collect();
    expected.sort();
    let mut visited = Vec::new();
    let mut cursor = None;
    loop {
        let page = app
            .list(IssueFilter {
                paging: Paging {
                    limit: Some(7),
                    cursor,
                },
                ..IssueFilter::default()
            })
            .await
            .unwrap();
        visited.extend(page.items.into_iter().map(|item| item.id));
        let Some(next) = page.next_cursor else { break };
        assert!(visited.len() < expected.len());
        cursor = Some(next);
    }
    assert_eq!(visited, expected);
}
