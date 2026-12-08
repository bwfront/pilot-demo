//! Loads and saves the task list in `~/.tally`.

use crate::task::Task;
use std::{fs, io, path::PathBuf};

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

    /// Adds a task with the trimmed title and returns its id,
    /// or `None` when the title is empty or blank.
    pub fn add(&mut self, title: &str) -> Option<u32> {
        let title = title.trim();
        if title.is_empty() {
            return None;
        }
        let id = self.tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        self.tasks.push(Task {
            id,
            title: title.to_string(),
            done: false,
        });
        Some(id)
    }

    /// Marks the task with `id` as done. Returns `false` when no such task exists.
    pub fn mark_done(&mut self, id: u32) -> bool {
        match self.tasks.iter_mut().find(|t| t.id == id) {
            Some(task) => {
                task.done = true;
                true
            }
            None => false,
        }
    }

    /// Removes every finished task and returns how many were removed.
    /// Open tasks keep their ids.
    pub fn clear_done(&mut self) -> usize {
        let before = self.tasks.len();
        self.tasks.retain(|t| !t.done);
        before - self.tasks.len()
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

    fn store_with(titles: &[&str]) -> Store {
        let mut store = Store {
            path: PathBuf::from("unused"),
            tasks: Vec::new(),
        };
        for title in titles {
            store.add(title);
        }
        store
    }

    #[test]
    fn marks_a_task_done() {
        let mut store = store_with(&["a", "b"]);
        assert!(store.mark_done(2));
        assert!(!store.tasks[0].done);
        assert!(store.tasks[1].done);
    }

    #[test]
    fn unknown_id_changes_nothing() {
        let mut store = store_with(&["a"]);
        assert!(!store.mark_done(9));
        assert!(!store.tasks[0].done);
    }

    #[test]
    fn clears_done_tasks_and_keeps_open_ids() {
        let mut store = store_with(&["a", "b", "c", "d"]);
        store.mark_done(1);
        store.mark_done(3);
        assert_eq!(store.clear_done(), 2);
        let ids: Vec<u32> = store.tasks.iter().map(|t| t.id).collect();
        assert_eq!(ids, [2, 4]);
        assert!(store.tasks.iter().all(|t| !t.done));
    }

    #[test]
    fn clearing_without_done_tasks_changes_nothing() {
        let mut store = store_with(&["a", "b"]);
        assert_eq!(store.clear_done(), 0);
        assert_eq!(store.tasks.len(), 2);
        assert_eq!(store_with(&[]).clear_done(), 0);
    }

    #[test]
    fn rejects_empty_and_blank_titles() {
        let mut store = store_with(&[]);
        assert_eq!(store.add(""), None);
        assert_eq!(store.add("   \t "), None);
        assert!(store.tasks.is_empty());
    }

    #[test]
    fn trims_titles() {
        let mut store = store_with(&[]);
        assert_eq!(store.add("  Water the plants \t"), Some(1));
        assert_eq!(store.tasks[0].title, "Water the plants");
    }
}
