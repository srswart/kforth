//! Editable plan fields and the scratch console belong to this cockpit visit.
use kforth::repl::{Session, cockpit::Revision};
use std::collections::VecDeque;

#[derive(Default)]
pub(super) struct Console {
    session: Option<Session>,
    entries: VecDeque<String>,
    pub last: String,
}

impl Console {
    pub fn continuing(&self) -> bool {
        self.session.as_ref().is_some_and(Session::continuing)
    }

    pub fn submit(&mut self, active: &Revision, line: &str) -> Result<(), String> {
        if self.session.is_none() || line.trim().eq_ignore_ascii_case("reset") {
            self.session = Some(
                active
                    .session
                    .clone()
                    .ok_or_else(|| active.evidence.clone())?,
            );
        }
        let session = self.session.as_mut().unwrap();
        let reply = if line.trim().eq_ignore_ascii_case("reset") {
            "Fresh project stack and storage".into()
        } else {
            let result = session.feed(line);
            let output = session.take_output();
            let message = match result {
                Ok(Some(state)) => state,
                Ok(None) => "… continue on the next line".into(),
                Err(error) => format!("Rejected · {error}"),
            };
            format!("{output}{message}")
        };
        self.last = line.into();
        if self.entries.len() == 16 {
            self.entries.pop_front();
        }
        self.entries
            .push_back(format!("› {line}\n{reply}").chars().take(2048).collect());
        Ok(())
    }

    pub fn panel(&self) -> String {
        let mut lines = vec!["Live stack · top first".into()];
        if let Some(s) = &self.session {
            let stack = s.stack().collect::<Vec<_>>();
            for (ty, value) in stack.iter().rev() {
                lines.push(format!(
                    "{ty}   {}",
                    value.chars().take(120).collect::<String>()
                ));
            }
            if stack.is_empty() {
                lines.push("(empty)".into());
            }
        } else {
            lines.push("(fresh)".into());
        }
        lines.push("\nConsole · newest first".into());
        if self.entries.is_empty() {
            lines.push("Press : to enter kforth. Try 2 3 +, dup, or clear.".into());
        }
        lines.extend(self.entries.iter().rev().cloned());
        lines.join("\n")
    }
}
