//! What `pubrel propose` reads of a branch: pubdep's account of it, whose
//! lines are the branch's own names, and its manifests and lock. Any of them
//! must give a proposal or an error, never a panic.
#![no_main]

use std::path::Path;

use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;
use pubrel_fuzz::propose::{self, Moved, Package};

#[derive(Arbitrary, Debug)]
struct Input<'a> {
    json: &'a str,
    before: &'a str,
    now: &'a str,
    lost: Vec<String>,
    gained: Vec<String>,
    path: &'a str,
    library: bool,
}

fuzz_target!(|input: Input| {
    let _ = propose::read(input.json);
    let keys = propose::manifest_keys(input.before, input.now).unwrap_or_default();
    let _ = propose::inherited(keys, input.now);
    let _ = propose::asked([input.before, input.now], [input.now, input.before]);
    let _ = propose::outside(input.before, input.now, &[].into());
    let _ = propose::left_out(input.now, Path::new(input.path));
    let _ = propose::spec(input.now);
    let _ = propose::only_read(Path::new(input.path), [input.before]);

    let line = |text: String| format!("pub fn demo::{text}");
    let moved = Moved {
        cublet: "demo".to_owned(),
        code: "own".to_owned(),
        lost: input.lost.into_iter().map(line).collect(),
        gained: input.gained.into_iter().map(line).collect(),
        ..Moved::default()
    };
    let package = Package {
        library: input.library,
        program: !input.library,
        since_base: Some(moved.clone()),
        since_release: Ok(moved),
        others: Vec::new(),
        lower: Vec::new(),
        outside: Vec::new(),
        waiting: Vec::new(),
    };
    // Its own code moved, so something is always asked.
    let proposal = propose::propose(&package, |_| Ok(()));
    assert!(proposal.questions.iter().any(|q| q.name == "code"));
});
