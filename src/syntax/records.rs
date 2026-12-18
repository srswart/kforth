//! Records are declared in source order. Store the short canonical spelling
//! inline so a type on a retained stack never borrows a previous source buffer.
use super::{Definition, Form, Parser, Spanned, Type};
use crate::Diagnostic;
use std::collections::{HashMap, HashSet};

pub(super) type Records = HashMap<String, RecordType>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordType {
    name: [u8; 24],
    size: u8,
    pub(crate) copy: bool,
}

impl RecordType {
    pub fn name(&self) -> &str {
        let n = self
            .name
            .iter()
            .position(|&b| b == 0)
            .unwrap_or(self.name.len());
        std::str::from_utf8(&self.name[..n]).unwrap()
    }
}

fn label(word: &Spanned<&str>) -> Result<(), Diagnostic> {
    if word.value.len() > 24
        || !word.value.as_bytes()[0].is_ascii_alphabetic()
        || !word
            .value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return Err(Diagnostic::new(
            word.span.clone(),
            "record and field names need a letter, then letters, digits or _, up to 24 bytes",
        ));
    }
    Ok(())
}

impl<'a> Parser<'a> {
    pub(super) fn record(&mut self, records: &mut Records) -> Result<Definition<'a>, Diagnostic> {
        let name = self.name()?;
        label(&name)?;
        let key = name.value.to_ascii_lowercase();
        if records.contains_key(&key)
            || matches!(key.as_str(), "buffer" | "string" | "i32" | "image" | "str")
        {
            return Err(Diagnostic::new(
                name.span,
                "duplicate or reserved record type",
            ));
        }
        self.next_token(false)?.expect("(")?;
        let mut fields = Vec::new();
        let mut inputs = Vec::new();
        let mut seen = HashSet::new();
        let mut record = RecordType {
            name: [0; 24],
            size: 1,
            copy: true,
        };
        record.name[..name.value.len()].copy_from_slice(name.value.as_bytes());
        loop {
            let field = self.next()?;
            if field.value == ")" {
                if fields.is_empty() {
                    return Err(Diagnostic::new(field.span, "empty record"));
                }
                break;
            }
            if field.value.is_empty() {
                return Err(Diagnostic::new(field.span, "expected field or `)`"));
            }
            label(&field)?;
            if !seen.insert(field.value.to_ascii_lowercase()) {
                return Err(Diagnostic::new(field.span, "duplicate field name"));
            }
            let ty = self.next()?.ty(records)?;
            // Count nested values too. Limiting only the immediate field count
            // allows a chain of binary records to double at each declaration.
            record.size += match ty.value {
                Type::Record(r) => r.size,
                _ => 1,
            };
            if record.size > 64 {
                return Err(Diagnostic::new(
                    field.span,
                    "record layout exceeds 64 values",
                ));
            }
            record.copy &= ty.value.is_copy();
            inputs.push(ty);
            fields.push(field.value);
        }
        let stop = self.next()?;
        let end = stop.span.clone();
        stop.expect(";")?;
        records.insert(key, record);
        let output = Some(Spanned {
            value: Type::Record(record),
            span: name.span.clone(),
        });
        Ok(Definition {
            form: Form::Record(fields),
            name,
            inputs,
            output,
            body: vec![],
            end,
            exported: false,
            declaration: None,
        })
    }
}
