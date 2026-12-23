//! Editable plan fields and the scratch console belong to this cockpit visit.
use kforth::repl::{
    Session,
    cockpit::{GoalPlan, Revision},
};
use std::collections::VecDeque;

pub(super) const FIELDS: [&str; 6] = [
    "Word name",
    "Stack effect",
    "Intent",
    "Allowed words",
    "Examples",
    "Save planned word?",
];
const HINTS: [&str; 5] = [
    "Give the word a root name, for example twice.",
    "List inputs and the result around --, for example i32 -- i32.",
    "What should this word do? Include a boundary that matters to the caller.",
    "Enter permitted words, for example dup +. Leave blank for the verifier's default vocabulary.",
    "Write calls and expected stacks, for example T{ 3 twice -> 6 }T T{ 0 twice -> 0 }T.",
];

pub(super) fn field(plan: &mut GoalPlan, step: usize) -> &mut String {
    match step {
        0 => &mut plan.name,
        1 => &mut plan.effect,
        2 => &mut plan.intent,
        3 => &mut plan.using,
        4 => &mut plan.examples,
        _ => unreachable!("confirmation has no field"),
    }
}

pub(super) fn plan_view(plan: &GoalPlan, step: usize) -> String {
    if step == 5 {
        return format!(
            "Review planned word\n\n{}\n\nEnter writes this declaration to the project. Use g on the pending word to request its implementation.",
            plan.declaration().unwrap_or_else(|e| e)
        );
    }
    let mut lines = vec![
        format!("Plan a word · {} of 5", step + 1),
        HINTS[step].into(),
        String::new(),
    ];
    for (label, value) in FIELDS
        .iter()
        .zip([
            &plan.name,
            &plan.effect,
            &plan.intent,
            &plan.using,
            &plan.examples,
        ])
        .take(step)
    {
        lines.push(format!("{label}   {value}"));
    }
    lines.join("\n")
}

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
            for (ty, value) in stack.iter().rev().take(8) {
                lines.push(format!(
                    "{ty}   {}",
                    value.chars().take(120).collect::<String>()
                ));
            }
            if stack.len() > 8 {
                lines.push(format!("+ {} below", stack.len() - 8));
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
