use std::path::Path;

use bd_example_issue_types::{DEFAULT_PAGE_SIZE, MAX_PAGE_SIZE};
use serde::Deserialize;
use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};

use crate::{
    AddComment, Comment, Dependency, Issue, IssueDetail, IssueFilter, IssuePage, Paging,
    SearchIssues,
};

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS issues (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    description TEXT NOT NULL,
    status TEXT,
    priority INTEGER NOT NULL,
    assignee TEXT,
    record TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS labels (
    issue_id TEXT NOT NULL REFERENCES issues(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    PRIMARY KEY (issue_id, name)
);
CREATE TABLE IF NOT EXISTS dependencies (
    issue_id TEXT NOT NULL,
    depends_on_id TEXT NOT NULL,
    kind TEXT NOT NULL,
    record TEXT NOT NULL,
    PRIMARY KEY (issue_id, depends_on_id, kind)
);
CREATE INDEX IF NOT EXISTS dependencies_incoming ON dependencies(depends_on_id);
CREATE TABLE IF NOT EXISTS local_comments (
    sequence INTEGER PRIMARY KEY,
    id TEXT NOT NULL UNIQUE DEFAULT ('local-' || lower(hex(randomblob(16)))),
    issue_id TEXT NOT NULL,
    author TEXT NOT NULL,
    text TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);
CREATE INDEX IF NOT EXISTS local_comments_by_issue ON local_comments(issue_id, sequence);
";

#[derive(Debug, thiserror::Error)]
pub enum IssueStoreError {
    #[error("issue storage failed")]
    Database(#[from] sqlx::Error),
    #[error("invalid issue JSON")]
    Json(#[from] serde_json::Error),
    #[error("unsupported beads export schema version {0}")]
    ExportVersion(u32),
    #[error("page limit must be between 1 and {MAX_PAGE_SIZE}")]
    InvalidLimit,
    #[error("issue {0} was not found")]
    NotFound(String),
}

#[derive(Debug, Clone)]
pub struct IssueStore {
    pool: SqlitePool,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum ExportRecord {
    Envelope {
        schema_version: u32,
        data: Vec<Issue>,
    },
    Issue(Box<Issue>),
}

impl IssueStore {
    pub async fn open(path: impl AsRef<Path>) -> Result<Self, IssueStoreError> {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(
                SqliteConnectOptions::new()
                    .filename(path)
                    .create_if_missing(true),
            )
            .await?;
        sqlx::raw_sql(SCHEMA).execute(&pool).await?;
        Ok(Self { pool })
    }

    /// Checks that the issue table can be read, including when it is empty.
    pub async fn check_ready(&self) -> Result<(), IssueStoreError> {
        sqlx::query_scalar::<_, String>("SELECT id FROM issues LIMIT 1")
            .fetch_optional(&self.pool)
            .await?;
        Ok(())
    }

    /// Replaces the imported snapshot atomically. Local comments survive refreshes.
    pub async fn import(&self, export: &str) -> Result<usize, IssueStoreError> {
        let mut issues = Vec::new();
        for record in serde_json::Deserializer::from_str(export).into_iter::<ExportRecord>() {
            match record? {
                ExportRecord::Envelope {
                    schema_version: 1,
                    data,
                } => issues.extend(data),
                ExportRecord::Envelope { schema_version, .. } => {
                    return Err(IssueStoreError::ExportVersion(schema_version));
                }
                ExportRecord::Issue(issue) => issues.push(*issue),
            }
        }
        let mut transaction = self.pool.begin().await?;
        sqlx::query("DELETE FROM dependencies")
            .execute(&mut *transaction)
            .await?;
        sqlx::query("DELETE FROM issues")
            .execute(&mut *transaction)
            .await?;
        for issue in &issues {
            sqlx::query("INSERT INTO issues VALUES (?, ?, ?, ?, ?, ?, ?)")
                .bind(&issue.id)
                .bind(&issue.title)
                .bind(issue.description.as_deref().unwrap_or_default())
                .bind(&issue.status)
                .bind(issue.priority)
                .bind(&issue.assignee)
                .bind(serde_json::to_string(issue)?)
                .execute(&mut *transaction)
                .await?;
            for label in &issue.labels {
                sqlx::query("INSERT OR IGNORE INTO labels VALUES (?, ?)")
                    .bind(&issue.id)
                    .bind(label)
                    .execute(&mut *transaction)
                    .await?;
            }
            for relation in &issue.dependencies {
                sqlx::query("INSERT OR IGNORE INTO dependencies VALUES (?, ?, ?, ?)")
                    .bind(&relation.issue_id)
                    .bind(&relation.depends_on_id)
                    .bind(&relation.kind)
                    .bind(serde_json::to_string(relation)?)
                    .execute(&mut *transaction)
                    .await?;
            }
        }
        transaction.commit().await?;
        Ok(issues.len())
    }

    pub async fn list(&self, filter: IssueFilter) -> Result<IssuePage, IssueStoreError> {
        self.page(filter, None, false).await
    }

    pub async fn ready(&self, paging: Paging) -> Result<IssuePage, IssueStoreError> {
        self.page(
            IssueFilter {
                paging,
                ..IssueFilter::default()
            },
            None,
            true,
        )
        .await
    }

    pub async fn search(&self, query: SearchIssues) -> Result<IssuePage, IssueStoreError> {
        self.page(
            IssueFilter {
                paging: query.paging,
                ..IssueFilter::default()
            },
            Some(&query.text),
            false,
        )
        .await
    }

    async fn page(
        &self,
        filter: IssueFilter,
        search: Option<&str>,
        ready: bool,
    ) -> Result<IssuePage, IssueStoreError> {
        let limit = filter.paging.limit.unwrap_or(DEFAULT_PAGE_SIZE);
        if !(1..=MAX_PAGE_SIZE).contains(&limit) {
            return Err(IssueStoreError::InvalidLimit);
        }
        let records: Vec<String> = sqlx::query_scalar(
            "SELECT i.record FROM issues i
             WHERE (?1 IS NULL OR i.id > ?1)
                 AND (?2 IS NULL OR i.status = ?2)
                 AND (?3 IS NULL OR i.priority = ?3)
                 AND (?4 IS NULL OR i.assignee = ?4)
                 AND (?5 IS NULL OR EXISTS (
                     SELECT 1 FROM labels l WHERE l.issue_id = i.id AND l.name = ?5
                 ))
                 AND (?6 IS NULL OR instr(lower(i.title), lower(?6)) > 0
                     OR instr(lower(i.description), lower(?6)) > 0)
                 AND (NOT ?7 OR (i.status = 'open' AND NOT EXISTS (
                     SELECT 1 FROM dependencies d
                     LEFT JOIN issues blocker ON blocker.id = d.depends_on_id
                     WHERE d.issue_id = i.id
                         AND d.kind IN ('blocks', 'conditional-blocks', 'waits-for')
                         AND blocker.status IS NOT 'closed'
                 )))
             ORDER BY i.id LIMIT ?8",
        )
        .bind(filter.paging.cursor)
        .bind(filter.status)
        .bind(filter.priority)
        .bind(filter.assignee)
        .bind(filter.label)
        .bind(search)
        .bind(ready)
        .bind(i64::from(limit) + 1)
        .fetch_all(&self.pool)
        .await?;
        let limit = usize::from(limit);
        let items = records
            .iter()
            .take(limit)
            .map(|record| serde_json::from_str::<Issue>(record).map(Into::into))
            .collect::<Result<Vec<crate::IssueSummary>, _>>()?;
        let next_cursor = (records.len() > limit)
            .then(|| items.last().map(|issue| issue.id.clone()))
            .flatten();
        Ok(IssuePage { items, next_cursor })
    }

    pub async fn get(&self, id: &str) -> Result<IssueDetail, IssueStoreError> {
        let mut transaction = self.pool.begin().await?;
        let record: String = sqlx::query_scalar("SELECT record FROM issues WHERE id = ?")
            .bind(id)
            .fetch_optional(&mut *transaction)
            .await?
            .ok_or_else(|| IssueStoreError::NotFound(id.to_owned()))?;
        let mut issue: Issue = serde_json::from_str(&record)?;
        let incoming: Vec<String> = sqlx::query_scalar(
            "SELECT record FROM dependencies WHERE depends_on_id = ? ORDER BY issue_id, kind",
        )
        .bind(id)
        .fetch_all(&mut *transaction)
        .await?;
        let incoming_dependencies = incoming
            .iter()
            .map(|record| serde_json::from_str::<Dependency>(record))
            .collect::<Result<_, _>>()?;
        let comments: Vec<(String, String, String, String)> = sqlx::query_as(
            "SELECT id, author, text, created_at FROM local_comments
             WHERE issue_id = ? ORDER BY sequence",
        )
        .bind(id)
        .fetch_all(&mut *transaction)
        .await?;
        issue
            .comments
            .extend(
                comments
                    .into_iter()
                    .map(|(key, author, text, created_at)| Comment {
                        id: key,
                        issue_id: id.to_owned(),
                        author,
                        text,
                        created_at,
                    }),
            );
        transaction.commit().await?;
        Ok(IssueDetail {
            issue,
            incoming_dependencies,
        })
    }

    pub async fn add_comment(&self, comment: AddComment) -> Result<Comment, IssueStoreError> {
        let row: Option<(String, String)> = sqlx::query_as(
            "INSERT INTO local_comments (issue_id, author, text)
             SELECT id, ?, ? FROM issues WHERE id = ?
             RETURNING id, created_at",
        )
        .bind(&comment.author)
        .bind(&comment.text)
        .bind(&comment.issue_id)
        .fetch_optional(&self.pool)
        .await?;
        let (id, created_at) =
            row.ok_or_else(|| IssueStoreError::NotFound(comment.issue_id.clone()))?;
        Ok(Comment {
            id,
            issue_id: comment.issue_id,
            author: comment.author,
            text: comment.text,
            created_at,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn sqlite_snapshot_and_local_comments_survive_database_reopen() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("issues.sqlite");
        let issue_id = "run-phase-j.9.2";
        let fixture = include_str!("../../../fixtures/issues.jsonl");
        let store = IssueStore::open(&path).await.unwrap();
        assert_eq!(
            store.import(fixture).await.unwrap(),
            fixture.lines().count()
        );
        let added = store
            .add_comment(AddComment {
                issue_id: issue_id.into(),
                author: "user-1".into(),
                text: "Keep this across daemon restarts.".into(),
            })
            .await
            .unwrap();
        drop(store);

        let reopened = IssueStore::open(&path).await.unwrap();
        let original = reopened.get(issue_id).await.unwrap();
        assert_eq!(original.issue.id, issue_id);
        assert_eq!(original.issue.comments.last(), Some(&added));
        assert_eq!(
            reopened.import(fixture).await.unwrap(),
            fixture.lines().count()
        );
        let refreshed = reopened.get(issue_id).await.unwrap();
        assert_eq!(refreshed, original);
    }
}
