//! The task model and its line-based storage format.

use std::fmt;

/// One entry in the task list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub done: bool,
}

impl Task {
    /// Parses one stored line: `<id>\t<done>\t<title>`.
    pub fn parse(line: &str) -> Option<Task> {
        let mut parts = line.splitn(3, '\t');
        let id = parts.next()?.parse().ok()?;
        let done = parts.next()? == "1";
        let title = parts.next()?.to_string();
        Some(Task { id, title, done })
    }

    /// Serializes the task back into its stored line.
    pub fn to_line(&self) -> String {
        format!("{}\t{}\t{}", self.id, u8::from(self.done), self.title)
    }
}

impl fmt::Display for Task {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mark = if self.done { "x" } else { " " };
        write!(f, "[{mark}] {:>3}  {}", self.id, self.title)
    }
}

/// The summary line shown under the list: `<open> open · <done> done`.
pub fn summary(tasks: &[Task]) -> String {
    let done = tasks.iter().filter(|t| t.done).count();
    format!("{} open · {} done", tasks.len() - done, done)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_a_line() {
        let task = Task {
            id: 7,
            title: "Water the plants".into(),
            done: true,
        };
        assert_eq!(Task::parse(&task.to_line()), Some(task));
    }

    #[test]
    fn rejects_garbage() {
        assert_eq!(Task::parse("not a task"), None);
    }

    fn task(id: u32, done: bool) -> Task {
        Task {
            id,
            title: "t".into(),
            done,
        }
    }

    #[test]
    fn summarizes_open_and_done() {
        let tasks = [task(1, true), task(2, false), task(3, false)];
        assert_eq!(summary(&tasks), "2 open · 1 done");
    }

    #[test]
    fn summarizes_all_done() {
        assert_eq!(summary(&[task(1, true)]), "0 open · 1 done");
    }
}
