//! Shared model setup dialogue for the native command and cockpit.
mod catalog;
mod profiles;
use super::valid_model;
use catalog::{account_models, local_models};
use profiles::{FILE, Profile, Service, hosted_presets, save};
use std::{
    ffi::OsString,
    io::{self, Write},
    path::Path,
};

#[derive(PartialEq)]
enum Step {
    Choose,
    Model,
    Name,
    Review,
    Done,
}

pub(crate) struct Wizard {
    step: Step,
    port: u16,
    choices: Vec<Profile>,
    defaults: Vec<Profile>,
    selected: Vec<Profile>,
    bulk: bool,
    notice: String,
}

impl Wizard {
    pub(crate) fn new(port: u16) -> Self {
        let (mut choices, notice) = match local_models(port) {
            Ok(rows) if rows.is_empty() => (
                rows,
                format!(
                    "LM Studio on port {port} lists no chat models. Download or load a model, or enter its ID manually."
                ),
            ),
            Ok(rows) => (rows, format!("LM Studio on 127.0.0.1:{port}")),
            Err(e) => (
                vec![],
                format!(
                    "LM Studio on port {port}: {e} Start its Developer server, check the port, or enter the model ID manually."
                ),
            ),
        };
        let mut defaults = choices.clone();
        let hosted = hosted_presets();
        defaults.extend(hosted.iter().filter(|p| p.service.has_key()).cloned());
        choices.push(Profile::new(Service::Local, "", "enter a local model ID"));
        choices.extend(hosted);
        Self {
            step: Step::Choose,
            port,
            choices,
            defaults,
            selected: vec![],
            bulk: false,
            notice,
        }
    }

    pub(crate) fn saved_profile(&self) -> Option<&str> {
        (self.step == Step::Done && !self.bulk).then(|| self.selected[0].name.as_str())
    }

    pub(crate) fn prompt(&self) -> &'static str {
        match self.step {
            Step::Choose => "Model setup · choose a number or command",
            Step::Model => "Exact model ID",
            Step::Name => "Project profile name",
            Step::Review => "Save these model profiles? Enter yes",
            Step::Done => "Model setup complete · Enter returns",
        }
    }
    pub(crate) fn initial(&self) -> String {
        match self.step {
            Step::Model => self.selected[0].model.clone(),
            Step::Name => self.selected[0].name.clone(),
            _ => String::new(),
        }
    }
    pub(crate) fn menu(&self) -> Vec<(String, String)> {
        if self.step != Step::Choose {
            return vec![];
        }
        let mut rows = vec![(
            "defaults".into(),
            "Add detected local models and hosted presets with a key".into(),
        )];
        rows.extend(self.choices.iter().enumerate().map(|(i, p)| {
            (
                (i + 1).to_string(),
                format!(
                    "{}  {}  · {} · {}",
                    p.service.label(),
                    p.model,
                    p.status,
                    p.service.key_status()
                ),
            )
        }));
        for s in [Service::OpenAi, Service::Anthropic] {
            rows.push((
                format!("list {}", s.label()),
                format!("Read account model catalog · {}", s.key_status()),
            ));
        }
        rows
    }

    pub(crate) fn body(&self) -> String {
        match self.step {
            Step::Choose => format!(
                "{}\n{} · {} · {}\nEnter a number or provider name to customize a model. Enter port NUMBER to change the local port. Hosted catalog lookups send the provider key to its official /v1/models endpoint.",
                self.notice, Service::Local.key_status(), Service::OpenAi.key_status(), Service::Anthropic.key_status()
            ),
            Step::Model => {
                let p = &self.selected[0];
                format!("{} · {}\nEndpoint: {}\nUse the model ID reported by the server or provider. Accept the suggested ID or replace it.", p.status, p.service.key_status(), p.service.endpoint(self.port))
            }
            Step::Name => "Choose the short name to select in the cockpit or pass to .ai. Give each model its own profile name.".into(),
            Step::Review => self.selected.iter().map(|p| p.table(self.port).expect("validated profile")).collect::<Vec<_>>().join("\n"),
            Step::Done => self.notice.clone(),
        }
    }

    // Returns true when the user exits. Both interfaces use these transitions and the same writer.
    pub(crate) fn enter(&mut self, dir: &Path, line: &str) -> Result<bool, String> {
        let line = line.trim();
        match self.step {
            Step::Choose if line == "defaults" => {
                if self.defaults.is_empty() {
                    return Err(
                        "No detected defaults. Choose a provider and enter a model ID.".into(),
                    );
                }
                self.bulk = true;
                self.selected = self.defaults.clone();
                self.step = Step::Review;
            }
            Step::Choose if let Some(service) = line.strip_prefix("list ") => {
                let service = Service::hosted(service)?;
                let rows = account_models(service)?;
                self.choices
                    .retain(|p| p.service != service || !p.status.starts_with("account listing"));
                self.notice = format!(
                    "{} returned {} model IDs on its catalog page.",
                    service.label(),
                    rows.len()
                );
                self.choices.extend(rows);
            }
            Step::Choose if let Some(port) = line.strip_prefix("port ") => {
                *self = Self::new(parse_port(port)?);
            }
            Step::Choose => {
                let profile = line
                    .parse::<usize>()
                    .ok()
                    .and_then(|n| n.checked_sub(1))
                    .and_then(|n| self.choices.get(n))
                    .or_else(|| {
                        self.choices.iter().find(|p| {
                            p.service.label() == line
                                && (p.service != Service::Local || p.model.is_empty())
                        })
                    })
                    .ok_or("Enter a listed number, defaults, list PROVIDER, or port NUMBER.")?;
                self.selected = vec![profile.clone()];
                self.bulk = false;
                self.step = Step::Model;
            }
            Step::Model => {
                if !valid_model(line) {
                    return Err(
                        "Enter a valid model ID (for example the ID shown by LM Studio).".into(),
                    );
                }
                self.selected[0].model = line.into();
                self.step = Step::Name;
            }
            Step::Name => {
                self.selected[0].name = line.into();
                self.selected[0].table(self.port)?;
                self.step = Step::Review;
            }
            Step::Review => {
                if line != "yes" {
                    return Err("Type yes to write the reviewed profiles, or cancel.".into());
                }
                match save(dir, &self.selected, self.port, self.bulk) {
                    Ok(result) => {
                        self.notice = result;
                        self.step = Step::Done;
                    }
                    Err(e) => {
                        if !self.bulk {
                            self.step = Step::Name;
                        }
                        return Err(e);
                    }
                }
            }
            Step::Done => return Ok(true),
        }
        Ok(false)
    }
}

fn parse_port(s: &str) -> Result<u16, String> {
    s.parse::<u16>()
        .ok()
        .filter(|p| *p != 0)
        .ok_or_else(|| "Use a local port from 1 to 65535.".into())
}

pub(crate) fn starter(dir: &Path) -> Result<(), String> {
    if dir.join(FILE).try_exists().map_err(|e| e.to_string())? {
        return Ok(());
    }
    let profiles: Vec<_> = hosted_presets()
        .into_iter()
        .filter(|p| p.service.has_key())
        .collect();
    if !profiles.is_empty() {
        println!("{}", save(dir, &profiles, 1234, true)?);
    }
    Ok(())
}

pub(crate) fn cli(args: &[OsString]) -> Result<(), String> {
    let mut dir = Path::new(".");
    let mut port = 1234;
    let mut defaults = false;
    let mut list = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--defaults") if !defaults => defaults = true,
            Some("--project") => dir = Path::new(args.next().ok_or("--project needs a directory")?),
            Some("--port") => {
                port = parse_port(
                    args.next()
                        .and_then(|s| s.to_str())
                        .ok_or("--port needs a number")?,
                )?
            }
            Some("--list") if list.is_none() => {
                list = Some(Service::hosted(
                    args.next()
                        .and_then(|s| s.to_str())
                        .ok_or("--list needs openai or anthropic")?,
                )?)
            }
            _ => return Err("See kforth model setup --help.".into()),
        }
    }
    if let Some(service) = list {
        if defaults {
            return Err("Use --list or --defaults separately.".into());
        }
        for p in account_models(service)? {
            println!("{}", p.model);
        }
        return Ok(());
    }
    let mut wizard = Wizard::new(port);
    if defaults {
        wizard.enter(dir, "defaults")?;
        wizard.enter(dir, "yes")?;
        println!("{}", wizard.body());
        return Ok(());
    }
    loop {
        println!("\n{}\n{}", wizard.prompt(), wizard.body());
        if wizard.step == Step::Done {
            return Ok(());
        }
        for (value, label) in wizard.menu() {
            println!("{value}   {label}");
        }
        let initial = wizard.initial();
        if !initial.is_empty() {
            println!("Suggested: {initial} (Enter accepts)");
        }
        print!("> ");
        io::stdout().flush().map_err(|e| e.to_string())?;
        let mut input = String::new();
        if io::stdin()
            .read_line(&mut input)
            .map_err(|e| e.to_string())?
            == 0
            || input.trim() == "cancel"
        {
            return Ok(());
        }
        if let Err(error) = wizard.enter(
            dir,
            if input.trim().is_empty() {
                &initial
            } else {
                input.trim()
            },
        ) {
            eprintln!("{error}");
        }
    }
}
