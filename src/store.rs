//! Loads and saves the task list in `~/.tally`.

use crate::task::Task;
use std::{fs, io, path::PathBuf};

/// Error message for a missing or blank task title.
pub const EMPTY_TITLE: &str = "a task needs a title";

/// The task list on disk.
pub struct Store {
    path: PathBuf,
    pub tasks: Vec<Task>,
}

impl Store {
    /// Opens the store at `path`, starting empty when the file does not exist yet.
    pub fn open(path: PathBuf) -> io::Result<Store> {
        let tasks = match fs::read_to_string(&path) {
            Ok(text) => text.lines().filter_map(Task::parse).collect(),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Vec::new(),
            Err(err) => return Err(err),
        };
        Ok(Store { path, tasks })
    }

    /// Adds a task with the trimmed `title` and returns its id.
    /// Fails with [`EMPTY_TITLE`] when the title is empty or only whitespace.
    pub fn add(&mut self, title: &str) -> Result<u32, &'static str> {
        let title = title.trim();
        if title.is_empty() {
            return Err(EMPTY_TITLE);
        }
        let id = self.tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        self.tasks.push(Task {
            id,
            title: title.to_string(),
            done: false,
        });
        Ok(id)
    }

    /// Writes the list back to disk.
    pub fn save(&self) -> io::Result<()> {
        let text: Vec<String> = self.tasks.iter().map(Task::to_line).collect();
        fs::write(&self.path, text.join("\n") + "\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_store() -> Store {
        Store {
            path: PathBuf::new(),
            tasks: Vec::new(),
        }
    }

    #[test]
    fn rejects_empty_and_blank_titles() {
        let mut store = empty_store();
        assert_eq!(store.add(""), Err(EMPTY_TITLE));
        assert_eq!(store.add("  \t "), Err(EMPTY_TITLE));
        assert!(store.tasks.is_empty());
    }

    #[test]
    fn trims_titles() {
        let mut store = empty_store();
        assert_eq!(store.add("  Water the plants \n"), Ok(1));
        assert_eq!(store.tasks[0].title, "Water the plants");
    }
}
