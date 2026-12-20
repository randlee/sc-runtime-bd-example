use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;

#[derive(Parser)]
#[command(about = "Import a Beads export into the example's configured local database")]
struct Args {
    export: PathBuf,
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let args = Args::parse();
    match import(args.export).await {
        Ok(count) => {
            println!("Imported {count} issues");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

async fn import(export: PathBuf) -> Result<usize, String> {
    let database = daemon::composition::configured_database_path()?;
    bd_example_issues::import_export(&database, &export)
        .await
        .map_err(|error| {
            daemon::agent_error::format_agent_error(
                "ISSUE.IMPORT_FAILED",
                error,
                "check the Beads export and the configured SQLite path",
            )
        })
}
