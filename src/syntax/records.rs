//! Records and sequences are declared in source order. Store the short canonical spelling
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
    pub(crate) keyed: bool,
    pub(crate) weight: u8,
}

fn canonical_name(bytes: &[u8; 50]) -> &str {
    let n = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    std::str::from_utf8(&bytes[..n]).unwrap()
}

impl SequenceType {
    pub fn name(&self) -> &str {
        canonical_name(&self.name)
    }
}

impl RecordType {
    pub fn name(&self) -> &str {
        canonical_name(&self.name)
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
            "module, type and field names need a letter, then letters, digits or _, up to 24 bytes",
        ));
    }
    Ok(())
}

impl<'a> Parser<'a> {
    fn type_name(
        &mut self,
        records: &Records,
        kind: &str,
    ) -> Result<(Spanned<&'a str>, String), Diagnostic> {
        let name = self.name()?;
        label(&name)?;
        let key = name.value.to_ascii_lowercase();
        let path = records.names.path(&name);
        if records.types.contains_key(&path.to_ascii_lowercase())
            || matches!(key.as_str(), "buffer" | "string" | "i32" | "image" | "str")
        {
            return Err(Diagnostic::new(
                name.span,
                format!("duplicate or reserved {kind} type"),
            ));
        }
        Ok((name, path))
    }

    pub(super) fn sequence(
        &mut self,
        records: &mut Records,
        keyed: bool,
    ) -> Result<Definition<'a>, Diagnostic> {
        let kind = if keyed { "map" } else { "sequence" };
        let (name, path) = self.type_name(records, kind)?;
        let item = self.next()?.ty(records)?;
        let weight = match item.value {
            Type::I32 | Type::String => 1,
            Type::Record(r) => r.size,
            _ => {
                return Err(Diagnostic::new(
                    item.span,
                    format!("{kind} element must be i32, String or a record"),
                ));
            }
        };
        let stop = self.next()?;
        let end = stop.span.clone();
        stop.expect(";")?;
        let mut seq = SequenceType {
            name: [0; 50],
            keyed,
            // The first cell of a map entry owns its key.
            weight: weight + u8::from(keyed),
        };
        seq.name[..path.len()].copy_from_slice(path.as_bytes());
        let ty = Type::Sequence(seq);
        records.types.insert(path.to_ascii_lowercase(), ty);
        let span = name.span.clone();
        Ok(Definition {
            spec: Default::default(),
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

    pub(super) fn enumeration(
        &mut self,
        records: &mut Records,
    ) -> Result<Definition<'a>, Diagnostic> {
        let (name, path) = self.type_name(records, "enum")?;
        let mut variants = Vec::new();
        let mut seen = HashSet::new();
        // Share the nominal aggregate identity and bounded layout accounting.
        // Worker transfer requires a separately qualified wire representation.
        let mut layout = RecordType {
            name: [0; 50],
            size: 1,
            copy: true,
            transfer: false,
        };
        layout.name[..path.len()].copy_from_slice(path.as_bytes());
        let end = loop {
            let field = self.next()?;
            if field.value == ";" && !variants.is_empty() {
                break field.span;
            }
            label(&field)?;
            if !seen.insert(field.value.to_ascii_lowercase()) {
                return Err(Diagnostic::new(field.span, "duplicate enum variant"));
            }
            if variants.len() >= 32 {
                return Err(Diagnostic::new(field.span, "enum exceeds 32 variants"));
            }
            self.next_token(false)?.expect("(")?;
            let first = self.next()?;
            let payload = if first.value == ")" {
                None
            } else {
                let ty = first.ty(records)?;
                if matches!(ty.value, Type::Sequence(_)) {
                    return Err(Diagnostic::new(
                        ty.span,
                        "collection payloads are not supported",
                    ));
                }
                self.next()?.expect(")")?;
                layout.copy &= ty.value.is_copy();
                let width = match ty.value {
                    Type::Record(r) => r.size,
                    _ => 1,
                };
                layout.size = layout.size.max(1 + width);
                if layout.size > 64 {
                    return Err(Diagnostic::new(ty.span, "enum layout exceeds 64 values"));
                }
                Some(ty.value)
            };
            variants.push(super::Variant {
                name: field.value,
                payload,
            });
        };
        let ty = Type::Record(layout);
        records.types.insert(path.to_ascii_lowercase(), ty);
        let output = Some(Spanned {
            value: ty,
            span: name.span.clone(),
        });
        Ok(Definition {
            spec: Default::default(),
            form: Form::Enum(variants),
            declaration: None,
            exported: false,
            name,
            inputs: vec![],
            output,
            body: vec![],
            end,
        })
    }

    pub(super) fn record(&mut self, records: &mut Records) -> Result<Definition<'a>, Diagnostic> {
        let (name, path) = self.type_name(records, "record")?;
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
                    "sequence and map fields are not supported",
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
            spec: Default::default(),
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
