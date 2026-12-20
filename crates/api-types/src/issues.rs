//! Shared issue requests, responses, and operation names.

use sc_command::OpName;

pub use bd_example_issue_types::{
    AddComment, Comment, Dependency, GetIssue, Issue, IssueDetail, IssueFilter, IssuePage,
    IssueSummary, Paging, SearchIssues,
};

#[cfg(feature = "cli")]
pub use bd_example_issue_types::IssueAction;

pub const ISSUE_LIST: OpName = OpName::new(bd_example_issue_types::ISSUE_LIST).unwrap();
pub const ISSUE_GET: OpName = OpName::new(bd_example_issue_types::ISSUE_GET).unwrap();
pub const ISSUE_READY: OpName = OpName::new(bd_example_issue_types::ISSUE_READY).unwrap();
pub const ISSUE_SEARCH: OpName = OpName::new(bd_example_issue_types::ISSUE_SEARCH).unwrap();
pub const ISSUE_COMMENT_ADD: OpName =
    OpName::new(bd_example_issue_types::ISSUE_COMMENT_ADD).unwrap();
