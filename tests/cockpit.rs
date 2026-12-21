#![cfg(not(target_arch = "wasm32"))]
use kforth::{
    repl::cockpit::{Review, run},
    synth::model::{Protocol, Transport},
};
use std::{fs, path::PathBuf};
const GAME: &str = include_str!("../docs/learning/cockpit-bowling/main.kf");
const WRONG: &str = "dup 0< over 10 > or if drop -2 else down @ + down ! 0 then";
struct Lab(PathBuf);
impl Lab {
    fn new(name: &str, source: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("kforth-cockpit-{}-{name}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("main.kf"), source).unwrap();
        kforth::packages::project::starter(&dir).unwrap();
        Self(dir)
    }
    fn review(&self) -> Review {
        Review::open(&self.0).unwrap()
    }
}
impl Drop for Lab {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn saved_and_proposed_are_isolated_and_rechecked_before_publication() {
    let lab = Lab::new("bowling", GAME);
    let mut r = lab.review();
    let word = r.saved.entries.iter().find(|e| e.name == "roll").unwrap();
    assert!(word.calls.contains(&"standing".into()));
    assert!(word.callers.contains(&"after-seven".into()));
    let good = r.original_body(word).unwrap().trim().to_string();
    r.preview("roll", "drop drop".into()).unwrap();
    assert!(r.draft.as_ref().unwrap().checked.is_err());
    assert!(r.activate().is_err());
    r.preview("roll", WRONG.into()).unwrap();
    let proposed = r.draft.as_ref().unwrap().checked.as_ref().unwrap();
    assert!(!proposed.passed);
    for (n, saved, draft) in [
        (4, "[ -2, 7 ]", "[ 0, 11 ]"),
        (3, "[ 0, 10 ]", "[ 0, 10 ]"),
        (4, "[ -2, 7 ]", "[ 0, 11 ]"),
    ] {
        let expression = format!("{n} after-seven down @");
        let obs = run(&r.saved, &expression);
        assert_eq!(obs.outcome, saved);
        assert!(!obs.steps.is_empty());
        assert_eq!(run(proposed, &expression).outcome, draft);
    }
    assert!(r.save().is_err());
    assert_eq!(fs::read_to_string(&r.path).unwrap(), GAME);
    let improved = format!("0 + {good}");
    r.preview("roll", improved.clone()).unwrap();
    r.activate().unwrap();
    assert!(r.trial);
    assert!(lab.review().draft.is_none());
    assert_eq!(fs::read_to_string(&r.path).unwrap(), GAME);
    r.discard();
    assert!(!r.trial);
    r.preview("roll", improved.clone()).unwrap();
    r.save().unwrap();
    let reopened = lab.review();
    let word = reopened
        .saved
        .entries
        .iter()
        .find(|w| w.name == "roll")
        .unwrap();
    assert_eq!(reopened.original_body(word).unwrap().trim(), improved);
    r.preview("roll", good).unwrap();
    fs::write(&r.path, GAME).unwrap();
    assert!(r.save().unwrap_err().contains("changed"));
    assert!(r.draft.is_some());
    assert_eq!(fs::read_to_string(&r.path).unwrap(), GAME);
}
struct Recorded(Option<PathBuf>);
impl Transport for Recorded {
    fn settings(&self) -> (Protocol, &str, u32) {
        (Protocol::Openai, "recorded", 128)
    }
    fn send(&mut self, _: &[u8]) -> Result<Vec<u8>, String> {
        if let Some(path) = &self.0 {
            fs::write(path, format!("{GAME}\n")).unwrap();
        }
        Ok(br#"{"choices":[{"message":{"content":"dup +"},"finish_reason":"stop"}]}"#.to_vec())
    }
}
#[test]
fn generation_previews_a_checked_goal_then_publishes_only_the_solution_lock() {
    let lab = Lab::new("model", GAME);
    let mut r = lab.review();
    let pending = "double-pins";
    assert!(
        r.saved
            .entries
            .iter()
            .any(|e| e.name == pending && e.state == "pending goal")
    );
    assert!(run(&r.saved, "3 double-pins").outcome.contains("unknown"));
    let reply = r
        .request(pending)
        .unwrap()
        .send(&mut Recorded(None), || false)
        .unwrap();
    r.receive(reply).unwrap();
    let rev = r.draft.as_ref().unwrap().checked.as_ref().unwrap();
    assert_eq!(run(rev, "3 double-pins").outcome, "[ 6 ]");
    assert!(!lab.0.join("kforth.solve.lock").exists());
    r.activate().unwrap();
    r.save().unwrap();
    assert_eq!(fs::read_to_string(&r.path).unwrap(), GAME);
    assert_eq!(run(&lab.review().saved, "4 double-pins").outcome, "[ 8 ]");
}
#[test]
fn ignores_a_generation_returning_after_an_external_edit() {
    let lab = Lab::new("stale-model", GAME);
    let mut r = lab.review();
    let reply = r
        .request("double-pins")
        .unwrap()
        .send(&mut Recorded(Some(r.path.clone())), || false)
        .unwrap();
    let err = r.receive(reply).unwrap_err();
    assert!(err.contains("changed"), "{err}");
    assert!(r.draft.is_none());
}

#[test]
fn navigates_qualified_words_and_generated_definitions() {
    let src = r#"
module: Left pub : score ( -- i32 ) 1 ; ;module
module: Right pub : score ( -- i32 ) 2 ; ;module
use: Left use: Right
define: one captures( x i32 ) ( -- i32 ) param x ; 2 make one two
: total ( -- i32 ) Left::score Right::score + two + ;
goal: upcoming ( i32 -- i32 ) using: + T{ 1 upcoming -> 2 }T ;
"#;
    let r = Lab::new("navigation", src).review();
    let get = |name: &str| {
        r.saved
            .entries
            .iter()
            .find(|w| w.name.eq_ignore_ascii_case(name))
            .unwrap()
    };
    assert_eq!(get("two").state, "generated");
    assert_ne!(get("Left::score").site, get("Right::score").site);
    assert!(get("upcoming").body.is_none());
    assert!(get("dup").library);
    assert_eq!(run(&r.saved, "total").outcome, "[ 5 ]");
}

#[test]
fn byte_verdict_keeps_the_first_difference_and_handles_non_text() {
    let r = Lab::new(
        "buffer",
        ": json ( -- Buffer ) r#\"{\"n\":0}\"# string & utf8-bytes nip ;",
    )
    .review();
    let good = run(&r.saved, r#"json => utf8 {"n":0}"#);
    assert_eq!(good.matches, Some(true));
    let bad = run(&r.saved, r#"json => utf8 {"n":1}"#);
    assert_eq!(bad.matches, Some(false));
    assert!(bad.outcome.contains("byte 5: expected 49, actual 48"));
    assert!(
        run(&r.saved, "1 buffer &mut 0 255 b! => utf8 a")
            .outcome
            .contains("binary [255]")
    );
}
