mod index;
mod ingest;
mod search;
mod output;
mod tui;

use anyhow::Result;

use clap::{Parser, Subcommand};
use std::path::PathBuf;

/// CLI for fuzzy-searching exported ChatGPT conversations, powered by Tantivy
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    Import {
        archive: PathBuf,
        #[arg(long, default_value = "/tmp/loreterm/index")]
        index: PathBuf,
    },

    Tui {
        #[arg(default_value = "")]
        query: String,
        #[arg(long, default_value = "/tmp/loreterm/index")]
        index: PathBuf,
    },

    Search {
        query: String,
        #[arg(long, default_value = "/tmp/loreterm/index")]
        index: PathBuf,
    },
}

fn main() -> Result<()> {
    let args = Args::parse();

    match args.command {
        Command::Tui { index, query } => {
            let index = tantivy::Index::open_in_dir(index)?;
            tui::run(&index, &query)?;
        },
        Command::Import { archive, index } => {
            ingest::archive::import_archive(&archive, &index)?;
        },
        Command::Search { index, query } => {
            let index = tantivy::Index::open_in_dir(index)?;
            let hits = search::search(&index, &query, 10)?;
            output::print_results(&hits);
        }
    }

    Ok(())
}
