//! Pending source has no slot in the executable dictionary.
use super::*;
use crate::{
    checker::goals::inspect,
    synth::{self, Solutions},
};

#[derive(Clone)]
pub(super) struct Draft {
    source: String,
    offset: usize,
}
impl Session {
    pub(super) fn declare_goal(
        &mut self,
        input: &str,
        parsed: &syntax::Input<'_>,
    ) -> Result<String, String> {
        if parsed.goals.len() != 1
            || parsed.definitions.len() != 1
            || !parsed.tests.is_empty()
            || !parsed.expression.is_empty()
            || parsed.goals[0].path.contains("::")
        {
            return Err("submit one root goal with optional laws at the prompt".into());
        }
        let name = parsed.goals[0].path.clone();
        if self.drafts.contains_key(&name) {
            return Err(format!("duplicate open goal {name}"));
        }
        let mut source = self.definitions.clone();
        for (span, original) in self.solved_ranges.iter().rev() {
            source.replace_range(span.clone(), original);
        }
        let offset = source.len();
        source.push_str(input);
        if self.drafts.len() >= 64 || source.len() > MAX_INPUT {
            return Err("prompt goal budget exceeded".into());
        }
        inspect(&source).map_err(|e| e.render_input("input", &source, offset))?;
        self.drafts.insert(name.clone(), Draft { source, offset });
        Ok(format!("{name} · open"))
    }

    pub(super) fn attach_law(&mut self, input: &str) -> Option<String> {
        for (name, draft) in &mut self.drafts {
            let source = format!("{}\n{input}", draft.source);
            if source.len() <= MAX_INPUT
                && let Ok(p) = inspect(&source)
                && let Some(i) = p.input.goals.iter().position(|g| g.path == *name)
                && p.plans[i].laws.contains(&(p.input.laws.len() - 1))
            {
                draft.source = source;
                return Some(format!("{name} · law recorded"));
            }
        }
        None
    }

    pub(super) fn goal_command(&mut self, name: &str) -> Result<String, String> {
        if cfg!(target_arch = "wasm32") {
            return Err("use Solve in the editor worker".into());
        }
        let draft = self.drafts.get(name).ok_or("unknown open goal")?;
        let result = synth::solve(&draft.source, None, Some(name), None, 0, || false)?;
        self.install_goal(name, result)
    }

    /// Generate a pending word with an explicitly supplied native transport.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn generate_goal(
        &mut self,
        name: &str,
        client: &mut dyn synth::model::Transport,
        cancel: impl Fn() -> bool,
    ) -> Result<String, String> {
        let draft = self.drafts.get(name).ok_or("unknown open goal")?;
        let result = synth::model::word(&draft.source, name, client, cancel)?;
        self.install_goal(name, result)
    }

    fn install_goal(&mut self, name: &str, result: synth::Update) -> Result<String, String> {
        let draft = &self.drafts[name];
        let solutions =
            Solutions::open(&draft.source, Some(&result.lock)).map_err(|e| e.message)?;
        let parsed = syntax::parse_input(&draft.source, false).map_err(|e| e.message)?;
        let g = parsed.goals.last().unwrap();
        let def = &parsed.definitions[g.index];
        // Only install this word. Earlier goals are already bound to dictionary IDs.
        let declaration = &draft.source[g.start.start..def.end.end];
        let local = format!("{}{}", self.definitions, declaration);
        let checked = Solutions::open(&local, Some(&result.lock)).map_err(|e| e.message)?;
        let mut source = local;
        for law in &parsed.laws {
            if law.name.span.start >= draft.offset {
                source.push_str("\nlaw: ");
                source.push_str(&draft.source[law.name.span.start..law.end.end]);
            }
        }
        let resolved = checked.materialize(&source)?;
        let start = self.definitions.len();
        let text = &resolved[start..];
        let end = syntax::parse_with_types(text, true, &self.named_types, &self.scopes)
            .map_err(|e| e.message)?
            .definitions[0]
            .end
            .end;
        let mut next = self.clone();
        next.evaluate(&text[..end], None)?;
        next.solved_ranges
            .push((start..start + end, declaration.into()));
        next.drafts.remove(name);
        next.origins
            .insert(name.to_owned(), solutions.origins().next().unwrap().1);
        *self = next;
        Ok(result.report)
    }
}
impl Draft {
    pub(super) fn size(&self) -> usize {
        self.source.len() - self.offset
    }
}
