//! Issue operation names and their shared request and response bodies.

use serde::{Deserialize, Serialize};

mod paging;
pub use paging::{InvalidPageLimit, validate_page_limit};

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
    /// Stable identifier from the Beads export.
    pub id: String,
    /// Short issue title.
    pub title: String,
    /// Numeric priority from Beads.
    pub priority: i32,
    /// Creation timestamp.
    pub created_at: String,
    /// Last update timestamp.
    pub updated_at: String,
    /// Detailed issue text, when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Current issue status, when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Beads issue type, when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issue_type: Option<String>,
    /// Current assignee, when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assignee: Option<String>,
    /// Issue owner, when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// Identity that created the issue, when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by: Option<String>,
    /// Labels attached to the issue.
    #[serde(default)]
    pub labels: Vec<String>,
    /// Dependencies declared by this issue.
    #[serde(default)]
    pub dependencies: Vec<Dependency>,
    /// Imported and locally added comments.
    #[serde(default)]
    pub comments: Vec<Comment>,
}

/// Directed relationship between two issues.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema, utoipa::ToSchema))]
pub struct Dependency {
    /// Dependency identifier, when supplied by the export.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Issue that declares the dependency.
    pub issue_id: String,
    /// Issue on the other end of the dependency.
    pub depends_on_id: String,
    /// Beads dependency type.
    #[serde(rename = "type")]
    pub kind: String,
    /// Timestamp when the dependency was recorded.
    pub created_at: String,
    /// Identity that added the dependency, when available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by: Option<String>,
    /// Opaque dependency metadata from Beads, when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<String>,
    /// Beads thread identifier, when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thread_id: Option<String>,
}

/// Comment attached to an issue.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema, utoipa::ToSchema))]
pub struct Comment {
    /// Stable identifier of the comment.
    pub id: String,
    /// Identifier of the issue being discussed.
    pub issue_id: String,
    /// Identity credited for the comment.
    pub author: String,
    /// Comment text.
    pub text: String,
    /// Timestamp when the comment was added.
    pub created_at: String,
}

/// Issue entry returned in a list or search result.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema, utoipa::ToSchema))]
pub struct IssueSummary {
    /// Stable identifier from the Beads export.
    pub id: String,
    /// Short issue title.
    pub title: String,
    /// Numeric priority from Beads.
    pub priority: i32,
    /// Current status, or null when the export omits it.
    pub status: Option<String>,
    /// Current assignee, or null when unassigned.
    pub assignee: Option<String>,
    /// Labels attached to the issue.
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

/// Issue with dependency details and local comments.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema, utoipa::ToSchema))]
pub struct IssueDetail {
    /// The issue, its outgoing dependencies, and its comments.
    pub issue: Issue,
    /// Dependencies declared by other issues that reference this issue.
    pub incoming_dependencies: Vec<Dependency>,
}

/// Body of `issue.get`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema, utoipa::ToSchema))]
#[cfg_attr(feature = "cli", derive(clap::Args))]
pub struct GetIssue {
    /// Identifier of the issue to retrieve.
    #[cfg_attr(feature = "cli", arg(long, verbatim_doc_comment))]
    pub id: String,
}

/// List open issues with no open blocking dependency.
#[derive(Debug, Default, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema, utoipa::ToSchema))]
#[cfg_attr(feature = "cli", derive(clap::Args))]
pub struct Paging {
    /// Maximum number of issues in this page. Defaults to 50.
    #[cfg_attr(feature = "cli", arg(long, value_parser = paging::parse_page_limit))]
    #[cfg_attr(feature = "schema", schemars(range(min = 1, max = MAX_PAGE_SIZE)))]
    #[cfg_attr(feature = "schema", schema(minimum = 1, maximum = 200))]
    pub limit: Option<u16>,
    /// Cursor returned by the preceding page.
    #[cfg_attr(feature = "cli", arg(long))]
    pub cursor: Option<String>,
}

/// List issues with optional filters and a page cursor.
#[derive(Debug, Default, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema, utoipa::ToSchema))]
#[cfg_attr(feature = "cli", derive(clap::Args))]
pub struct IssueFilter {
    /// Match this issue status exactly.
    #[cfg_attr(feature = "cli", arg(long))]
    pub status: Option<String>,
    /// Match issues carrying this label.
    #[cfg_attr(feature = "cli", arg(long))]
    pub label: Option<String>,
    /// Match this numeric priority.
    #[cfg_attr(feature = "cli", arg(long))]
    pub priority: Option<i32>,
    /// Match this assignee identity.
    #[cfg_attr(feature = "cli", arg(long))]
    pub assignee: Option<String>,
    /// Page size and cursor for the issue list.
    #[serde(flatten)]
    #[cfg_attr(feature = "cli", command(flatten))]
    pub paging: Paging,
}

/// Search issue titles and descriptions and return a page.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema, utoipa::ToSchema))]
#[cfg_attr(feature = "cli", derive(clap::Args))]
pub struct SearchIssues {
    /// Text to find in the issue title or description.
    #[cfg_attr(feature = "cli", arg(long))]
    pub text: String,
    /// Page size and cursor for search results.
    #[serde(flatten)]
    #[cfg_attr(feature = "cli", command(flatten))]
    pub paging: Paging,
}

/// One page of issues ordered by their identifier.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema, utoipa::ToSchema))]
pub struct IssuePage {
    /// Issues on this page in identifier order.
    pub items: Vec<IssueSummary>,
    /// Pass this cursor to get the next page. Null marks the last page.
    pub next_cursor: Option<String>,
}

/// Add a comment to the example's local issue store.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema, utoipa::ToSchema))]
#[cfg_attr(feature = "cli", derive(clap::Args))]
pub struct AddComment {
    /// Identifier of the issue to comment on.
    #[cfg_attr(feature = "cli", arg(long))]
    pub issue_id: String,
    /// Identity to attribute the local comment to.
    #[cfg_attr(feature = "cli", arg(long))]
    pub author: String,
    /// Comment text to store locally.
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
