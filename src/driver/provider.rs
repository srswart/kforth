//! Native model generation, profile inspection and explicit provider setup.
pub(super) mod setup;
use kforth::synth::model::{Protocol, Transport, WireOptions};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::File,
    io::Read,
    path::Path,
    time::{Duration, Instant},
};

pub(super) const INTERACTIVE_DEADLINE: Duration = Duration::from_secs(120);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Settings {
    provider: Protocol,
    endpoint: String,
    model: String,
    key_env: String,
    #[serde(default)]
    max_tokens: Option<u32>,
    #[serde(default)]
    repl_max_tokens: Option<u32>,
    #[serde(default)]
    legacy_max_tokens: bool,
    #[serde(default)]
    omit_temperature: bool,
    #[serde(default)]
    prices: Option<Prices>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Prices {
    input_nusd: u32,
    output_nusd: u32,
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
    deadline: Duration,
    request_timeout: Duration,
    calls: u8,
    bytes: usize,
}
fn valid_model(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-._:/".contains(&b))
}

fn read_config(dir: &Path) -> Result<Config, String> {
    let mut text = String::new();
    File::open(dir.join("kforth.solve.toml"))
        .and_then(|f| f.take(4097).read_to_string(&mut text))
        .map_err(|_| "cannot read kforth.solve.toml")?;
    if text.len() > 4096 {
        return Err("oversized kforth.solve.toml".into());
    }
    toml::from_str(&text).map_err(|_| "invalid kforth.solve.toml".into())
}

pub(super) fn named_profiles(dir: &Path) -> Result<Vec<(String, String)>, String> {
    let Config::Named { models } = read_config(dir)? else {
        return Err("use named [models.NAME] entries in kforth.solve.toml".into());
    };
    Ok(models
        .into_iter()
        .map(|(name, m)| (name, m.model))
        .collect())
}

impl Client {
    pub fn open(dir: &Path, start: Instant, profile: Option<&str>) -> Result<Self, String> {
        let client = Self::load(dir, start, profile)?;
        client.check_pin(&client.config.endpoint)?;
        Ok(client)
    }

    pub fn interactive(dir: &Path, start: Instant, profile: Option<&str>) -> Result<Self, String> {
        let mut client = Self::open(dir, start, profile)?;
        client.config.max_tokens = Some(
            client
                .config
                .repl_max_tokens
                .or(client.config.max_tokens)
                .unwrap_or(2048),
        );
        client.deadline = INTERACTIVE_DEADLINE;
        client.request_timeout = client.deadline;
        Ok(client)
    }

    fn load(dir: &Path, start: Instant, profile: Option<&str>) -> Result<Self, String> {
        let config = read_config(dir)?;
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
                return Err("select a named profile explicitly or set KFORTH_MODEL".into());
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
            || !valid_model(&cfg.model)
        {
            return Err(
                "invalid provider settings, require HTTPS or explicit IPv4 loopback".into(),
            );
        }
        if cfg
            .repl_max_tokens
            .is_some_and(|n| !(1..=2048).contains(&n))
        {
            return Err("repl_max_tokens must be in 1..2048".into());
        }
        if !(1..=128).contains(&cfg.max_tokens.unwrap_or(128))
            || (cfg.provider == Protocol::Anthropic && cfg.legacy_max_tokens)
        {
            return Err("incompatible token field or output limit (1..128)".into());
        }
        Ok(Self {
            config: cfg,
            start,
            local,
            deadline: Duration::from_secs(30),
            request_timeout: Duration::from_secs(12),
            calls: 0,
            bytes: 0,
        })
    }
    fn check_pin(&self, endpoint: &str) -> Result<(), String> {
        let cfg = &self.config;
        // Only an external pin can authorize a particular key for this complete URL.
        let trust = format!(
            "{} {} {} {}",
            cfg.provider.name(),
            endpoint,
            cfg.model,
            cfg.key_env
        );
        if !std::env::var("KFORTH_MODEL_TRUST")
            .is_ok_and(|pins| pins.lines().any(|pin| pin == trust))
        {
            return Err(
                "model trust mismatch: KFORTH_MODEL_TRUST needs an exact matching line for this provider, URL, model ID and key variable".into(),
            );
        }
        Ok(())
    }

    fn credential(&self) -> Result<String, String> {
        let key = std::env::var(&self.config.key_env).map_err(|_| "missing model API key")?;
        if !(8..=1024).contains(&key.len()) || !key.bytes().all(|b| b.is_ascii_graphic()) {
            return Err("invalid model credential".into());
        }
        Ok(key)
    }

    fn agent(local: bool, timeout: Duration) -> Result<ureq::Agent, String> {
        let mut agent = ureq::Agent::config_builder()
            .timeout_global(Some(timeout))
            .max_redirects(0)
            .http_status_as_error(false);
        if local {
            agent = agent.proxy(None);
        }
        if !local && let Some(path) = std::env::var_os("SSL_CERT_FILE") {
            use ureq::tls::{PemItem, RootCerts, TlsConfig, parse_pem};
            let pem = std::fs::read(path).map_err(|_| "cannot read SSL_CERT_FILE")?;
            let mut certs = Vec::new();
            for item in parse_pem(&pem) {
                if let PemItem::Certificate(cert) = item.map_err(|_| "invalid SSL_CERT_FILE")? {
                    certs.push(cert);
                }
            }
            if certs.is_empty() {
                return Err("empty CA bundle in SSL_CERT_FILE".into());
            }
            agent = agent.tls_config(
                TlsConfig::builder()
                    .root_certs(RootCerts::from(certs))
                    .build(),
            );
        }
        Ok(agent.build().into())
    }

    fn auth<T>(&self, req: ureq::RequestBuilder<T>, key: &str) -> ureq::RequestBuilder<T> {
        match self.config.provider {
            Protocol::Openai => req.header("Authorization", format!("Bearer {key}")),
            Protocol::Anthropic => req
                .header("x-api-key", key)
                .header("anthropic-version", "2023-06-01"),
        }
    }

    pub fn inspect(dir: &Path, name: &str, probe: bool) -> Result<(), String> {
        let client = Self::load(dir, Instant::now(), Some(name))?;
        let (wire, model, tokens) = client.settings();
        let mut info = json!({"provider":wire.name(), "model":model,
            "generation":client.wire_options().fields(wire, tokens), "model_listed":null});
        if probe {
            let suffix = match wire {
                Protocol::Openai => "/chat/completions",
                Protocol::Anthropic => "/messages",
            };
            let base = client
                .config
                .endpoint
                .strip_suffix(suffix)
                .ok_or("no standard discovery route for this endpoint")?;
            let url = format!("{base}/models");
            client.check_pin(&url)?;
            let key = client.credential()?;
            let req = Self::agent(client.local, Duration::from_secs(12))?.get(&url);
            let mut response = client.auth(req, &key).call().map_err(|err| match err {
                ureq::Error::Io(ref e) => format!("model discovery I/O failure ({:?})", e.kind()),
                ureq::Error::Tls(_) | ureq::Error::Rustls(_) => {
                    "model discovery TLS failure".into()
                }
                ureq::Error::HostNotFound => "model discovery host unresolved".into(),
                _ => "model discovery failed".into(),
            })?;
            if response.status() != 200 {
                return Err(format!(
                    "model discovery HTTP {}",
                    response.status().as_u16()
                ));
            }
            let bytes = response
                .body_mut()
                .with_config()
                .limit(65536)
                .read_to_vec()
                .map_err(|_| "invalid or oversized model listing")?;
            let data: Value =
                serde_json::from_slice(&bytes).map_err(|_| "invalid model listing")?;
            let list = data["data"]
                .as_array()
                .ok_or("incompatible model listing")?;
            if !list.iter().any(|entry| entry["id"].as_str() == Some(model)) {
                return Err("model absent from returned listing".into());
            }
            info["model_listed"] = json!(true);
        }
        println!("{info}");
        Ok(())
    }
}
impl Transport for Client {
    fn wire_options(&self) -> WireOptions {
        WireOptions {
            legacy_max_tokens: self.config.legacy_max_tokens,
            omit_temperature: self.config.omit_temperature,
        }
    }

    fn dispatched(&self) -> Option<usize> {
        Some(self.calls.into())
    }
    fn settings(&self) -> (Protocol, &str, u32) {
        (
            self.config.provider,
            &self.config.model,
            self.config.max_tokens.unwrap_or(128),
        )
    }
    fn send(&mut self, request: &[u8]) -> Result<Vec<u8>, String> {
        self.bytes += request.len();
        if self.calls >= 8 || self.bytes > 65536 || request.len() > 16384 {
            return Err("model request budget exhausted".into());
        }
        let remaining = self
            .deadline
            .checked_sub(self.start.elapsed())
            .ok_or("model deadline exceeded")?;
        let cfg = &self.config;
        let key = self.credential()?;
        let contains_key = |data: &[u8]| data.windows(key.len()).any(|part| part == key.as_bytes());
        if contains_key(request) {
            return Err("credential in model request".into());
        }
        let http = Self::agent(self.local, remaining.min(self.request_timeout))?;
        let post = self.auth(
            http.post(&cfg.endpoint)
                .header("Content-Type", "application/json"),
            &key,
        );
        self.calls += 1;
        let result = (|| -> Result<_, String> {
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
            Ok((bytes, decoded))
        })();
        let decoded = result.as_ref().ok().map(|(_, decoded)| decoded);
        let usage = decoded.map(|v| &v["usage"]);
        let (input_key, output_key) = match cfg.provider {
            Protocol::Openai => ("prompt_tokens", "completion_tokens"),
            Protocol::Anthropic => ("input_tokens", "output_tokens"),
        };
        let input = usage.and_then(|u| u[input_key].as_u64());
        let output = usage.and_then(|u| u[output_key].as_u64());
        let fee = cfg.prices.as_ref().and_then(|prices| {
            input?
                .checked_mul(u64::from(prices.input_nusd))?
                .checked_add(output?.checked_mul(u64::from(prices.output_nusd))?)
        });
        let returned = decoded.and_then(|v| v["model"].as_str()).filter(|s| {
            s.len() <= 128
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-._:/".contains(&b))
        });
        let (wire, model, tokens) = self.settings();
        let event = json!({"event":"model_request","call":self.calls,"endpoint":cfg.endpoint,
            "provider":wire.name(),"model":model,"returned_model":returned,
            "generation":self.wire_options().fields(wire,tokens),"prompt_sha256":format!("{:x}", Sha256::digest(request)),
            "input_tokens":input,"output_tokens":output,"estimated_nusd":fee});
        let line = event.to_string();
        if !contains_key(line.as_bytes()) {
            eprintln!("{line}");
        }
        result.map(|(bytes, _)| bytes)
    }
}
