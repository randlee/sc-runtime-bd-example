//! Issue operation names and their shared request and response bodies.

use serde::{Deserialize, Serialize};

#[cfg(feature = "cli")]
mod cli;

#[cfg(feature = "cli")]
pub use cli::{CommentAction, IssueAction};

pub const ISSUE_LIST: &str = "issue.list";
pub const ISSUE_GET: &str = "issue.get";
pub const ISSUE_READY: &str = "issue.ready";
pub const ISSUE_COMMENT_ADD: &str = "issue.comment.add";
pub const ISSUE_SEARCH: &str = "issue.search";

pub const DEFAULT_PAGE_SIZE: u16 = 50;
pub const MAX_PAGE_SIZE: u16 = 200;

/// The fields used by the app from a beads v1.4.0 issue record.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema, utoipa::ToSchema))]
pub struct Issue {
    pub id: String,
    pub title: String,
    pub priority: i32,
    pub created_at: String,
    pub updated_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issue_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assignee: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by: Option<String>,
    #[serde(default)]
    pub labels: Vec<String>,
    #[serde(default)]
    pub dependencies: Vec<Dependency>,
    #[serde(default)]
    pub comments: Vec<Comment>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema, utoipa::ToSchema))]
pub struct Dependency {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub issue_id: String,
    pub depends_on_id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub created_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thread_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema, utoipa::ToSchema))]
pub struct Comment {
    pub id: String,
    pub issue_id: String,
    pub author: String,
    pub text: String,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema, utoipa::ToSchema))]
pub struct IssueSummary {
    pub id: String,
    pub title: String,
    pub priority: i32,
    pub status: Option<String>,
    pub assignee: Option<String>,
    pub labels: Vec<String>,
}

impl From<Issue> for IssueSummary {
    fn from(issue: Issue) -> Self {
        Self {
            id: issue.id,
            title: issue.title,
            priority: issue.priority,
            status: issue.status,
            assignee: issue.assignee,
            labels: issue.labels,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema, utoipa::ToSchema))]
pub struct IssueDetail {
    pub issue: Issue,
    pub incoming_dependencies: Vec<Dependency>,
}

/// Body of `issue.get`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema, utoipa::ToSchema))]
#[cfg_attr(feature = "cli", derive(clap::Args))]
pub struct GetIssue {
    /// Identifier of the issue to retrieve.
    #[cfg_attr(feature = "cli", arg(long))]
    pub id: String,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema, utoipa::ToSchema))]
#[cfg_attr(feature = "cli", derive(clap::Args))]
pub struct Paging {
    /// Maximum number of issues in this page. Defaults to 50.
    #[cfg_attr(feature = "cli", arg(long, value_parser = clap::value_parser!(u16).range(1..=i64::from(MAX_PAGE_SIZE))))]
    #[cfg_attr(feature = "schema", schemars(range(min = 1, max = MAX_PAGE_SIZE)))]
    #[cfg_attr(feature = "schema", schema(minimum = 1, maximum = 200))]
    pub limit: Option<u16>,
    /// Cursor returned by the preceding page.
    #[cfg_attr(feature = "cli", arg(long))]
    pub cursor: Option<String>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema, utoipa::ToSchema))]
#[cfg_attr(feature = "cli", derive(clap::Args))]
pub struct IssueFilter {
    #[cfg_attr(feature = "cli", arg(long))]
    pub status: Option<String>,
    #[cfg_attr(feature = "cli", arg(long))]
    pub label: Option<String>,
    #[cfg_attr(feature = "cli", arg(long))]
    pub priority: Option<i32>,
    #[cfg_attr(feature = "cli", arg(long))]
    pub assignee: Option<String>,
    #[serde(flatten)]
    #[cfg_attr(feature = "cli", command(flatten))]
    pub paging: Paging,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema, utoipa::ToSchema))]
#[cfg_attr(feature = "cli", derive(clap::Args))]
pub struct SearchIssues {
    #[cfg_attr(feature = "cli", arg(long))]
    pub text: String,
    #[serde(flatten)]
    #[cfg_attr(feature = "cli", command(flatten))]
    pub paging: Paging,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema, utoipa::ToSchema))]
pub struct IssuePage {
    pub items: Vec<IssueSummary>,
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema, utoipa::ToSchema))]
#[cfg_attr(feature = "cli", derive(clap::Args))]
pub struct AddComment {
    #[cfg_attr(feature = "cli", arg(long))]
    pub issue_id: String,
    #[cfg_attr(feature = "cli", arg(long))]
    pub author: String,
    #[cfg_attr(feature = "cli", arg(long))]
    pub text: String,
}

#[cfg(all(test, feature = "schema"))]
mod schema_tests {
    use super::*;
    use utoipa::PartialSchema;

    #[test]
    fn both_schema_formats_expose_the_paging_bound() {
        let openapi = serde_json::to_value(Paging::schema()).unwrap();
        let shape = serde_json::to_value(schemars::schema_for!(Paging)).unwrap();
        for limit in [
            &openapi["properties"]["limit"],
            &shape["properties"]["limit"],
        ] {
            assert_eq!(limit["minimum"].as_f64(), Some(1.0));
            assert_eq!(limit["maximum"].as_f64(), Some(f64::from(MAX_PAGE_SIZE)));
        }
    }
}
