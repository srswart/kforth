//! Map source spellings to dictionary indices. Prompt lookup rebuilds only
//! the indices after relocation, keeping the same visibility rules.
use super::{Diagnostic, HashMap, Span};
use crate::syntax::Namespaces;

#[derive(Default)]
pub(super) struct Names {
    pub scopes: Namespaces,
    pub ids: HashMap<String, usize>,
}

impl Names {
    pub fn get(&self, name: &str, span: &Span) -> Result<Option<usize>, Diagnostic> {
        let key = self.scopes.key(name, span)?;
        Ok(self.ids.get(&key).copied().or_else(|| {
            // Only the bundled vocabulary is implicitly available in a module.
            if key.contains("::") && !name.contains("::") {
                let root = name.to_ascii_lowercase();
                if !self.scopes.has_root(&root) {
                    return self.ids.get(&root).copied();
                }
            }
            None
        }))
    }
}
