use clap::Subcommand;
use serde_json::{Value, to_value};

use crate::{
    AddComment, GetIssue, ISSUE_COMMENT_ADD, ISSUE_GET, ISSUE_LIST, ISSUE_READY, ISSUE_SEARCH,
    IssueFilter, Paging, SearchIssues,
};

/// Arguments below the example CLI's `issue` command.
#[derive(Debug, Subcommand)]
pub enum IssueAction {
    /// List issues, with optional filters.
    List(IssueFilter),
    /// Show one issue, its dependencies, and its comments.
    Get(GetIssue),
    /// List open issues with no open blocker.
    Ready(Paging),
    /// Work with local issue comments.
    #[command(subcommand)]
    Comment(CommentAction),
    /// Search issue titles and descriptions.
    Search(SearchIssues),
}

#[derive(Debug, Subcommand)]
pub enum CommentAction {
    /// Add a comment to the example's local store.
    Add(AddComment),
}

impl IssueAction {
    /// Serializes the request to send through the generated CLI's normal transport.
    pub fn into_request(self) -> Result<(&'static str, Value), serde_json::Error> {
        let (name, body) = match self {
            Self::List(args) => (ISSUE_LIST, to_value(args)),
            Self::Get(args) => (ISSUE_GET, to_value(args)),
            Self::Ready(args) => (ISSUE_READY, to_value(args)),
            Self::Comment(CommentAction::Add(args)) => (ISSUE_COMMENT_ADD, to_value(args)),
            Self::Search(args) => (ISSUE_SEARCH, to_value(args)),
        };
        Ok((name, body?))
    }
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::*;
    use crate::{InvalidPageLimit, MAX_PAGE_SIZE};
    use std::error::Error as _;

    #[derive(Parser)]
    struct TestCli {
        #[command(subcommand)]
        issue: IssueAction,
    }

    #[test]
    fn flags_become_the_flat_issue_request() {
        let args = TestCli::try_parse_from([
            "issue",
            "list",
            "--limit",
            "7",
            "--cursor",
            "example-12",
            "--status",
            "open",
        ])
        .unwrap();
        let (name, body) = args.issue.into_request().unwrap();
        assert_eq!(name, ISSUE_LIST);
        assert_eq!(body["limit"], 7);
        assert_eq!(body["cursor"], "example-12");
        assert_eq!(body["status"], "open");
        assert!(body.get("paging").is_none());

        let too_many = (MAX_PAGE_SIZE + 1).to_string();
        let error = TestCli::try_parse_from(["issue", "ready", "--limit", &too_many])
            .err()
            .expect("the page limit is rejected");
        assert_eq!(
            error.source().unwrap().to_string(),
            InvalidPageLimit.to_string()
        );
    }

    #[test]
    fn comment_add_uses_the_local_write_operation() {
        let args = TestCli::try_parse_from([
            "issue",
            "comment",
            "add",
            "--issue-id",
            "example-3",
            "--author",
            "user-1",
            "--text",
            "Ready for review.",
        ])
        .unwrap();
        let (name, body) = args.issue.into_request().unwrap();
        assert_eq!(name, ISSUE_COMMENT_ADD);
        assert_eq!(
            body,
            serde_json::json!({
                "issue_id": "example-3",
                "author": "user-1",
                "text": "Ready for review."
            }),
        );
    }
}
