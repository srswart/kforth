//! Zed owns worktree trust and process lifetimes. The extension supplies paths,
//! closed library text, and the configuration for an explicit debug launch.
use std::collections::BTreeMap;
use zed::serde_json::{self, json, Value};
use zed::StartDebuggingRequestArgumentsRequest as Kind;
use zed_extension_api as zed;

#[cfg(test)]
mod tests;

struct Kforth;

fn absolute(path: &str) -> bool {
    path.starts_with('/')
        || matches!(
            path.as_bytes(),
            [b'a'..=b'z' | b'A'..=b'Z', b':', b'/' | b'\\', ..]
        )
}

fn binary(root: &str, configured: Option<String>, found: Option<String>) -> zed::Result<String> {
    let path = configured.or(found).ok_or(
        "kforth was not found. Run python3 install.py --zed and restart Zed with kforth on PATH.",
    )?;
    let normalized = path.replace('\\', "/").to_lowercase();
    let root = root.replace('\\', "/").to_lowercase();
    if !absolute(&path)
        || normalized.split('/').any(|s| matches!(s, "." | ".."))
        || normalized.starts_with(&format!("{}/", root.trim_end_matches('/')))
    {
        return Err("Choose an absolute kforth executable outside this worktree.".into());
    }
    Ok(path)
}

// LSP identities must match those sent by Zed, including escapes in directory names.
fn file_uri(root: &str, relative: &str) -> zed::Result<String> {
    if !absolute(root)
        || !relative.ends_with(".kf")
        || relative.contains(['\\', ':', '\0'])
        || relative.split('/').any(|s| matches!(s, "" | "." | ".."))
    {
        return Err(format!(
            "Expected a worktree-relative .kf path, got {relative}"
        ));
    }
    let root = root.replace('\\', "/");
    let path = format!("{}/{relative}", root.trim_end_matches('/'));
    let mut uri = String::from("file://");
    if !path.starts_with('/') {
        uri.push('/');
    }
    for byte in path.bytes() {
        match byte {
            b' '..=b'~' if !b" \"#%<>?`{}".contains(&byte) => uri.push(byte as char),
            _ => uri.push_str(&format!("%{byte:02X}")),
        }
    }
    Ok(uri)
}

fn attachments(
    root: &str,
    text: &str,
    read: impl FnMut(&str) -> zed::Result<String>,
) -> zed::Result<Value> {
    let paths: BTreeMap<String, Vec<String>> =
        serde_json::from_str(text).map_err(|err| format!(".zed/kforth.json: {err}"))?;
    let mut read = read;
    let mut libraries = BTreeMap::new();
    let mut sources = BTreeMap::new();
    let mut bytes = 0;
    for (caller, names) in paths {
        let caller = file_uri(root, &caller)?;
        let mut links = vec![];
        for name in names {
            let uri = file_uri(root, &name)?;
            if !sources.contains_key(&uri) {
                let source = read(&name)?;
                bytes += source.len();
                if bytes > 65536 || sources.len() >= 64 {
                    return Err(
                        "Limit .zed/kforth.json to 64 libraries and 64 KiB of source.".into(),
                    );
                }
                sources.insert(uri.clone(), source);
            }
            links.push(uri);
        }
        libraries.insert(caller, links);
    }
    Ok(json!({"libraries":libraries,"sources":sources}))
}

fn kind(config: &Value) -> zed::Result<Kind> {
    match config["request"].as_str() {
        Some("launch") => Ok(Kind::Launch),
        _ => Err("kforth supports request 'launch' only.".into()),
    }
}

fn launch(config: &Value) -> zed::Result<Value> {
    kind(config)?;
    if !config["program"]
        .as_str()
        .is_some_and(|p| p.ends_with(".kf"))
        || ["target", "mode", "backend"]
            .iter()
            .any(|k| config.get(k).is_some_and(|v| v != "interpreter"))
        || config["noDebug"] == true
    {
        return Err("Launch a saved .kf file with the checked interpreter.".into());
    }
    let mut args = json!({});
    for key in ["program", "cwd", "libraries", "stopOnEntry"] {
        if let Some(value) = config.get(key) {
            args[key] = value.clone();
        }
    }
    Ok(args)
}

impl zed::Extension for Kforth {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        _: &zed::LanguageServerId,
        tree: &zed::Worktree,
    ) -> zed::Result<zed::Command> {
        let settings = zed::settings::LspSettings::for_worktree("kforth", tree)?;
        let path = settings.binary.and_then(|b| b.path);
        Ok(zed::Command {
            command: binary(&tree.root_path(), path, tree.which("kforth"))?,
            args: vec!["lsp".into(), "--stdio".into()],
            env: Default::default(),
        })
    }

    fn language_server_initialization_options(
        &mut self,
        _: &zed::LanguageServerId,
        tree: &zed::Worktree,
    ) -> zed::Result<Option<Value>> {
        let Ok(config) = tree.read_text_file(".zed/kforth.json") else {
            return Ok(None);
        };
        attachments(&tree.root_path(), &config, |p| tree.read_text_file(p)).map(Some)
    }

    fn dap_request_kind(&mut self, _: String, config: Value) -> zed::Result<Kind> {
        kind(&config)
    }

    fn get_dap_binary(
        &mut self,
        _: String,
        task: zed::DebugTaskDefinition,
        path: Option<String>,
        tree: &zed::Worktree,
    ) -> zed::Result<zed::DebugAdapterBinary> {
        let config: Value = serde_json::from_str(&task.config).map_err(|e| e.to_string())?;
        let args = launch(&config)?;
        Ok(zed::DebugAdapterBinary {
            command: Some(binary(&tree.root_path(), path, tree.which("kforth"))?),
            arguments: vec!["dap".into(), "--stdio".into()],
            envs: Default::default(),
            cwd: Some(tree.root_path()),
            connection: None,
            request_args: zed::StartDebuggingRequestArguments {
                configuration: args.to_string(),
                request: Kind::Launch,
            },
        })
    }
}

zed::register_extension!(Kforth);
