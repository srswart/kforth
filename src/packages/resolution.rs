//! Choose one version per reachable package from an explicit local catalog.
use super::{Input, Package, Requirement, lockfile, manifest::version, ownership};
use crate::{
    Diagnostic,
    libraries::{self, module_key},
    syntax,
};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

#[derive(Debug)]
pub struct Resolution {
    packages: Vec<Package>,
    pub(crate) hidden: BTreeSet<String>,
    lock: String,
}

impl Resolution {
    /// Selected packages in ascending package name order.
    pub fn packages(&self) -> &[Package] {
        &self.packages
    }
    pub fn lock_text(&self) -> &str {
        &self.lock
    }

    /// Assemble the checked snapshot. Only public modules of direct roots
    /// can be imported by the caller or its own inline modules.
    pub fn assemble<'a>(&'a self, caller: &'a str) -> Result<libraries::Source<'a>, String> {
        let source = assemble(&self.packages, caller)?;
        let start = source.len() - caller.len();
        let parsed =
            syntax::parse_input(&source, true).map_err(|err| source.render(err, "root"))?;
        check_imports(&self.hidden, &parsed.names, start).map_err(|e| source.render(e, "root"))?;
        Ok(source)
    }
}

pub(crate) fn check_imports(
    hidden: &BTreeSet<String>,
    names: &syntax::Namespaces,
    start: usize,
) -> Result<(), Diagnostic> {
    if let Some((span, _)) = names
        .imports_after(start)
        .filter(|(_, name)| hidden.contains(*name))
        .min_by_key(|(span, _)| span.start)
    {
        let error = Diagnostic::new(span, "only public modules of direct packages are visible");
        return Err(error);
    }
    Ok(())
}

fn assemble<'a>(packages: &'a [Package], caller: &'a str) -> Result<libraries::Source<'a>, String> {
    let sources: Vec<_> = packages
        .iter()
        .flat_map(|p| p.sources.iter().map(String::as_str))
        .collect();
    libraries::assemble(caller, &sources)
}

/// Resolve from scratch in memory. Use `lock` to persist or enforce a selection.
pub fn resolve<P: AsRef<Path>>(roots: &[&str], paths: &[P]) -> Result<Resolution, String> {
    select(roots, paths, None)
}

pub(super) fn select<P: AsRef<Path>>(
    roots: &[&str],
    paths: &[P],
    pins: Option<&BTreeMap<&str, &str>>,
) -> Result<Resolution, String> {
    if (roots.is_empty() && !paths.is_empty()) || paths.len() > 128 || roots.len() > 128 {
        return Err("supply at least one root and at most 128 roots and manifests".into());
    }
    let inputs = paths
        .iter()
        .map(|p| Input::open(p.as_ref()))
        .collect::<Result<Vec<_>, _>>()?;
    select_inputs(roots, inputs, pins, Input::into_package)
}

pub(super) fn select_inputs<'a>(
    roots: &[&str],
    mut inputs: Vec<Input<'a>>,
    pins: Option<&BTreeMap<&str, &str>>,
    mut load: impl FnMut(Input<'a>) -> Result<Package, String>,
) -> Result<Resolution, String> {
    let roots: BTreeSet<_> = roots.iter().copied().collect();
    inputs.sort_by_cached_key(|input| {
        let m = &input.manifest;
        (m.name.clone(), Reverse(version(&m.version).unwrap()))
    });
    for pair in inputs.windows(2) {
        let a = &pair[0].manifest;
        let b = &pair[1].manifest;
        if a.name == b.name && a.version == b.version {
            return Err(format!(
                "duplicate package {} {} in {} and {}",
                a.name,
                a.version,
                pair[0].path.display(),
                pair[1].path.display()
            ));
        }
    }
    // Locked checks can only see the recorded candidate for each package.
    if let Some(pins) = pins {
        inputs.retain(|p| {
            pins.get(p.manifest.name.as_str()).copied() == Some(p.manifest.version.as_str())
        });
    }
    let mut selected = BTreeMap::new();
    let mut budget = 4096;
    choose(&roots, &inputs, &mut selected, &mut budget)?;
    let indices: BTreeSet<_> = selected.into_values().map(|pick| pick.index).collect();
    let packages = inputs
        .into_iter()
        .enumerate()
        .filter(|(i, _)| indices.contains(i))
        .map(|(_, input)| load(input))
        .collect::<Result<Vec<_>, _>>()?;
    // Also check intra-package import cycles before committing a lock.
    assemble(&packages, "")?;
    let lock = lockfile::render(&roots, &packages)?;
    let mut hidden = BTreeSet::new();
    for package in &packages {
        let m = &package.manifest;
        for module in &m.modules {
            if !module.public || !roots.contains(m.name.as_str()) {
                hidden.insert(module_key(&module.name));
            }
        }
    }
    Ok(Resolution {
        packages,
        hidden,
        lock,
    })
}

struct Pick {
    index: usize,
    route: String,
}

type Selection<'a> = BTreeMap<&'a str, Pick>;

// Recompute demands from the current choices so a rejected branch never
// leaves behind a requirement on a package used only by that branch.
fn choose<'a>(
    roots: &BTreeSet<&'a str>,
    inputs: &'a [Input<'_>],
    selected: &mut Selection<'a>,
    budget: &mut usize,
) -> Result<(), String> {
    let mut needs: BTreeMap<&str, Vec<(&str, &Requirement)>> = BTreeMap::new();
    for pick in selected.values() {
        for dep in &inputs[pick.index].manifest.requires {
            needs.entry(&dep.name).or_default().push((&pick.route, dep));
        }
    }
    for (&name, requests) in &needs {
        if let Some(pick) = selected.get(name)
            && !compatible(&inputs[pick.index], requests)
        {
            return Err(conflict(name, requests));
        }
    }
    let next = roots
        .iter()
        .copied()
        .chain(needs.keys().copied())
        .find(|name| !selected.contains_key(name));
    let Some(name) = next else {
        check_cycles(inputs, selected)?;
        return ownership(selected.values().map(|p| &inputs[p.index]));
    };
    let requests = needs.remove(name).unwrap_or_default();
    let route = if roots.contains(name) {
        name.to_string()
    } else {
        format!("{} -> {name}", requests[0].0)
    };
    let choices: Vec<_> = inputs
        .iter()
        .enumerate()
        .filter(|(_, input)| input.manifest.name == name && compatible(input, &requests))
        .map(|(index, _)| index)
        .collect();
    if choices.is_empty() {
        return Err(conflict(name, &requests));
    }
    drop(needs);
    let mut failure = None;
    for index in choices {
        *budget -= 1;
        selected.insert(
            name,
            Pick {
                index,
                route: route.clone(),
            },
        );
        match choose(roots, inputs, selected, budget) {
            Ok(()) => return Ok(()),
            Err(_) if *budget == 0 => return Err("package resolution reached 4096 choices".into()),
            Err(e) => {
                failure.get_or_insert(e);
            }
        }
        selected.remove(name);
    }
    Err(failure.unwrap())
}

fn compatible(input: &Input<'_>, requests: &[(&str, &Requirement)]) -> bool {
    requests.iter().all(|(_, dep)| {
        dep.accepts(&input.manifest.version)
            && dep.modules.iter().all(|requested| {
                input
                    .manifest
                    .modules
                    .iter()
                    .any(|owned| owned.public && requested.value.eq_ignore_ascii_case(&owned.name))
            })
    })
}

fn conflict(name: &str, requests: &[(&str, &Requirement)]) -> String {
    let mut message = format!("no compatible version of {name}");
    for (path, dep) in requests {
        message.push_str(&format!("\n  {path} -> {name} {} for", dep.version));
        for m in &dep.modules {
            message.push(' ');
            message.push_str(&m.value);
        }
    }
    message
}

fn check_cycles(inputs: &[Input<'_>], selected: &Selection<'_>) -> Result<(), String> {
    fn visit<'a>(
        name: &'a str,
        inputs: &'a [Input<'_>],
        selected: &Selection<'_>,
        stack: &mut Vec<&'a str>,
        done: &mut BTreeSet<&'a str>,
    ) -> Result<(), String> {
        if done.contains(name) {
            return Ok(());
        }
        if stack.contains(&name) {
            return Err(format!("package cycle: {} -> {name}", stack.join(" -> ")));
        }
        stack.push(name);
        for dep in &inputs[selected[name].index].manifest.requires {
            visit(&dep.name, inputs, selected, stack, done)?;
        }
        stack.pop();
        done.insert(name);
        Ok(())
    }
    let mut done = BTreeSet::new();
    for &name in selected.keys() {
        visit(name, inputs, selected, &mut Vec::new(), &mut done)?;
    }
    Ok(())
}
