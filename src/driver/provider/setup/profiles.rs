//! Only validated profile fields and key variable names enter the project file.
use super::super::{Config, valid_model};
use kforth::packages::project::publish_text_edit;
use std::{
    collections::BTreeMap,
    env, fs,
    io::{self, Read},
    path::Path,
};

pub(super) const FILE: &str = "kforth.solve.toml";
const OPENAI: &str = "https://api.openai.com/v1";
const ANTHROPIC: &str = "https://api.anthropic.com/v1";

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Service {
    Local,
    OpenAi,
    Anthropic,
}

impl Service {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Local => "lmstudio",
            Self::OpenAi => "openai",
            Self::Anthropic => "anthropic",
        }
    }
    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Local => "LM_STUDIO_KEY",
            Self::OpenAi => "OPENAI_API_KEY",
            Self::Anthropic => "ANTHROPIC_API_KEY",
        }
    }
    fn wire(self) -> &'static str {
        if self == Self::Anthropic {
            "anthropic"
        } else {
            "openai"
        }
    }
    pub(super) fn base(self, port: u16) -> String {
        match self {
            Self::Local => format!("http://127.0.0.1:{port}/v1"),
            Self::OpenAi => OPENAI.into(),
            Self::Anthropic => ANTHROPIC.into(),
        }
    }
    pub(super) fn endpoint(self, port: u16) -> String {
        format!(
            "{}/{}",
            self.base(port),
            if self == Self::Anthropic {
                "messages"
            } else {
                "chat/completions"
            }
        )
    }
    pub(super) fn has_key(self) -> bool {
        env::var_os(self.key()).is_some_and(|k| !k.is_empty())
    }
    pub(super) fn key_status(self) -> String {
        format!(
            "{} {}",
            self.key(),
            if self.has_key() { "set" } else { "missing" }
        )
    }
    pub(super) fn hosted(s: &str) -> Result<Self, String> {
        match s {
            "openai" => Ok(Self::OpenAi),
            "anthropic" => Ok(Self::Anthropic),
            _ => Err("Choose openai or anthropic for an account listing.".into()),
        }
    }
}

#[derive(Clone)]
pub(super) struct Profile {
    pub(super) service: Service,
    pub(super) model: String,
    pub(super) name: String,
    pub(super) status: &'static str,
}

impl Profile {
    pub(super) fn new(service: Service, model: &str, status: &'static str) -> Self {
        let name = if service == Service::Local && !model.is_empty() {
            format!("local-{}", model.replace(['/', ':', '.'], "-"))
        } else {
            service.label().into()
        };
        Self {
            service,
            model: model.into(),
            name,
            status,
        }
    }
    pub(super) fn table(&self, port: u16) -> Result<String, String> {
        if !valid_model(&self.model) {
            return Err(
                "Enter the exact model ID (letters, numbers, / : - . or _, up to 128 bytes)."
                    .into(),
            );
        }
        if self.name.is_empty()
            || self.name.len() > 140
            || !self
                .name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
        {
            return Err("Use letters, digits, hyphens or underscores for the profile name.".into());
        }
        let service = self.service;
        let options = match service {
            Service::Local => "legacy_max_tokens = true\n",
            _ => "omit_temperature = true\n",
        };
        Ok(format!(
            "[models.{}]\nprovider = \"{}\"\nendpoint = \"{}\"\nmodel = \"{}\"\nkey_env = \"{}\"\nrepl_max_tokens = 2048\n{options}",
            self.name,
            service.wire(),
            service.endpoint(port),
            self.model,
            service.key()
        ))
    }
    fn guidance(&self) -> String {
        let s = self.service;
        let hint = match (s, s.has_key()) {
            (_, true) => "The key variable is present in this process.",
            (Service::Local, false) => {
                "For a server with authentication off, export LM_STUDIO_KEY=local-demo. Otherwise set it privately to your LM Studio token."
            }
            (Service::OpenAi, false) => {
                "Create or retrieve an API key at platform.openai.com/api-keys and set OPENAI_API_KEY privately."
            }
            (Service::Anthropic, false) => {
                "Create or retrieve an API key in the Claude Console and set ANTHROPIC_API_KEY privately."
            }
        };
        format!("{} · {}\n{hint}", self.name, s.key_status())
    }

    fn pin(&self, port: u16) -> String {
        let s = self.service;
        format!(
            "{} {} {} {}",
            s.wire(),
            s.endpoint(port),
            self.model,
            s.key()
        )
    }
}

pub(super) fn hosted_presets() -> [Profile; 2] {
    [
        Profile::new(Service::OpenAi, "gpt-5.5", "preset · access unverified"),
        Profile::new(
            Service::Anthropic,
            "claude-sonnet-4-6",
            "preset · access unverified",
        ),
    ]
}

fn read_existing(path: &Path) -> Result<Option<String>, String> {
    let meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    if !meta.is_file() {
        return Err(format!("{FILE} must be a regular file."));
    }
    let mut text = String::new();
    fs::File::open(path)
        .and_then(|f| f.take(4097).read_to_string(&mut text))
        .map_err(|_| format!("Cannot read {FILE}."))?;
    if text.len() > 4096 {
        return Err(format!("{FILE} exceeds the 4096-byte configuration limit."));
    }
    Ok(Some(text))
}

pub(super) fn save(
    dir: &Path,
    profiles: &[Profile],
    port: u16,
    defaults: bool,
) -> Result<String, String> {
    let path = dir.join(FILE);
    let old = read_existing(&path)?;
    let mut text = old.clone().unwrap_or_default();
    let existing = if text
        .lines()
        .all(|l| l.trim().is_empty() || l.trim_start().starts_with('#'))
    {
        BTreeMap::new()
    } else {
        match toml::from_str::<Config>(&text) {
            Ok(Config::Named { models }) => models,
            Ok(Config::Flat(_)) => {
                return Err("Existing flat profile preserved. To use named profiles, put [models.original] above its settings first.".into());
            }
            Err(_) => {
                return Err(format!(
                    "Correct the invalid {FILE} before adding profiles."
                ));
            }
        }
    };
    let mut added = vec![];
    let mut kept = vec![];
    let mut reviewed = Vec::new();
    for p in profiles {
        let table = p.table(port)?;
        if let Some(cfg) = existing.get(&p.name) {
            if !defaults {
                return Err(format!(
                    "Profile {} already exists. Choose a different profile name.",
                    p.name
                ));
            }
            kept.push(p.name.clone());
            if cfg.provider.name() == p.service.wire()
                && cfg.key_env == p.service.key()
                && cfg.model == p.model
                && cfg.endpoint == p.service.endpoint(port)
            {
                reviewed.push(p);
            }
            continue;
        }
        if added.contains(&p.name) {
            return Err("Two detected models have the same suggested profile name. Add them individually under distinct names.".into());
        }
        reviewed.push(p);
        if !text.is_empty() {
            text.push_str("\n\n")
        }
        text.push_str(&table);
        added.push(p.name.clone());
    }
    if !added.is_empty() {
        if text.len() > 4096 {
            return Err("Profiles exceed 4096 bytes. Add individual models instead.".into());
        }
        toml::from_str::<Config>(&text).map_err(|_| "Invalid combined provider configuration.")?;
        publish_text_edit(&path, old.as_deref(), &text).map_err(|e| e.to_string())?;
    }
    let summary = format!(
        "Added {} profile(s) to {}{}{}.",
        added.len(),
        path.display(),
        if added.is_empty() {
            String::new()
        } else {
            format!(" ({})", added.join(", "))
        },
        if kept.is_empty() {
            String::new()
        } else {
            format!(". Kept existing {}", kept.join(", "))
        }
    );
    let mut sections = vec![summary];
    if !reviewed.is_empty() {
        sections.extend(reviewed.iter().map(|p| p.guidance()));
        let pins = reviewed
            .iter()
            .map(|p| p.pin(port))
            .collect::<Vec<_>>()
            .join("\n");
        sections.push(format!(
            "Review each line and keep the models you trust. This export replaces the shell’s list. Include any earlier entries you want to keep, then launch kforth from this shell.\nexport KFORTH_MODEL_TRUST='{pins}'"
        ));
    }
    Ok(sections.join("\n\n"))
}
