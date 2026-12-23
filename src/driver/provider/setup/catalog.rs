//! Catalog requests use built-in routes, independent of project configuration.
use super::super::{Client, valid_model};
use super::{Profile, Service};
use serde_json::Value;
use std::{collections::BTreeMap, env, time::Duration};

fn listing(request: ureq::RequestBuilder<ureq::typestate::WithoutBody>) -> Result<Value, String> {
    let mut reply = request
        .call()
        .map_err(|_| "Could not reach the model server.")?;
    if reply.status() != 200 {
        return Err(format!(
            "Model listing returned HTTP {}.",
            reply.status().as_u16()
        ));
    }
    let bytes = reply
        .body_mut()
        .with_config()
        .limit(512 * 1024)
        .read_to_vec()
        .map_err(|_| "Model listing is unreadable or too large.")?;
    serde_json::from_slice(&bytes).map_err(|_| "Invalid model listing.".into())
}

fn compatible_ids(doc: &Value) -> Result<Vec<String>, String> {
    let rows = doc["data"]
        .as_array()
        .ok_or("Expected a data array in the model listing.")?;
    let mut ids: Vec<_> = rows
        .iter()
        .filter_map(|r| r["id"].as_str())
        .filter(|s| valid_model(s))
        .map(str::to_owned)
        .collect();
    ids.sort();
    ids.dedup();
    Ok(ids)
}

pub(super) fn local_models(port: u16) -> Result<Vec<Profile>, String> {
    let agent = Client::agent(true, Duration::from_secs(2))?;
    let base = format!("http://127.0.0.1:{port}");
    let mut ids = BTreeMap::new();
    let native = listing(agent.get(format!("{base}/api/v1/models"))).and_then(|doc| {
        for m in doc["models"].as_array().ok_or("Expected a models array.")? {
            if let Some(id) = m["key"].as_str().filter(|s| valid_model(s)) {
                let embedding = m["type"] == "embedding";
                if !embedding && m["type"] != "llm" {
                    continue;
                }
                let instances = m["loaded_instances"].as_array().into_iter().flatten();
                let mut loaded = false;
                for instance in instances {
                    let name = instance["id"].as_str().unwrap_or(id);
                    if valid_model(name) {
                        ids.insert(
                            name.to_owned(),
                            if embedding { "embedding" } else { "loaded" },
                        );
                        loaded = true;
                    }
                }
                if embedding {
                    ids.insert(id.to_owned(), "embedding");
                } else if !loaded {
                    ids.entry(id.to_owned())
                        .or_insert("downloaded · load in LM Studio before use");
                }
            }
        }
        Ok(())
    });
    let compat =
        listing(agent.get(format!("{base}/v1/models"))).and_then(|doc| compatible_ids(&doc));
    match compat {
        Ok(models) => {
            for id in models {
                let state = ids.entry(id).or_insert("advertised");
                if state.starts_with("downloaded") {
                    *state = "advertised";
                }
            }
        }
        Err(e) if native.is_err() => return Err(e),
        _ => {}
    }
    Ok(ids
        .into_iter()
        .filter(|(_, state)| *state != "embedding")
        .map(|(id, state)| Profile::new(Service::Local, &id, state))
        .collect())
}

// An account lookup is a separate user action. Neither URL nor key name comes from project files.
pub(super) fn account_models(service: Service) -> Result<Vec<Profile>, String> {
    let key = env::var(service.key()).map_err(|_| format!("{} is missing.", service.key()))?;
    if key.is_empty() || key.len() > 1024 || !key.bytes().all(|b| b.is_ascii_graphic()) {
        return Err("Invalid key variable.".into());
    }
    let agent = Client::agent(false, Duration::from_secs(8))?;
    let req = agent.get(format!("{}/models", service.base(0)));
    let req = match service {
        Service::OpenAi => req.header("Authorization", format!("Bearer {key}")),
        Service::Anthropic => req
            .header("x-api-key", &key)
            .header("anthropic-version", "2023-06-01"),
        Service::Local => return Err("Use local discovery for LM Studio.".into()),
    };
    Ok(compatible_ids(&listing(req)?)?
        .into_iter()
        .map(|id| Profile::new(service, &id, "account listing · choose a chat model"))
        .collect())
}
