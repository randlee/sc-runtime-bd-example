//! Registers the issue operations once for the native HTTP and MCP routers.

use api_types::issues::{
    AddComment, GetIssue, ISSUE_COMMENT_ADD, ISSUE_GET, ISSUE_LIST, ISSUE_READY, ISSUE_SEARCH,
    IssueFilter, Paging, SearchIssues,
};
use bd_example_issues::{IssueStore, IssueStoreError};
use sc_command::{Built, ErrorKind, OpError, Ops, Surfaces};
use serde_json::{Value, json};

const fn surfaces() -> Surfaces {
    if crate::MCP_ENABLED {
        Surfaces::ALL
    } else {
        Surfaces::ALL.without_mcp()
    }
}

/// Registers live issue operations.
pub fn build(store: IssueStore) -> Result<Built<crate::Server>, OpError> {
    registrations(Some(store))
}

/// Describes issue routes and tools without opening the database.
pub fn describe() -> Result<(utoipa::openapi::OpenApi, Vec<Value>), OpError> {
    let built = registrations(None)?;
    let mut openapi = built.http.get_openapi().clone();
    openapi.merge(crate::routes::ready_openapi());
    let mut tools = built.tools.list_all();
    tools.sort_by(|left, right| left.name.cmp(&right.name));
    let tools = tools
        .into_iter()
        .map(|tool| {
            json!({
                "name": tool.name,
                "description": tool.description,
                "inputSchema": tool.input_schema,
            })
        })
        .collect();
    Ok((openapi, tools))
}

macro_rules! bind {
    ($store:expr, $handler:expr) => {{
        let store = $store.clone();
        move |request| {
            let store = store.clone();
            async move {
                let store = store.ok_or_else(|| {
                    OpError::from_code(
                        ErrorKind::Internal,
                        "OPS.BINDING_MISSING",
                        "the operation was built for API description only",
                    )
                })?;
                ($handler)(store, request).await.map_err(issue_error)
            }
        }
    }};
}

fn registrations(store: Option<IssueStore>) -> Result<Built<crate::Server>, OpError> {
    let mut ops = Ops::new();
    ops.add(
        ISSUE_LIST,
        surfaces(),
        bind!(store, async |store: IssueStore, request: IssueFilter| {
            store.list(request).await
        }),
    )
    .add(
        ISSUE_GET,
        surfaces(),
        bind!(store, async |store: IssueStore, request: GetIssue| {
            store.get(&request.id).await
        }),
    )
    .add(
        ISSUE_READY,
        surfaces(),
        bind!(store, async |store: IssueStore, request: Paging| {
            store.ready(request).await
        }),
    )
    .add(
        ISSUE_SEARCH,
        surfaces(),
        bind!(store, async |store: IssueStore, request: SearchIssues| {
            store.search(request).await
        }),
    )
    .add(
        ISSUE_COMMENT_ADD,
        surfaces(),
        bind!(store, async |store: IssueStore, request: AddComment| {
            store.add_comment(request).await
        }),
    );

    let built = ops.build()?;
    #[cfg(feature = "mcp-app")]
    let built = {
        let mut built = built;
        if let Some(route) = built
            .tools
            .map
            .get_mut(sc_command::tool_name(&ISSUE_READY).as_str())
        {
            route.attr.meta = Some(sc_command::mcp_app::tool_meta(&crate::view::view_uri()));
        }
        built
    };
    Ok(built)
}

pub(crate) fn issue_error(error: IssueStoreError) -> OpError {
    match error {
        IssueStoreError::InvalidLimit => api_types::input_error(&error.to_string()),
        IssueStoreError::NotFound(_) => {
            OpError::from_code(ErrorKind::NotFound, "ISSUE.NOT_FOUND", error.to_string())
        }
        _ => OpError::from_code(
            ErrorKind::Internal,
            "ISSUE.STORE_FAILED",
            "the local issue store could not complete the operation",
        ),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn descriptions_expose_the_five_issue_routes() {
        let (openapi, tools) = super::describe().unwrap();
        let paths: Vec<_> = openapi.paths.paths.keys().map(String::as_str).collect();
        assert_eq!(
            paths,
            [
                "/ops/issue.comment.add",
                "/ops/issue.get",
                "/ops/issue.list",
                "/ops/issue.ready",
                "/ops/issue.search",
                "/ready",
            ]
        );
        assert_eq!(tools.len(), if crate::MCP_ENABLED { 5 } else { 0 });
    }
}
