use std::path::{Path, PathBuf};

use crate::{IssueStore, IssueStoreError};

#[derive(Debug, thiserror::Error)]
pub enum FileImportError {
    #[error("read Beads export {path}: {source}")]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("create SQLite directory {path}: {source}")]
    CreateDirectory {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("open SQLite database {path}: {source}")]
    Open {
        path: PathBuf,
        source: IssueStoreError,
    },
    #[error("import Beads export {path}: {source}")]
    Import {
        path: PathBuf,
        source: IssueStoreError,
    },
}

/// Refreshes the selected local database from either Beads export format.
pub async fn import_export(database: &Path, export: &Path) -> Result<usize, FileImportError> {
    let input =
        tokio::fs::read_to_string(export)
            .await
            .map_err(|source| FileImportError::Read {
                path: export.to_owned(),
                source,
            })?;
    if let Some(parent) = database
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
    {
        tokio::fs::create_dir_all(parent).await.map_err(|source| {
            FileImportError::CreateDirectory {
                path: parent.to_owned(),
                source,
            }
        })?;
    }
    let store = IssueStore::open(database)
        .await
        .map_err(|source| FileImportError::Open {
            path: database.to_owned(),
            source,
        })?;
    store
        .import(&input)
        .await
        .map_err(|source| FileImportError::Import {
            path: export.to_owned(),
            source,
        })
}

#[cfg(test)]
mod tests {
    use bd_example_issue_types::DEFAULT_PAGE_SIZE;

    use super::*;
    use crate::IssueFilter;

    #[tokio::test]
    async fn rejected_file_import_preserves_the_existing_snapshot() {
        let directory = tempfile::tempdir().unwrap();
        let export = directory.path().join("issues.jsonl");
        let fixture = include_str!("../../../fixtures/issues.jsonl");
        std::fs::write(&export, fixture).unwrap();
        let database = directory.path().join("instance/issues.sqlite");
        let total = fixture.lines().count();
        assert_eq!(import_export(&database, &export).await.unwrap(), total);

        std::fs::write(&export, "invalid JSON").unwrap();
        assert!(matches!(
            import_export(&database, &export).await,
            Err(FileImportError::Import { .. })
        ));
        let store = IssueStore::open(database).await.unwrap();
        let page = store.list(IssueFilter::default()).await.unwrap();
        let page_size = usize::from(DEFAULT_PAGE_SIZE);
        assert_eq!(page.items.len(), total.min(page_size));
        assert_eq!(page.next_cursor.is_some(), total > page_size);
    }
}
