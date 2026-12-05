//! `tally` – a tiny task list for the terminal.

mod store;
mod task;

use std::{env, path::PathBuf, process::ExitCode};
use store::Store;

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
            let id = store.add(&title);
            if let Err(err) = store.save() {
                eprintln!("tally: cannot save: {err}");
                return ExitCode::FAILURE;
            }
            println!("Added #{id}");
        }
        Some("list") | None => {
            let flags = args.get(1..).unwrap_or_default();
            if let Some(bad) = flags.iter().find(|a| *a != "--json") {
                eprintln!("tally: unknown option `{bad}`\nusage: tally list [--json]");
                return ExitCode::FAILURE;
            }
            if flags.is_empty() {
                for task in &store.tasks {
                    println!("{task}");
                }
            } else {
                println!("{}", task::to_json(&store.tasks));
            }
        }
        Some(other) => {
            eprintln!(
                "tally: unknown command `{other}`\nusage: tally [add <title> | list [--json]]"
            );
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}
