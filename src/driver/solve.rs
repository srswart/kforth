use super::{HELP, read, valid};
use kforth::{libraries, packages::project, synth};
use std::{
    ffi::OsString,
    path::Path,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub(super) fn run(args: &[OsString]) -> Result<(), String> {
    let (project, path, rest) = match args {
        [p, dir, rest @ ..] if p == "--project" && valid(dir) => (true, Path::new(dir), rest),
        [file, rest @ ..] if valid(file) => (false, Path::new(file), rest),
        _ => return Err(HELP.into()),
    };
    let mut args = rest.iter().peekable();
    let (mut goal, mut replay, mut offline) = (None, None, false);
    let mut model = None;
    let mut libs = vec![];
    while let Some(flag) = args.next() {
        if flag == "--offline" && !offline {
            offline = true;
            continue;
        }
        if flag == "--model" && model.is_none() {
            model = Some(
                args.next_if(|arg| valid(arg))
                    .map(|arg| arg.to_str().ok_or(HELP))
                    .transpose()?,
            );
            continue;
        }
        let arg = args.next().filter(|s| valid(s)).ok_or(HELP)?;
        match flag.to_str() {
            Some("--goal") if goal.is_none() => goal = Some(arg.to_str().ok_or(HELP)?),
            Some("--replay") if replay.is_none() => replay = Some(Path::new(arg)),
            Some("--lib" | "--stdlib") if !project => libs.push((flag, arg)),
            _ => return Err(HELP.into()),
        }
    }
    if model.is_some() && (offline || replay.is_some()) {
        return Err("--model conflicts with --offline or --replay".into());
    }
    let dir = if project {
        path
    } else {
        path.parent().ok_or(HELP)?
    };
    let lock = dir.join(synth::FILE);
    let previous = synth::read(&lock)?;
    let snapshot = || -> Result<_, String> {
        let (source, pins) = if project {
            let (_, project) = project::open(path)?;
            (
                project.assemble()?.to_string(),
                project.resolution().lock_text().to_owned(),
            )
        } else {
            let files = libs
                .iter()
                .map(|(flag, name)| {
                    if *flag == "--lib" {
                        read(Path::new(name))
                    } else {
                        libraries::standard_module(name.to_str().ok_or(HELP)?)
                            .map(str::to_owned)
                            .ok_or("unknown standard library".into())
                    }
                })
                .collect::<Result<Vec<_>, String>>()?;
            let files = files.iter().map(String::as_str).collect::<Vec<_>>();
            (
                libraries::assemble(&read(path)?, &files)?.to_string(),
                String::new(),
            )
        };
        let replay = replay
            .map(|file| synth::read(file)?.ok_or("missing replay file".to_string()))
            .transpose()?;
        Ok((source, pins, replay))
    };
    let before = snapshot()?;
    let started = Instant::now();
    let cancelled = || started.elapsed() > Duration::from_secs(30);
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_secs();
    let update = if let Some(_profile) = model {
        #[cfg(target_arch = "wasm32")]
        return Err("models require native solve".into());
        #[cfg(not(target_arch = "wasm32"))]
        synth::model::solve(
            &before.0,
            previous.as_deref(),
            goal,
            time,
            cancelled,
            &mut super::provider::Client::open(dir, started, _profile)?,
        )?
    } else {
        synth::solve(
            &before.0,
            previous.as_deref(),
            goal,
            before.2.as_deref(),
            time,
            cancelled,
        )?
    };
    synth::publish(&lock, previous.as_deref(), &update, || {
        if snapshot()? != before || cancelled() {
            return Err("source changed or solve timed out".into());
        }
        Ok(())
    })?;
    println!("{}Saved {}", update.report, lock.display());
    Ok(())
}
