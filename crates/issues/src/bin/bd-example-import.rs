use std::path::PathBuf;
use std::process::ExitCode;

use bd_example_issues::IssueStore;
use clap::Parser;

#[derive(Parser)]
#[command(about = "Refresh the local SQLite issue snapshot from a Beads export")]
struct ImportArgs {
    /// SQLite database used by the example.
    #[arg(long)]
    database: PathBuf,
    /// Beads JSONL or v1 JSON envelope, as produced by bd.
    export: PathBuf,
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let args = ImportArgs::parse();
    match import(&args).await {
        Ok(count) => {
            println!("Imported {count} issues into {}", args.database.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

async fn import(args: &ImportArgs) -> Result<usize, String> {
    let export = tokio::fs::read_to_string(&args.export)
        .await
        .map_err(|error| format!("read {}: {error}", args.export.display()))?;
    let database = IssueStore::open(&args.database)
        .await
        .map_err(|error| format!("open {}: {error}", args.database.display()))?;
    database.import(&export).await.map_err(|error| {
        format!(
            "import {} into {}: {error}",
            args.export.display(),
            args.database.display()
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use bd_example_issue_types::DEFAULT_PAGE_SIZE;
    use bd_example_issues::IssueFilter;

    #[tokio::test]
    async fn reads_the_export_from_disk_and_refreshes_the_selected_database() {
        let directory = tempfile::tempdir().unwrap();
        let export = directory.path().join("issues.jsonl");
        let fixture = include_str!("../../../../fixtures/issues.jsonl");
        std::fs::write(&export, fixture).unwrap();
        let args = ImportArgs {
            database: directory.path().join("issues.sqlite"),
            export,
        };
        let total = fixture.lines().count();
        assert_eq!(import(&args).await.unwrap(), total);
        std::fs::write(&args.export, "invalid JSON").unwrap();
        assert!(import(&args).await.is_err());

        let store = IssueStore::open(args.database).await.unwrap();
        let page = store.list(IssueFilter::default()).await.unwrap();
        let page_size = usize::from(DEFAULT_PAGE_SIZE);
        assert_eq!(page.items.len(), total.min(page_size));
        assert_eq!(page.next_cursor.is_some(), total > page_size);
    }
}
