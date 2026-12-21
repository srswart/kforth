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
            model: None,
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

#[test]
fn replay_redacts_and_ranks() {
    use propose::*;
    let s = "goal: g ( i32 -- i32 ) using: drop dup T{ 1 g -> 0 }T T{ 7819223 g -> 2099773 }T T{ 2 g -> 0 }T ;";
    let mut requests = vec![];
    let mut replay = |req: &Request| {
        requests.push(serde_json::to_string(req).unwrap());
        Ok(vec!["drop 0".to_string()])
    };
    let failure = search(&inspect(s).unwrap(), 0, &mut replay, 0, || false).unwrap_err();
    assert_eq!(requests.len(), 8);
    assert!(
        requests
            .iter()
            .all(|r| !r.contains("7819223") && !r.contains("2099773"))
    );
    assert!(requests[1].contains("Withheld"));
    assert!(failure.contains("8 attempts"));
    let mut r = Replay::new(vec![vec!["dup drop".into(), "".into(), " ".into()]]);
    let found = search(&inspect(ID).unwrap(), 0, &mut r, 0, || false).unwrap();
    assert_eq!(found.entry.body, "");
    assert_eq!(found.trace.len(), 3);
    let mut huge = Replay::new(vec![vec!["".into(); 513]]);
    assert!(search(&inspect(ID).unwrap(), 0, &mut huge, 0, || false).is_err());
}

const LIMIT: &str = include_str!("../../examples/goal.kf");
#[test]
fn enumerate_balanced_bodies_in_order() {
    use enumerate::Enumeration;
    use propose::search;
    let p = inspect(LIMIT).unwrap();
    for _ in 0..2 {
        let answer = search(&p, 0, &mut Enumeration::new(&p, 0), 0, || false).unwrap();
        assert_eq!(answer.entry.body, ">r max r> min");
        assert_eq!(answer.entry.passed, [2, 1, 1]);
    }
    let p = inspect("goal: id ( i32 -- i32 ) using: >r r> drop T{ 1 id -> 2 }T ;").unwrap();
    let bodies = Enumeration::new(&p, 0).collect::<Vec<_>>();
    assert!(bodies.contains(&">r r> >r r> >r r>".into()));
    assert!(bodies.contains(&">r r>".into()));
    assert!(
        bodies
            .windows(2)
            .all(|w| w[0].split_whitespace().count() <= w[1].split_whitespace().count())
    );
    assert!(
        search(&p, 0, &mut Enumeration::new(&p, 0), 0, || false)
            .unwrap_err()
            .contains("exhausted")
    );
}

#[test]
fn verify_locks_even_when_effects_match() {
    let s = ": twice ( i32 -- i32 ) dup + ; goal: g ( i32 -- i32 ) using: twice T{ 7 g -> 14 }T ;";
    let p = inspect(s).unwrap();
    let found =
        propose::search(&p, 0, &mut enumerate::Enumeration::new(&p, 0), 0, || false).unwrap();
    let saved = encode(&Lock::from([("g".into(), found.entry)])).unwrap();
    let solutions = Solutions::open(s, Some(&saved)).unwrap();
    let module = solutions.verify(s).unwrap();
    assert_eq!(module.run_tests().unwrap().passed, 1);
    for changed in [s.replace("dup +", "1+"), s.replace("14", "16")] {
        let err = solutions.verify(&changed).unwrap_err();
        assert!(err.message.contains("--goal g"), "{err:?}");
    }
    for bad in [None, Some("garbage")] {
        let e = Solutions::open(s, bad)
            .and_then(|l| l.verify(s).map(drop))
            .unwrap_err();
        assert!(e.message.contains("--goal g"));
    }
}

#[test]
fn overloads_and_return_states_keep_possible_bodies() {
    let owner = r#"goal: bytes ( String -- i32 ) using: & len nip T{ "hé" string bytes -> 3 }T ;"#;
    let p = inspect(owner).unwrap();
    assert_eq!(
        propose::search(&p, 0, &mut enumerate::Enumeration::new(&p, 0), 0, || false)
            .unwrap()
            .entry
            .body,
        "& len nip"
    );
    // Compare all 1 + 3 + ... + 3^6 choices with ordinary checking.
    let p = inspect("goal: g ( i32 -- i32 ) using: >r r> drop T{ 1 g -> 1 }T ;").unwrap();
    let mut exhaustive = vec![];
    for depth in 0..=6 {
        for mut i in 0..3_usize.pow(depth) {
            let mut tokens = vec![];
            for _ in 0..depth {
                tokens.push([">r", "r>", "drop"][i % 3]);
                i /= 3;
            }
            let text = tokens.join(" ");
            if crate::check(&format!(": f ( i32 -- i32 ) {text} ;")).is_ok() {
                exhaustive.push(text);
            }
        }
    }
    exhaustive.sort();
    let mut actual = enumerate::Enumeration::new(&p, 0).collect::<Vec<_>>();
    actual.sort();
    assert_eq!(actual, exhaustive);
}

#[test]
fn interrupted_or_racing_publication_preserves_the_prior_revision() {
    let dir = std::env::temp_dir().join(format!("kf-revision-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join(FILE);
    let update = solve(ID, None, None, None, 0, || false).unwrap();
    assert!(solve(ID, None, None, None, 0, || true).is_err());
    publish(&path, None, &update, || Ok(())).unwrap();
    let second = solve(ID, Some(&update.lock), None, None, 1, || false).unwrap();
    assert!(
        publish(&path, Some(&update.lock), &second, || Err(
            "source changed".into()
        ))
        .is_err()
    );
    assert_eq!(read(&path).unwrap().as_deref(), Some(update.lock.as_str()));
    publish(&path, Some(&update.lock), &second, || Ok(())).unwrap();
    assert!(publish(&path, Some(&update.lock), &update, || Ok(())).is_err());
    assert_eq!(read(&path).unwrap().unwrap(), second.lock);
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
fn reject_incomplete_or_unpublishable_specifications() {
    let invalid =
        "goal: f ( i32 -- i32 ) using: 1+ T{ 3 f -> 4 }T ; test: bad T{ 2 unknown -> 2 }T ;";
    assert!(solve(invalid, None, None, None, 0, || false).is_err());
    let owner =
        "goal: f ( String -- String ) using: dup drop T{ \"é\" string f & len nip -> 2 }T ;";
    assert!(
        solve(owner, None, None, Some("dup drop"), 0, || false)
            .err()
            .unwrap()
            .contains("Check")
    );
    let annotated = "goal: f ( i32 -- i32 ) using: 1+ T{ 3 f -> 4 }T ;";
    for body in [
        "1+ ;",
        "goal: z",
        "[ 1 ]",
        "make x",
        "compiler:",
        "' f execute",
        "1+ \\ comment",
    ] {
        assert!(
            solve(annotated, None, None, Some(body), 0, || false).is_err(),
            "{body}"
        );
    }
    let named = "module: M pub goal: f ( i32 -- i32 ) using: 1+ T{ 3 f -> 4 }T ; ;module use: M law: ok ( v i32 -- i32 ) v M::f v 1+ = ;";
    let answer = solve(named, None, Some("m::F"), None, 0, || false).unwrap();
    assert!(answer.lock.contains("m::f"));
    assert!(
        Solutions::open(named, Some(&answer.lock))
            .unwrap()
            .verify(named)
            .is_ok()
    );
}

#[test]
fn replay_can_locate_a_conflicting_candidate_loan_in_a_module() {
    let source = r#"module: M pub goal: g ( String -- String ) using: & swap drop T{ "s" string g & len nip -> 1 }T ; ;module"#;
    let failed = solve(source, None, None, Some("& swap drop"), 0, || false)
        .err()
        .unwrap();
    assert!(
        failed.contains("body byte 7") && failed.contains("loan at byte 0"),
        "{failed}"
    );
}

#[test]
fn frozen_record_selectors_have_their_own_effects() {
    let src = "record: Pair ( left i32 right i32 ) ; goal: sum ( Pair -- i32 ) using: Pair.* + Pair.left T{ 2 5 Pair sum -> 7 }T ;";
    let update = solve(src, None, None, None, 0, || false).unwrap();
    assert!(update.report.contains("+ pair.* +"));
    assert!(
        solve(
            &src.replace("Pair.left", "Pair.missing"),
            None,
            None,
            None,
            0,
            || false
        )
        .is_err()
    );
}
