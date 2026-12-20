//! Format 1 is data. Only the module names use kforth's token rules.
use crate::{
    Diagnostic, Span,
    libraries::module_key,
    syntax::{self, Spanned},
};
use std::collections::{HashMap, HashSet};

const LANGUAGE: &str = concat!(
    env!("CARGO_PKG_VERSION_MAJOR"),
    ".",
    env!("CARGO_PKG_VERSION_MINOR")
);

#[derive(Debug)]
pub struct Manifest {
    pub name: String,
    pub version: String,
    pub language: String,
    pub modules: Vec<Module>,
    pub requires: Vec<Requirement>,
    pub(super) name_span: Span,
}

#[derive(Debug)]
pub struct Module {
    pub name: String,
    pub path: String,
    pub public: bool,
    pub(super) name_span: Span,
    pub(super) path_span: Span,
}

#[derive(Debug)]
pub struct Requirement {
    pub name: String,
    pub version: String,
    pub modules: Vec<Spanned<String>>,
    pub(super) name_span: Span,
    pub(super) version_span: Span,
}

pub(super) fn package_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_lowercase())
        && name.split('-').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        })
}

pub(super) fn version(value: &str) -> Option<[u32; 3]> {
    let mut parts = value.split('.');
    let mut result = [0; 3];
    for n in &mut result {
        let p = parts.next()?;
        if (p != "0" && p.starts_with('0')) || !p.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        *n = p.parse().ok()?;
    }
    parts.next().is_none().then_some(result)
}

impl Requirement {
    pub(super) fn accepts(&self, release: &str) -> bool {
        let Some(floor) = self.version.strip_prefix('^') else {
            return self.version == release;
        };
        let min = version(floor).unwrap();
        let actual = version(release).unwrap();
        let fixed = match min {
            [0, 0, _] => 3,
            [0, _, _] => 2,
            _ => 1,
        };
        actual >= min && actual[..fixed] == min[..fixed]
    }
}

fn source_path(path: &str) -> bool {
    path.ends_with(".kf")
        && path.split('/').all(|part| {
            !part.is_empty()
                && !part.starts_with('.')
                && !part.ends_with('.')
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_-.".contains(&b))
        })
}

/// Parse one manifest without reading its sources or looking for dependencies.
/// Diagnostic spans refer to the original UTF-8 input, including CRLF and comments.
pub fn parse(text: &str) -> Result<Manifest, Diagnostic> {
    let span = |word: &str| -> Span { text.substr_range(word).unwrap().into() };
    let error = |word: &str, why: &str| Diagnostic::new(span(word), why);
    let missing = |field: &str| Diagnostic::new(text.len()..text.len(), format!("missing {field}"));
    let mut fields = HashMap::new();
    let mut paths = HashSet::new();
    let mut packages = HashSet::new();
    let mut names = HashSet::new();
    let mut claim = |name: &str| {
        if !syntax::valid_module_name(name) {
            return Err(error(name, "invalid module name"));
        }
        if !names.insert(module_key(name)) {
            return Err(error(name, "duplicate module name"));
        }
        Ok(())
    };
    let mut modules = Vec::new();
    let mut requires = Vec::new();
    for line in text.lines() {
        let words: Vec<_> = line.split('#').next().unwrap().split_whitespace().collect();
        match words[..] {
            [] => continue,
            [key @ ("format" | "package" | "version" | "language"), value] => {
                if fields.insert(key, value).is_some() {
                    return Err(error(key, "duplicate field"));
                }
                match key {
                    "format" if value != "1" => {
                        return Err(error(value, "unsupported manifest format"));
                    }
                    "language" if value != LANGUAGE => {
                        return Err(error(
                            value,
                            &format!("expected kforth language {LANGUAGE}"),
                        ));
                    }
                    "package" if !package_name(value) => {
                        return Err(error(value, "invalid package name"));
                    }
                    "version" if version(value).is_none() => {
                        return Err(error(value, "expected version major.minor.patch"));
                    }
                    _ => {}
                }
            }
            [access @ ("public" | "private"), name, path] => {
                claim(name)?;
                if !source_path(path) {
                    return Err(error(path, "expected a normalized relative .kf path"));
                }
                if !paths.insert(path.to_ascii_lowercase()) {
                    return Err(error(path, "duplicate source path"));
                }
                modules.push(Module {
                    name: name.into(),
                    path: path.into(),
                    public: access == "public",
                    name_span: span(name),
                    path_span: span(path),
                });
            }
            ["requires", name, v, ref imports @ ..] if !imports.is_empty() => {
                if !package_name(name) || !packages.insert(name) {
                    return Err(error(name, "invalid or duplicate dependency package"));
                }
                if version(v.strip_prefix('^').unwrap_or(v)).is_none() {
                    return Err(error(v, "expected version X.Y.Z or ^X.Y.Z"));
                }
                for module in imports {
                    claim(module)?;
                }
                requires.push(Requirement {
                    name: name.into(),
                    version: v.into(),
                    modules: imports
                        .iter()
                        .map(|&s| Spanned {
                            value: s.to_owned(),
                            span: span(s),
                        })
                        .collect(),
                    name_span: span(name),
                    version_span: span(v),
                });
            }
            _ => return Err(error(words[0], "unknown or malformed manifest declaration")),
        }
    }
    for key in ["format", "package", "version", "language"] {
        if !fields.contains_key(key) {
            return Err(missing(key));
        }
    }
    let name = fields["package"];
    if let Some(dep) = requires.iter().find(|dep| dep.name == name) {
        return Err(Diagnostic::new(
            dep.name_span.clone(),
            "a package cannot require itself",
        ));
    }
    if !modules.iter().any(|module| module.public) {
        return Err(missing("public module"));
    }
    Ok(Manifest {
        name: name.into(),
        version: fields["version"].into(),
        language: fields["language"].into(),
        modules,
        requires,
        name_span: span(name),
    })
}
