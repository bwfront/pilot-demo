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

    /// Serializes the task as a JSON object.
    pub fn to_json(&self) -> String {
        format!(
            "{{\"id\":{},\"title\":{},\"done\":{}}}",
            self.id,
            json_string(&self.title),
            self.done
        )
    }
}

/// Serializes `tasks` as a JSON array of `{"id", "title", "done"}` objects.
pub fn to_json(tasks: &[Task]) -> String {
    let items: Vec<String> = tasks.iter().map(Task::to_json).collect();
    format!("[{}]", items.join(","))
}

/// Returns the line printed after the tasks by `tally list`:
/// `<open> open · <done> done`, or a hint when the list is empty.
pub fn summary(tasks: &[Task]) -> String {
    if tasks.is_empty() {
        return "No tasks yet. Add one with: tally add <title>".to_string();
    }
    let done = tasks.iter().filter(|t| t.done).count();
    format!("{} open · {done} done", tasks.len() - done)
}

/// Quotes `s` as a JSON string, escaping quotes, backslashes and control characters.
fn json_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if u32::from(c) < 0x20 => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

impl fmt::Display for Task {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mark = if self.done { "x" } else { " " };
        write!(f, "[{mark}] {:>3}  {}", self.id, self.title)
    }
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

    fn task(id: u32, title: &str, done: bool) -> Task {
        Task {
            id,
            title: title.into(),
            done,
        }
    }

    #[test]
    fn serializes_an_empty_list() {
        assert_eq!(to_json(&[]), "[]");
    }

    #[test]
    fn serializes_tasks_as_json() {
        let tasks = [
            task(1, "Water the plants", false),
            task(2, "Feed the cat", true),
        ];
        assert_eq!(
            to_json(&tasks),
            r#"[{"id":1,"title":"Water the plants","done":false},{"id":2,"title":"Feed the cat","done":true}]"#
        );
    }

    #[test]
    fn escapes_quotes_and_backslashes() {
        assert_eq!(json_string(r#"say "hi" \ bye"#), r#""say \"hi\" \\ bye""#);
    }

    #[test]
    fn escapes_control_characters() {
        assert_eq!(
            json_string("a\nb\rc\td\u{8}e\u{c}f\u{0}g\u{1f}h"),
            r#""a\nb\rc\td\be\ff\u0000g\u001fh""#
        );
    }

    #[test]
    fn keeps_non_ascii_as_is() {
        assert_eq!(json_string("Grüße ✓"), "\"Grüße ✓\"");
    }

    #[test]
    fn summarizes_open_and_done_tasks() {
        let tasks = [task(1, "a", false), task(2, "b", true), task(3, "c", false)];
        assert_eq!(summary(&tasks), "2 open · 1 done");
    }

    #[test]
    fn summarizes_all_done_tasks() {
        assert_eq!(summary(&[task(1, "a", true)]), "0 open · 1 done");
    }

    #[test]
    fn summarizes_an_empty_list_with_a_hint() {
        assert_eq!(
            summary(&[]),
            "No tasks yet. Add one with: tally add <title>"
        );
    }

    #[test]
    fn rejects_garbage() {
        assert_eq!(Task::parse("not a task"), None);
    }
}
