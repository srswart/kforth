//! Explicitly supplied local source packages.
pub mod bundle;
pub(crate) mod lockfile;
mod manifest;
pub mod project;
mod resolution;
pub use lockfile::{LockMode, lock};
pub use manifest::{Manifest, Module, Requirement, parse};
pub(crate) use resolution::check_imports;
pub use resolution::{Resolution, resolve};

use crate::{Diagnostic, Span, libraries::module_key, syntax};
use std::{
    collections::{HashMap, HashSet},
    fs,
    io::{self, Read},
    path::Path,
};

#[derive(Debug)]
pub struct Package {
    pub manifest: Manifest,
    /// Exact bytes read before parsing, retained for lock and bundle verification.
    pub manifest_text: String,
    /// Source text in manifest declaration order.
    pub sources: Vec<String>,
}

const LIMIT: u64 = 64 * 1024;

// Keep the original manifest text until the last ownership check can report a site.
struct Input<'a> {
    path: &'a Path,
    text: String,
    manifest: Manifest,
}

impl<'a> Input<'a> {
    fn open(path: &'a Path) -> Result<Self, String> {
        let text = read(path, LIMIT).map_err(|e| format!("{}:1:1: {e}", path.display()))?;
        Self::from_text(path, text)
    }

    fn from_text(path: &'a Path, text: String) -> Result<Self, String> {
        let manifest = parse(&text).map_err(|e| e.render(&path.to_string_lossy(), &text))?;
        Ok(Self {
            path,
            text,
            manifest,
        })
    }

    fn into_package(self) -> Result<Package, String> {
        let absolute = self
            .path
            .canonicalize()
            .map_err(|e| format!("{}: {e}", self.path.display()))?;
        let dir = absolute.parent().unwrap();
        self.load_with(dir, |module, limit| {
            read_source(dir, &module.path, limit).map_err(|e| e.to_string())
        })
    }

    fn error(&self, span: &Span, message: impl Into<String>) -> String {
        Diagnostic::new(span.clone(), message).render(&self.path.to_string_lossy(), &self.text)
    }

    fn load_with(
        self,
        dir: &Path,
        mut read: impl FnMut(&Module, u64) -> Result<String, String>,
    ) -> Result<Package, String> {
        let mut allowed = HashSet::new();
        for module in &self.manifest.modules {
            allowed.insert(module_key(&module.name));
        }
        for dep in &self.manifest.requires {
            allowed.extend(dep.modules.iter().map(|m| module_key(&m.value)));
        }
        let mut remaining = LIMIT;
        let mut sources = Vec::new();
        for module in &self.manifest.modules {
            let path = dir.join(&module.path);
            let source = read(module, remaining).map_err(|e| self.error(&module.path_span, e))?;
            remaining -= source.len() as u64;
            let header = syntax::library_header(&source)
                .map_err(|e| e.render(&path.to_string_lossy(), &source))?;
            if !header.name.value.eq_ignore_ascii_case(&module.name) {
                return Err(Diagnostic::new(
                    header.name.span,
                    format!(
                        "expected module {} declared by {}",
                        module.name,
                        self.path.display()
                    ),
                )
                .render(&path.to_string_lossy(), &source));
            }
            for import in header.imports {
                if !allowed.contains(&module_key(import.value)) {
                    return Err(Diagnostic::new(
                        import.span,
                        format!("undeclared module in package {}", self.manifest.name),
                    )
                    .render(&path.to_string_lossy(), &source));
                }
            }
            sources.push(source);
        }
        Ok(Package {
            manifest: self.manifest,
            manifest_text: self.text,
            sources,
        })
    }
}

// Input paths already have portable, normal components. Check the actual
// directory entries too, including links in the middle of a source path.
fn read_source(root: &Path, relative: &str, limit: u64) -> io::Result<String> {
    let mut path = root.to_owned();
    for part in relative.split('/') {
        path.push(part);
        if fs::symlink_metadata(&path)?.is_symlink() {
            return Err(io::Error::other(
                "symbolic links are not allowed in source paths",
            ));
        }
    }
    let resolved = path.canonicalize()?;
    if !resolved.starts_with(root) {
        return Err(io::Error::other("source path escapes package directory"));
    }
    read(&resolved, limit)
}

fn read(path: &Path, limit: u64) -> io::Result<String> {
    read_bounded(path, limit, "package exceeds 64 KiB")
}

fn read_bounded(path: &Path, limit: u64, too_large: &'static str) -> io::Result<String> {
    let meta = fs::symlink_metadata(path)?;
    if !meta.is_file() {
        return Err(io::Error::other(
            "expected a regular file, no symbolic links",
        ));
    }
    let mut text = String::new();
    fs::File::open(path)?
        .take(limit + 1)
        .read_to_string(&mut text)?;
    if text.len() as u64 > limit {
        return Err(io::Error::other(too_large));
    }
    Ok(text)
}

fn ownership<'a>(inputs: impl Iterator<Item = &'a Input<'a>> + Clone) -> Result<(), String> {
    let mut versions = HashMap::new();
    let mut owners = HashMap::new();
    for input in inputs.clone() {
        let manifest = &input.manifest;
        if versions
            .insert(manifest.name.as_str(), manifest.version.as_str())
            .is_some()
        {
            return Err(input.error(&manifest.name_span, "duplicate package"));
        }
        for module in &manifest.modules {
            if let Some((previous, _)) = owners.insert(
                module_key(&module.name),
                (manifest.name.as_str(), module.public),
            ) {
                return Err(input.error(
                    &module.name_span,
                    format!("duplicate module owned by {previous} and {}", manifest.name),
                ));
            }
        }
    }
    for input in inputs {
        for dep in &input.manifest.requires {
            let Some(&version) = versions.get(dep.name.as_str()) else {
                return Err(input.error(&dep.name_span, "missing dependency package"));
            };
            if !dep.accepts(version) {
                return Err(input.error(
                    &dep.version_span,
                    format!("requires version {}, supplied {version}", dep.version),
                ));
            }
            for module in &dep.modules {
                let name = &module.value;
                if owners.get(&module_key(name)).copied() != Some((dep.name.as_str(), true)) {
                    return Err(input.error(
                        &module.span,
                        format!("{name} is not a public module of {}", dep.name),
                    ));
                }
            }
        }
    }
    Ok(())
}

/// Check one explicitly supplied set of local packages. All dependencies must
/// already be present. Returns the packages in input order without running code.
pub fn load<P: AsRef<Path>>(paths: &[P]) -> Result<Vec<Package>, String> {
    let inputs = paths
        .iter()
        .map(|path| Input::open(path.as_ref()))
        .collect::<Result<Vec<_>, _>>()?;
    ownership(inputs.iter())?;
    inputs.into_iter().map(Input::into_package).collect()
}
