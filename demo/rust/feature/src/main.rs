//! shelf: a tiny command-line bookmark manager.

mod bookmark;
mod cli;
mod line;
mod search;
mod stats;
mod store;
mod tag;
mod tags_report;
mod title;
mod url;

use cli::Command;
use stats::Stats;
use std::process::ExitCode;
use store::Store;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("shelf: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let command = Command::parse(std::env::args().skip(1))?;
    if command == Command::Help {
        println!("{}", cli::USAGE);
        return Ok(());
    }
    let mut store = Store::open(store::default_path()?)?;
    match command {
        Command::Add { url, title, tags } => {
            let id = store.add(url, title, tags);
            if let Err(e) = store.save() {
                eprintln!("warning: {e}");
            }
            println!("added #{id}");
        }
        Command::List => {
            for b in store.all() {
                println!("{b}");
            }
        }
        Command::Remove { id } => {
            store.remove(id)?;
            store.save()?;
            println!("removed #{id}");
        }
        Command::Search { query } => {
            let results = search::search(store.all(), &query);
            for line in search::render(&results) {
                println!("{line}");
            }
        }
        Command::Tags => {
            for (tag, count) in tags_report::tag_counts(store.all()) {
                println!("{count:>4}  {tag}");
            }
        }
        Command::Stats => print!("{}", Stats::of(store.all())),
        Command::Help => unreachable!("handled above"),
    }
    Ok(())
}
