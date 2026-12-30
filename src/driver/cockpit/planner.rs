//! The form keeps the learner's input while the declaration uses ordinary kforth syntax.
use kforth::repl::cockpit::GoalPlan;
use std::path::Path;

pub(super) const MODEL: usize = 5;
pub(super) const REVIEW: usize = 6;
pub(super) const FIELDS: [&str; 7] = [
    "Word name",
    "Stack effect",
    "Intent",
    "Allowed words",
    "Examples",
    "Model profile",
    "Save planned word?",
];
const EFFECTS: [&str; 3] = ["i32 -- i32", "i32 i32 -- i32", "-- i32"];

#[derive(Default)]
pub(super) struct Planner {
    pub goal: GoalPlan,
    samples: String,
    pub profile: String,
    profiles: Vec<(String, String)>,
    pub config_hint: String,
    pub comparison: String,
}

impl Planner {
    pub fn load_profiles(&mut self, dir: &Path) {
        self.profiles.clear();
        self.config_hint.clear();
        match super::super::provider::named_profiles(dir) {
            Ok(profiles) => self.profiles = profiles,
            Err(e) => self.config_hint = e,
        }
        if self.profiles.is_empty() {
            self.config_hint = format!(
                "No model profiles. Press F2 to discover models and add a profile to kforth.solve.toml. Ctrl-R reloads external edits.\n{}",
                self.config_hint
            );
        }
    }

    pub fn field(&mut self, step: usize) -> &mut String {
        match step {
            0 => &mut self.goal.name,
            1 => &mut self.goal.effect,
            2 => &mut self.goal.intent,
            3 => &mut self.goal.using,
            4 => &mut self.samples,
            MODEL => &mut self.profile,
            _ => unreachable!("review has no editable field"),
        }
    }

    pub fn choices(&self, offline: bool) -> impl Iterator<Item = (&str, &str)> {
        offline.then_some(("", "Plan only")).into_iter().chain(
            self.profiles
                .iter()
                .map(|(name, model)| (name.as_str(), model.as_str())),
        )
    }

    pub fn model_id(&self, profile: &str) -> Option<&str> {
        self.profiles
            .iter()
            .find(|(name, _)| name == profile)
            .map(|(_, model)| model.as_str())
    }

    pub fn selection(&self, current: &str, offline: bool) -> String {
        if self.model_id(current).is_some() {
            return current.to_owned();
        }
        self.choices(offline)
            .next()
            .map(|(name, _)| name.to_owned())
            .unwrap_or_default()
    }

    pub fn next_effect(&self, current: &str, down: bool) -> String {
        next_choice(EFFECTS.to_vec(), current, down)
    }

    pub fn next_profile(&self, current: &str, down: bool, offline: bool) -> String {
        next_choice(
            self.choices(offline).map(|(name, _)| name).collect(),
            current,
            down,
        )
    }

    pub fn check_profile(&self, value: &str) -> Result<(), String> {
        if self.model_id(value).is_some() {
            Ok(())
        } else if self.profiles.is_empty() {
            Err("No model profiles · Ctrl-R reloads kforth.solve.toml".into())
        } else {
            Err("Choose a configured model profile with ↑/↓.".into())
        }
    }

    pub fn finish_field(&mut self, step: usize) -> Result<(), String> {
        match step {
            0 if self.goal.name.split_whitespace().count() != 1 => {
                Err("Enter one word name, for example twice.".into())
            }
            1 if !self.goal.effect.split_whitespace().any(|s| s == "--") => {
                Err("Choose a shape with ↓, or separate input and result types with --.".into())
            }
            2 if self.goal.intent.trim().is_empty() => {
                Err("Describe what the word should do.".into())
            }
            4 => {
                let (assertions, comparison) = examples(&self.goal.name, &self.samples)?;
                self.goal.examples = assertions;
                self.comparison = comparison;
                self.goal.declaration().map(|_| ())
            }
            MODEL if !self.profile.is_empty() => self.check_profile(&self.profile),
            _ => Ok(()),
        }
    }

    pub fn guide(&self, step: usize, value: &str) -> String {
        match step {
            0 => "Give this word the name you want to type at the REPL. For example, twice.".into(),
            1 => "Read the stack from left to right. The top is on the right.\nBefore -- after lists the types a call consumes and leaves. i32 is a signed 32-bit whole number. For example, 3 twice consumes 3 and leaves 6.\n\n↑/↓ picks a starting shape. You can edit any shape.\ni32 -- i32       one number becomes one number\ni32 i32 -- i32   two numbers become one number\n-- i32           produce a number from no inputs".into(),
            2 => "Describe the result in your own words. For twice, try: Double the input, including zero.".into(),
            3 => "Optional. Leave blank to let the checker offer all eligible words.\nTo practice a technique, list the words the implementation may call, separated by spaces. For twice, dup + permits copying the top number (dup) and adding the top two (+). A permitted word may be used more than once or skipped.".into(),
            4 => {
                let mut hint = "Enter inputs -> expected stack. Separate cases with |. For twice, try 3 -> 6 | 0 -> 0.\nThe planner inserts the call. In T{ 3 twice -> 6 }T, push 3, run twice, then check that only 6 remains. You can also enter full T{ assertions.".to_string();
                if !value.trim().is_empty() {
                    match examples(&self.goal.name, value) {
                        Ok((assertions, _)) => hint.push_str(&format!("\n\nProject examples\n{assertions}")),
                        Err(e) => hint.push_str(&format!("\n\n{e}")),
                    }
                }
                hint
            }
            REVIEW => format!("{}\n\n{}", self.goal.declaration().unwrap_or_else(|e| e), if self.profile.is_empty() { "Enter saves this pending word. Press g when you are ready to generate.".into() } else { format!("Enter saves the plan and opens the request for {}. You can inspect it before sending.", self.profile) }),
            _ => unreachable!(),
        }
    }
}

fn next_choice(options: Vec<&str>, current: &str, down: bool) -> String {
    let len = options.len();
    if len == 0 {
        return String::new();
    }
    let index = match options.iter().position(|v| *v == current) {
        Some(i) if down => (i + 1) % len,
        Some(i) => (i + len - 1) % len,
        None if down => 0,
        None => len - 1,
    };
    options[index].into()
}

fn examples(name: &str, text: &str) -> Result<(String, String), String> {
    let text = text.trim();
    if text
        .split_whitespace()
        .any(|t| t.eq_ignore_ascii_case("T{"))
    {
        return Ok((text.into(), String::new()));
    }
    let mut assertions = vec![];
    let mut comparison = String::new();
    for case in text.split('|') {
        let (inputs, outputs) = case
            .split_once("->")
            .ok_or("Use inputs -> expected stack, for example 3 -> 6.")?;
        let numbers = |stack: &str| -> Result<Vec<String>, String> {
            stack
                .split_whitespace()
                .map(|s| {
                    s.parse::<i32>().map(|n| n.to_string()).map_err(|_| {
                        "Use whole numbers for a short example, or write a full T{ assertion."
                            .to_owned()
                    })
                })
                .collect()
        };
        let inputs = numbers(inputs)?;
        let outputs = numbers(outputs)?;
        let call = inputs
            .iter()
            .map(String::as_str)
            .chain([name])
            .collect::<Vec<_>>()
            .join(" ");
        let expected = outputs.join(" ");
        assertions.push(format!("T{{ {call} -> {expected} }}T"));
        if comparison.is_empty() {
            let stack = if outputs.is_empty() {
                "[ ]".into()
            } else {
                format!("[ {} ]", outputs.join(", "))
            };
            comparison = format!("{call} => {stack}");
        }
    }
    Ok((assertions.join(" "), comparison))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples_keep_stack_order_and_translate_only_short_form() {
        let (tests, first) = examples("sum", "-2 5 -> 3 | 0 0 -> 0").unwrap();
        assert_eq!(tests, "T{ -2 5 sum -> 3 }T T{ 0 0 sum -> 0 }T");
        assert_eq!(first, "-2 5 sum => [ 3 ]");
        assert_eq!(examples("answer", "-> 42").unwrap().1, "answer => [ 42 ]");
        assert_eq!(examples("consume", "9 ->").unwrap().1, "9 consume => [ ]");
        assert_eq!(
            examples("twice", "03 -> +06").unwrap().1,
            "3 twice => [ 6 ]"
        );
        let raw = "T{ 5 dup sum -> 10 }T";
        assert_eq!(examples("sum", raw).unwrap().0, raw);
        assert!(examples("sum", "3 -> six").is_err());
        assert!(examples("sum", "3 -> 6 |").is_err());
    }
}
