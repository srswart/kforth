//! Run with `cargo run --locked --example workspace`. No source files are written.
use kforth::tooling::{Encoding, Location, Snapshot, Workspace};

fn show(snapshot: &Snapshot, site: &Location) {
    let text = snapshot.text(&site.file).unwrap();
    let p = site.range.start;
    println!(
        "{} `{}` bytes {:?}, UTF-16 ({}, {})",
        site.file,
        &text[site.span.clone()],
        site.span,
        p.line,
        p.character
    );
}

fn main() {
    let file = "loan-error.kf";
    let disk = include_str!("../tests/fixtures/loan-error.kf");
    let edited = disk.replace('é', "🦀").replace('\n', "\r\n");
    let mut ws = Workspace::new(Encoding::Utf16);
    ws.set_disk(file, disk);
    ws.set_root(file, &[]);
    ws.edit(file, 1, &edited);
    let before = ws.snapshot();
    let result = ws.accept(before.check()).unwrap();
    let error = &result.diagnostics[0];
    println!("{}", error.message);
    show(&before, &error.primary);
    show(&before, error.borrow.as_ref().unwrap());

    ws.edit(file, 2, &edited.replace("drop ;", "swap drop drop ;"));
    let fixed = ws.accept(ws.snapshot().check()).unwrap();
    println!("After repair: {} errors", fixed.diagnostics.len());
    println!(
        "Late report accepted? {}",
        ws.accept(before.check()).is_some()
    );

    ws.close(file);
    let restored = ws.snapshot();
    let result = ws.accept(restored.check()).unwrap();
    show(&restored, result.diagnostics[0].borrow.as_ref().unwrap());
}
