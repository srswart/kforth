//! Keep project selection explicit. No option here is inferred from the cwd.
use super::{HELP, valid};
use kforth::{
    packages::{LockMode, bundle::Project, project},
    repl::Session,
};
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

pub(super) enum Selection<'a> {
    Local(&'a Path),
    Bundle(&'a Path, &'a Path),
}

impl<'a> Selection<'a> {
    pub(super) fn parse(args: &'a [OsString]) -> Option<(Self, &'a [OsString])> {
        match args {
            [flag, dir, rest @ ..] if flag == "--project" && valid(dir) => {
                Some((Self::Local(Path::new(dir)), rest))
            }
            [flag, file, lock, expected, rest @ ..]
                if flag == "--bundle" && lock == "--lock" && valid(file) && valid(expected) =>
            {
                Some((Self::Bundle(Path::new(file), Path::new(expected)), rest))
            }
            _ => None,
        }
    }

    fn open(&self) -> Result<(PathBuf, Project), String> {
        match self {
            Self::Local(dir) => project::open(dir),
            Self::Bundle(file, expected) => {
                Ok((file.to_path_buf(), project::reopen(file, expected)?))
            }
        }
    }

    pub(super) fn run(&self, verb: &str, opts: super::Options) -> Result<(), String> {
        if verb == "repl" {
            let load = || {
                let (path, project) = self.open()?;
                let solutions = if let Self::Local(dir) = self {
                    let source = project.assemble()?;
                    kforth::synth::Solutions::load(&source, &dir.join(kforth::synth::FILE))
                        .map_err(|e| source.render(e, "root"))?
                } else {
                    Default::default()
                };
                Session::from_solutions(&project, &solutions)
                    .map_err(|e| format!("{}: {e}", path.display()))
            };
            let config_dir = match self {
                Self::Local(dir) => dir,
                Self::Bundle(_, _) => Path::new("."),
            };
            return super::terminal::run(load()?, Some(&load), config_dir)
                .map_err(|e| e.to_string());
        }
        let (path, project) = self.open()?;
        let source = project.assemble()?;
        let key = match self {
            Self::Local(dir) => dir,
            Self::Bundle(file, _) => file,
        };
        super::finish(verb, &path, key, &source, opts)
    }
}

fn setup_starter_models(_dir: &Path) {
    #[cfg(not(target_arch = "wasm32"))]
    if let Err(e) = super::provider::setup::starter(_dir) {
        eprintln!(
            "Project created. Model setup needs attention: {e}. Run kforth model setup from the project."
        );
    }
}

pub(super) fn manage(args: &[OsString]) -> Result<(), String> {
    let starter_dir = match args {
        [action] if action == "init" => Some(Path::new(".")),
        [action, dir] if action == "init" && valid(dir) => Some(Path::new(dir)),
        _ => None,
    };
    if let Some(dir) = starter_dir {
        project::starter(dir)?;
        setup_starter_models(dir);
        println!(
            "Created {}. From the project directory, run kforth test --project . or kforth model setup",
            dir.join("kforth.project").display()
        );
        return Ok(());
    }
    let [action, dir, rest @ ..] = args else {
        return Err(HELP.into());
    };
    if action == "inspect"
        && let Some((Selection::Bundle(file, lock), [])) = Selection::parse(&args[1..])
    {
        print!("{}", project::reopen(file, lock)?.resolution().lock_text());
        return Ok(());
    }
    if !valid(dir) {
        return Err(HELP.into());
    }
    let dir = Path::new(dir);
    match (action.to_str(), rest) {
        (Some("init"), [caller]) if valid(caller) => {
            project::init(dir, caller.to_str().ok_or(HELP)?)?;
            setup_starter_models(dir);
            Ok(())
        }
        (Some("add"), args) => {
            let (files, direct) = match args {
                [flag, files @ ..] if flag == "--dependency" => (files, false),
                _ => (args, true),
            };
            if files.is_empty() || !files.iter().all(valid) {
                return Err(HELP.into());
            }
            let names = files
                .iter()
                .map(|x| x.to_str().ok_or(HELP))
                .collect::<Result<Vec<_>, _>>()?;
            project::add(dir, &names, direct)
        }
        (Some("bundle"), [out]) if valid(out) => project::pack(dir, Path::new(out)),
        (Some(action @ ("lock" | "update" | "inspect")), []) => {
            let mode = match action {
                "lock" => LockMode::Create,
                "update" => LockMode::Update,
                _ => LockMode::Locked,
            };
            let (caller, graph) = project::resolve(dir, mode)?;
            if action == "inspect" && caller.try_exists().map_err(|e| e.to_string())? {
                let (_, project) = project::open(dir)?;
                let source = project.assemble()?;
                let render = |e| source.render(e, "root");
                if kforth::synth::has_goals(&source).map_err(render)? {
                    kforth::synth::Solutions::load(&source, &dir.join(kforth::synth::FILE))
                        .map_err(render)?
                        .verify(&source)
                        .map_err(render)?;
                }
            }
            print!("{}", graph.lock_text());
            Ok(())
        }
        _ => Err(HELP.into()),
    }
}
