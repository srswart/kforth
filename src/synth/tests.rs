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

#[test]
fn seven_stages_and_inconclusive_limits() {
    use Stage::*;
    use gate::*;
    let verify = |s: &str, b: &str| check(&inspect(s).unwrap(), 0, b).map_err(|e| e.stage);
    assert_eq!(verify(ID, ";"), Err(Shape));
    assert_eq!(verify(ID, "drop"), Err(Check));
    assert_eq!(verify(ID, "drop 0"), Err(Examples));
    assert_eq!(
        verify(
            "goal: f ( i32 -- r i32 ) ensures{ r 0> } T{ -1 f -> -1 }T ;",
            ""
        ),
        Err(Contracts)
    );
    assert_eq!(verify(ID, "drop 1"), Err(Laws));
    let mut s = "goal: g ( i32 -- i32 ) ".to_owned();
    for i in 0..3 {
        s += &format!("T{{ {i} g -> {} }}T ", usize::from(hidden(3).contains(&i)));
    }
    assert_eq!(verify(&(s + ";"), "drop 0"), Err(Withheld));
    assert_eq!(verify(ID, ""), Ok([1, 1, 0]));
    let prog = inspect(ID).unwrap();
    let bad = with_direct(&prog, 0, "", |_, _| {
        Ok(vec![crate::Observation::Stack(vec![123])])
    })
    .unwrap_err();
    assert_eq!(bad.stage, Agreement);
    assert!(bad.reason.contains("divergence"));
    let busy = "goal: spin ( -- ) loops: allow T{ spin -> trap }T ;";
    assert!(
        check(&inspect(busy).unwrap(), 0, "begin 0 until")
            .unwrap_err()
            .inconclusive
    );
    assert!(
        with_direct(&prog, 0, "", |_, _| Err("fuel limit".into()))
            .unwrap_err()
            .inconclusive
    );
}
