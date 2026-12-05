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

/// Escapes `s` as the contents of a JSON string (without the surrounding quotes).
fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

impl Task {
    /// Serializes the task as a JSON object.
    pub fn to_json(&self) -> String {
        format!(
            "{{\"id\":{},\"title\":\"{}\",\"done\":{}}}",
            self.id,
            escape_json(&self.title),
            self.done
        )
    }
}

/// Serializes tasks as a JSON array.
pub fn tasks_to_json(tasks: &[Task]) -> String {
    let items: Vec<String> = tasks.iter().map(Task::to_json).collect();
    format!("[{}]", items.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(title: &str, done: bool) -> Task {
        Task {
            id: 1,
            title: title.into(),
            done,
        }
    }

    #[test]
    fn json_object() {
        assert_eq!(
            task("Water", true).to_json(),
            r#"{"id":1,"title":"Water","done":true}"#
        );
    }

    #[test]
    fn json_escapes_quotes_backslashes_and_controls() {
        assert_eq!(
            task("a\"b\\c\nd\te\u{1}\r\u{8}\u{c}", false).to_json(),
            r#"{"id":1,"title":"a\"b\\c\nd\te\u0001\r\b\f","done":false}"#
        );
    }

    #[test]
    fn json_keeps_unicode() {
        assert_eq!(
            task("café ✓", false).to_json(),
            "{\"id\":1,\"title\":\"café ✓\",\"done\":false}"
        );
    }

    #[test]
    fn json_array() {
        assert_eq!(tasks_to_json(&[]), "[]");
        assert_eq!(
            tasks_to_json(&[task("a", false), task("b", true)]),
            r#"[{"id":1,"title":"a","done":false},{"id":1,"title":"b","done":true}]"#
        );
    }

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
}
