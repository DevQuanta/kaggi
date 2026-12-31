mod index;
mod ingest;
mod search;
mod output;

use anyhow::Result;

use clap::{Parser, Subcommand};
use std::env;
use std::path::{Path, PathBuf};

/// CLI for fuzzy-searching exported ChatGPT conversations, powered by Tantivy
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[command(subcommand)]
    command: command,
}

#[derive(Subcommand, Debug)]
enum command {
    import {
        archive: PathBuf,
        #[arg(long, default_value = "/tmp/loreterm/index")]
        index: PathBuf,
    },

    search {
        query: String,
        #[arg(long, default_value = "/tmp/loreterm/index")]
        index: PathBuf,
    },
}

fn main() -> Result<()> {
    let args = Args::parse();

    match args.command {
        command::import { archive, index } => {
            ingest::archive::import_archive(&archive, &index)?;
        },
        command::search { index, query } => {
            let index = tantivy::Index::open_in_dir(index)?;
            let hits = search::search(&index, &query, 10)?;
            output::print_results(&hits);
        }
    }

    Ok(())
}
