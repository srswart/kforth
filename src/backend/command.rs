// Included in native and WASI programs that can write output.
fn publish(result: i32) {
    use std::io::Write;
    let text = OUTPUT.take().into_text();
    if text.is_empty() {
        println!("{result}");
    } else {
        let mut stdout = std::io::stdout().lock();
        stdout.write_all(text.as_bytes()).expect("program output");
        stdout.flush().expect("program output");
        eprintln!("result: {result}");
    }
}
