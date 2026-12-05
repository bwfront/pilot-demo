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

/// Escapes `s` as the contents of a JSON string (without the surrounding quotes).
fn escape_json(s: &str, out: &mut String) {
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
}

/// Serializes tasks as a JSON array of `{"id", "title", "done"}` objects.
pub fn to_json(tasks: &[Task]) -> String {
    let mut out = String::from("[");
    for (i, task) in tasks.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!("{{\"id\":{},\"title\":\"", task.id));
        escape_json(&task.title, &mut out);
        out.push_str(&format!("\",\"done\":{}}}", task.done));
    }
    out.push(']');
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

    #[test]
    fn rejects_garbage() {
        assert_eq!(Task::parse("not a task"), None);
    }

    fn task(id: u32, title: &str, done: bool) -> Task {
        Task {
            id,
            title: title.into(),
            done,
        }
    }

    #[test]
    fn json_empty_list() {
        assert_eq!(to_json(&[]), "[]");
    }

    #[test]
    fn json_lists_tasks() {
        let tasks = [task(1, "Water", false), task(2, "Walk", true)];
        assert_eq!(
            to_json(&tasks),
            r#"[{"id":1,"title":"Water","done":false},{"id":2,"title":"Walk","done":true}]"#
        );
    }

    #[test]
    fn json_escapes_quotes_and_backslashes() {
        assert_eq!(
            to_json(&[task(1, r#"say "hi" \ bye"#, false)]),
            r#"[{"id":1,"title":"say \"hi\" \\ bye","done":false}]"#
        );
    }

    #[test]
    fn json_escapes_control_characters() {
        assert_eq!(
            to_json(&[task(1, "a\nb\tc\r\u{08}\u{0c}\u{01}\u{1f}", false)]),
            r#"[{"id":1,"title":"a\nb\tc\r\b\f\u0001\u001f","done":false}]"#
        );
    }

    #[test]
    fn json_keeps_unicode() {
        assert_eq!(
            to_json(&[task(1, "café ✓", false)]),
            r#"[{"id":1,"title":"café ✓","done":false}]"#
        );
    }
}
