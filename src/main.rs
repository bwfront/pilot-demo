//! `tally` – a tiny task list for the terminal.

mod store;
mod task;

use std::{env, path::PathBuf, process::ExitCode};
use store::Store;

const USAGE: &str = "usage: tally [add <title> | done <id> | clear | list [--json]]";

fn store_path() -> PathBuf {
    env::var_os("TALLY_FILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(".tally"))
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut store = match Store::open(store_path()) {
        Ok(store) => store,
        Err(err) => {
            eprintln!("tally: cannot read task list: {err}");
            return ExitCode::FAILURE;
        }
    };

    match args.first().map(String::as_str) {
        Some("add") => {
            let title = args[1..].join(" ");
            let Some(id) = store.add(&title) else {
                eprintln!("tally: a task needs a title");
                return ExitCode::FAILURE;
            };
            if let Err(err) = store.save() {
                eprintln!("tally: cannot save: {err}");
                return ExitCode::FAILURE;
            }
            println!("Added #{id}");
        }
        Some("done") => {
            let Some(id) = args.get(1).and_then(|s| s.parse::<u32>().ok()) else {
                eprintln!("{USAGE}");
                return ExitCode::FAILURE;
            };
            if !store.mark_done(id) {
                eprintln!("tally: no task #{id}");
                return ExitCode::FAILURE;
            }
            if let Err(err) = store.save() {
                eprintln!("tally: cannot save: {err}");
                return ExitCode::FAILURE;
            }
            println!("Done #{id}");
        }
        Some("clear") => {
            if args.len() > 1 {
                eprintln!("{USAGE}");
                return ExitCode::FAILURE;
            }
            let cleared = store.clear_done();
            if cleared == 0 {
                println!("Nothing to clear");
                return ExitCode::SUCCESS;
            }
            if let Err(err) = store.save() {
                eprintln!("tally: cannot save: {err}");
                return ExitCode::FAILURE;
            }
            println!("Cleared {cleared} done tasks");
        }
        Some("list") | None => match args.get(1).map(String::as_str) {
            None => {
                for task in &store.tasks {
                    println!("{task}");
                }
                if !store.tasks.is_empty() {
                    println!();
                }
                println!("{}", task::summary(&store.tasks));
            }
            Some("--json") => println!("{}", task::to_json(&store.tasks)),
            Some(_) => {
                eprintln!("{USAGE}");
                return ExitCode::FAILURE;
            }
        },
        Some(other) => {
            eprintln!("tally: unknown command `{other}`\n{USAGE}");
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}
