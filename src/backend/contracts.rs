// Included in instrumented Rust programs. The host reads one-based byte sites
// after a trap. Zero means that this trap did not come from a contract.
thread_local! {
    static SITE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static CALL: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn clear_failure() {
    SITE.set(0);
    CALL.set(0);
}

fn record_call(offset: usize) {
    if SITE.get() != 0 && CALL.get() == 0 {
        CALL.set(offset + 1);
    }
}

fn __kf_contract() -> usize {
    SITE.get()
}

fn __kf_call() -> usize {
    CALL.get()
}
