use std::path::PathBuf;
use std::process::ExitCode;

use bd_example_issues::import_export;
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
    match import_export(&args.database, &args.export).await {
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
