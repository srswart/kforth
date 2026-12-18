// Included only in generated Wasm modules with output. Neither cell is borrowed
// across a word call. A trap can bypass normal Rust cleanup on this target.
thread_local! {
    static PUBLISHED: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

fn start_output() {
    PUBLISHED.take();
    // Discard tentative bytes left behind if a previous call trapped.
    OUTPUT.take();
}

fn finish_output() {
    PUBLISHED.set(OUTPUT.take().into_text());
}

#[unsafe(no_mangle)]
pub extern "C" fn __kf_output_len() -> usize {
    PUBLISHED.with_borrow(String::len)
}

#[unsafe(no_mangle)]
pub extern "C" fn __kf_output_ptr() -> *const u8 {
    PUBLISHED.with_borrow(|s| {
        if s.is_empty() {
            std::ptr::null()
        } else {
            s.as_ptr()
        }
    })
}
