//! shelf: a tiny command-line bookmark manager.

mod bookmark;
mod cli;
mod line;
mod store;
mod title;
mod url;

use cli::Command;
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
        Command::Add { url, title } => {
            let id = store.add(url, title);
            store.save()?;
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
        Command::Help => unreachable!("handled above"),
    }
    Ok(())
}
