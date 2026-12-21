#[cfg(test)]
mod tests {
    use super::*;
    use crate::checker::goals::inspect;
    use serde_json::json;
    const SOURCE: &str = ": private ( -- i32 ) 914716 ; goal: bump ( i32 -- i32 ) \"add seven\" using: + T{ 0 ( secret ) bump -> 7 }T T{ 819431 bump -> 819438 }T T{ 10 bump -> 17 }T ;";
    #[test]
    fn protocols_share_only_public_fields() {
        let p = inspect(SOURCE).unwrap();
        let req = Request::new(&p, 0);
        let a = Protocol::Openai.encode(&req, "trial", 32).unwrap();
        let b = Protocol::Anthropic.encode(&req, "trial", 32).unwrap();
        let a: Value = serde_json::from_slice(&a).unwrap();
        let b: Value = serde_json::from_slice(&b).unwrap();
        assert_eq!(a["messages"][0]["content"], b["system"]);
        assert_eq!(a["messages"][1], b["messages"][0]);
        for private in ["secret", "914716", "819431", "819438", "private"] {
            assert!(!a.to_string().contains(private));
        }
        for field in ["add seven", "10 bump", "vocabulary", "if removes", "i32"] {
            assert!(a.to_string().contains(field), "{field}");
        }
    }
    #[test]
    fn framing_is_strict() {
        for text in [
            "7 +",
            "7 +\n8 +",
            ": f 7 + ;",
            "```",
            "7 + ;",
            "\\ prose",
            "7 +\r",
            "7 +\u{0}",
        ] {
            for (provider, data) in [
                (
                    Protocol::Openai,
                    json!({"choices":[{"message":{"content":text},"finish_reason":"stop"}]}),
                ),
                (
                    Protocol::Anthropic,
                    json!({"content":[{"type":"text","text":text}],"stop_reason":"end_turn"}),
                ),
            ] {
                assert_eq!(
                    provider.decode(data.to_string().as_bytes()).is_ok(),
                    text == "7 +",
                    "{text}"
                );
            }
        }
        for b in [
            b"garbage".as_slice(),
            b"{}",
            br#"{"choices":[{},{}]}"#,
            &vec![b' '; 65537],
        ] {
            assert!(Protocol::Openai.decode(b).is_err());
        }
    }
}
