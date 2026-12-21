use super::{lock::*, *};
use crate::checker::goals::inspect;

const ID: &str = "goal: id ( i32 -- i32 ) using: dup drop T{ 1 id -> 1 }T ; law: same ( x i32 -- i32 ) x id x = ;";
#[test]
fn lock_identity_and_integrity() {
    let fingerprint = |s: &str| identity(&inspect(s).unwrap(), 0);
    let (spec, vocab) = fingerprint(ID);
    assert_eq!(fingerprint(&format!(": unrelated ( -- ) ; {ID}")).0, spec);
    assert_ne!(fingerprint(&ID.replace("x =", "x <>")).0, spec);
    assert_ne!(
        fingerprint(&ID.replace("using:", "loops: allow using:")).0,
        spec
    );
    let f = ": h ( i32 -- i32 ) ; goal: g ( i32 -- i32 ) using: h ;";
    let changed = f.replace("i32 -- i32 ) ;", "-- i32 ) 1 ;");
    assert_eq!(fingerprint(f).0, fingerprint(&changed).0);
    assert_ne!(fingerprint(f).1, fingerprint(&changed).1);
    let body = r#""hi | ü" drop"#;
    let entry = Entry::record(
        "id",
        body,
        (spec, vocab),
        Provenance {
            proposer: "replay".into(),
            attempts: 1,
            rounds: 1,
            prompt: crate::packages::lockfile::digest("a"),
            unix_seconds: 0,
        },
        [1, 1, 0],
    );
    let lock = Lock::from([("id".into(), entry)]);
    let saved = encode(&lock).unwrap();
    assert_eq!(decode(&saved).unwrap()["id"].body, body);
    for bad in [
        saved.replace("hi", "Hi"),
        saved.replace("kforth-solve", "kforth-lock"),
        format!("{saved}{}\n", saved.lines().nth(1).unwrap()),
    ] {
        assert!(decode(&bad).is_err());
    }
}
