//! Records are declared in source order. Store the short canonical spelling
//! inline so a type on a retained stack never borrows a previous source buffer.
use super::{Definition, Form, Parser, Spanned, Type};
use crate::Diagnostic;
use std::collections::{HashMap, HashSet};

pub(super) struct Records {
    pub types: HashMap<String, Type>,
    pub names: super::Namespaces,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordType {
    name: [u8; 50],
    size: u8,
    pub(crate) copy: bool,
    pub(crate) transfer: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SequenceType {
    name: [u8; 50],
    pub(crate) weight: u8,
}

impl SequenceType {
    pub fn name(&self) -> &str {
        let n = self
            .name
            .iter()
            .position(|&b| b == 0)
            .unwrap_or(self.name.len());
        std::str::from_utf8(&self.name[..n]).unwrap()
    }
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

pub(super) fn label(word: &Spanned<&str>) -> Result<(), Diagnostic> {
    if word.value.is_empty()
        || word.value.len() > 24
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
    fn type_name(&mut self, records: &Records) -> Result<(Spanned<&'a str>, String), Diagnostic> {
        let name = self.name()?;
        label(&name)?;
        let key = name.value.to_ascii_lowercase();
        let path = records.names.path(&name);
        if records.types.contains_key(&path.to_ascii_lowercase())
            || matches!(key.as_str(), "buffer" | "string" | "i32" | "image" | "str")
        {
            return Err(Diagnostic::new(
                name.span,
                "duplicate or reserved record type",
            ));
        }
        Ok((name, path))
    }

    pub(super) fn sequence(&mut self, records: &mut Records) -> Result<Definition<'a>, Diagnostic> {
        let (name, path) = self.type_name(records)?;
        let item = self.next()?.ty(records)?;
        let weight = match item.value {
            Type::I32 | Type::String => 1,
            Type::Record(r) => r.size,
            _ => {
                return Err(Diagnostic::new(
                    item.span,
                    "sequence element must be i32, String or a record",
                ));
            }
        };
        let stop = self.next()?;
        let end = stop.span.clone();
        stop.expect(";")?;
        let mut seq = SequenceType {
            name: [0; 50],
            weight,
        };
        seq.name[..path.len()].copy_from_slice(path.as_bytes());
        let ty = Type::Sequence(seq);
        records.types.insert(path.to_ascii_lowercase(), ty);
        let span = name.span.clone();
        Ok(Definition {
            form: Form::Sequence(item.value),
            name,
            inputs: vec![Spanned {
                value: Type::I32,
                span: span.clone(),
            }],
            output: Some(Spanned { value: ty, span }),
            body: vec![],
            end,
            exported: false,
            declaration: None,
        })
    }

    pub(super) fn record(&mut self, records: &mut Records) -> Result<Definition<'a>, Diagnostic> {
        let (name, path) = self.type_name(records)?;
        self.next_token(false)?.expect("(")?;
        let mut fields = Vec::new();
        let mut inputs = Vec::new();
        let mut seen = HashSet::new();
        let mut record = RecordType {
            name: [0; 50],
            size: 1,
            copy: true,
            transfer: true,
        };
        record.name[..path.len()].copy_from_slice(path.as_bytes());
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
            if matches!(ty.value, Type::Sequence(_)) {
                return Err(Diagnostic::new(
                    ty.span,
                    "sequence fields are not supported",
                ));
            }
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
            record.transfer &= ty.value.transfer().is_some();
            inputs.push(ty);
            fields.push(field.value);
        }
        let stop = self.next()?;
        let end = stop.span.clone();
        stop.expect(";")?;
        records
            .types
            .insert(path.to_ascii_lowercase(), Type::Record(record));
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
