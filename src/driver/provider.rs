//! No network client is constructed except by an explicitly enabled native solve.
use kforth::synth::model::{Protocol, Transport};
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    fs::File,
    io::Read,
    path::Path,
    time::{Duration, Instant},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Settings {
    provider: Protocol,
    endpoint: String,
    model: String,
    key_env: String,
}

#[derive(Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum Config {
    Named { models: BTreeMap<String, Settings> },
    Flat(Settings),
}

pub(super) struct Client {
    config: Settings,
    start: Instant,
    local: bool,
    calls: u8,
    bytes: usize,
}
impl Client {
    pub fn open(dir: &Path, start: Instant, profile: Option<&str>) -> Result<Self, String> {
        let mut text = String::new();
        File::open(dir.join("kforth.solve.toml"))
            .and_then(|f| f.take(4097).read_to_string(&mut text))
            .map_err(|_| "cannot read kforth.solve.toml")?;
        if text.len() > 4096 {
            return Err("oversized kforth.solve.toml".into());
        }
        let config: Config = toml::from_str(&text).map_err(|_| "invalid kforth.solve.toml")?;
        let selected = match profile {
            Some(name) => Some(name.to_owned()),
            None => std::env::var_os("KFORTH_MODEL")
                .map(|s| s.into_string().map_err(|_| "invalid KFORTH_MODEL"))
                .transpose()?,
        };
        let cfg = match (config, selected) {
            (Config::Flat(settings), None) => settings,
            (Config::Named { mut models }, Some(name)) => {
                models.remove(&name).ok_or("unknown model profile")?
            }
            (Config::Named { .. }, None) => {
                return Err("select a named profile with --model NAME or KFORTH_MODEL".into());
            }
            (Config::Flat(_), Some(_)) => return Err("named profile requires [models.NAME]".into()),
        };
        let uri = cfg
            .endpoint
            .parse::<ureq::http::Uri>()
            .map_err(|_| "invalid model endpoint")?;
        let local = uri.host() == Some("127.0.0.1")
            && uri.scheme_str() == Some("http")
            && uri.port_u16().is_some();
        if (!local && uri.scheme_str() != Some("https"))
            || uri.authority().is_none()
            || uri.query().is_some()
            || cfg.endpoint.contains(['@', '#', '\\', '%'])
            || !cfg.endpoint.bytes().all(|b| b.is_ascii_graphic())
            || !cfg.key_env.ends_with("_KEY")
            || !cfg
                .key_env
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
            || cfg.model.is_empty()
            || cfg.model.len() > 128
            || !cfg
                .model
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-._:/".contains(&b))
        {
            return Err(
                "invalid provider settings, require HTTPS or explicit IPv4 loopback".into(),
            );
        }
        // Only an external pin can authorize a particular key for this complete URL.
        let trust = format!(
            "{} {} {} {}",
            cfg.provider.name(),
            cfg.endpoint,
            cfg.model,
            cfg.key_env
        );
        if std::env::var("KFORTH_MODEL_TRUST").as_deref() != Ok(trust.as_str()) {
            return Err(
                "model trust mismatch, check KFORTH_MODEL_TRUST outside the project".into(),
            );
        }
        Ok(Self {
            config: cfg,
            start,
            local,
            calls: 0,
            bytes: 0,
        })
    }
}
impl Transport for Client {
    fn dispatched(&self) -> Option<usize> {
        Some(self.calls.into())
    }
    fn settings(&self) -> (Protocol, &str, u32) {
        (self.config.provider, &self.config.model, 128)
    }
    fn send(&mut self, request: &[u8]) -> Result<Vec<u8>, String> {
        self.bytes += request.len();
        if self.calls >= 8 || self.bytes > 65536 || request.len() > 16384 {
            return Err("model request budget exhausted".into());
        }
        let remaining = Duration::from_secs(30)
            .checked_sub(self.start.elapsed())
            .ok_or("model deadline exceeded")?;
        let cfg = &self.config;
        let key = std::env::var(&cfg.key_env).map_err(|_| "missing model API key")?;
        if !(8..=1024).contains(&key.len()) || !key.bytes().all(|b| b.is_ascii_graphic()) {
            return Err("invalid model credential".into());
        }
        let contains_key = |data: &[u8]| data.windows(key.len()).any(|part| part == key.as_bytes());
        if contains_key(request) {
            return Err("credential in model request".into());
        }
        let mut agent = ureq::Agent::config_builder()
            .timeout_global(Some(remaining.min(Duration::from_secs(12))))
            .max_redirects(0)
            .http_status_as_error(false);
        if self.local {
            agent = agent.proxy(None)
        }
        let http: ureq::Agent = agent.build().into();
        let post = http
            .post(&cfg.endpoint)
            .header("Content-Type", "application/json");
        let post = match cfg.provider {
            Protocol::Openai => post.header("Authorization", format!("Bearer {key}")),
            Protocol::Anthropic => post
                .header("x-api-key", key.as_str())
                .header("anthropic-version", "2023-06-01"),
        };
        self.calls += 1;
        let mut response = post
            .send(request)
            .map_err(|_| "model request failed or timed out")?;
        if response.status() != 200 {
            return Err(format!("model HTTP status {}", response.status().as_u16()));
        }
        let bytes = response
            .body_mut()
            .with_config()
            .limit(65536)
            .read_to_vec()
            .map_err(|_| "invalid or oversized model response")?;
        // Even an escaped echo in a JSON string must never become a stored body.
        let decoded = serde_json::from_slice::<serde_json::Value>(&bytes)
            .map_err(|_| "invalid model JSON")?;
        if contains_key(&bytes) || contains_key(decoded.to_string().as_bytes()) {
            return Err("credential in model response".into());
        }
        Ok(bytes)
    }
}
