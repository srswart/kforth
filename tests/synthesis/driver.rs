//! Line-oriented research helper. Only the parent can supply completions.
#[cfg(not(target_arch = "wasm32"))]
mod native {
    use kforth::synth::{
        model::{Protocol, Transport},
        study,
    };
    use serde_json::{Value, json};
    use std::io::{self, BufRead, Write};
    fn receive() -> Option<Value> {
        let text = io::stdin().lock().lines().next()?.ok()?;
        serde_json::from_str(&text).ok()
    }
    fn send(v: Value) {
        println!("{v}");
        io::stdout().flush().unwrap();
    }
    struct Pipe<'a> {
        model: &'a str,
        left: u8,
        previous: Vec<u8>,
    }
    impl Transport for Pipe<'_> {
        fn settings(&self) -> (Protocol, &str, u32) {
            (Protocol::Openai, self.model, 48)
        }
        fn send(&mut self, request: &[u8]) -> Result<Vec<u8>, String> {
            if self.left == 0 || request == self.previous {
                return Err("trial cap".into());
            }
            self.previous = request.to_owned();
            self.left -= 1;
            send(json!({"request":std::str::from_utf8(request).unwrap()}));
            match receive() {
                Some(v) if !v.is_null() => Ok(serde_json::to_vec(&v).unwrap()),
                _ => Err("transport failed".into()),
            }
        }
    }
    fn execute(r: &Value) -> Result<Value, String> {
        let arg = |k: &str| r[k].as_str().ok_or("missing argument");
        let s = arg("source")?;
        match arg("action")? {
            "score" => Ok(json!(study::score(s, arg("body")?, arg("oracle")?)?)),
            "verify" => Ok(json!(study::verify(s, arg("body")?)?)),
            "search" => {
                let condition = arg("condition")?;
                study::search(
                    s,
                    condition,
                    &mut Pipe {
                        model: arg("model")?,
                        previous: vec![],
                        left: if condition == "B" { 1 } else { 8 },
                    },
                )
            }
            _ => Err("unknown trial operation".into()),
        }
    }
    pub fn run() {
        while let Some(r) = receive() {
            send(match execute(&r) {
                Ok(v) => json!({"result":v}),
                Err(e) => json!({"error":e}),
            });
        }
    }
}
fn main() {
    #[cfg(not(target_arch = "wasm32"))]
    native::run();
}
