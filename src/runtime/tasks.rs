// Included verbatim in standalone programs. No interpreter or host objects
// belong in this module.
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed},
};

type ResultOf<T> = Result<T, &'static str>;

#[derive(Default)]
struct Budget {
    instructions: AtomicUsize,
    text: AtomicUsize,
    transfers: AtomicUsize,
    started: AtomicUsize,
    live: AtomicUsize,
    cancelled: AtomicBool,
}

thread_local! {
    static CURRENT: std::cell::RefCell<Arc<Budget>> = Default::default();
}

pub fn begin() {
    CURRENT.set(Arc::default());
}

fn charge(counter: &AtomicUsize, n: usize, limit: usize, message: &'static str) -> ResultOf<()> {
    counter
        .try_update(Relaxed, Relaxed, |used| {
            used.checked_add(n).filter(|&v| v <= limit)
        })
        .map(|_| ())
        .map_err(|_| message)
}

pub fn tick() -> ResultOf<()> {
    CURRENT.with_borrow(|b| {
        if b.cancelled.load(Relaxed) {
            return Err("task cancelled");
        }
        charge(&b.instructions, 1, 100_000, "instruction budget exceeded")
    })
}

pub fn text(n: usize) -> ResultOf<()> {
    CURRENT.with_borrow(|b| charge(&b.text, n, 4 << 20, "text budget exceeded"))
}

pub fn transfer(n: usize) -> ResultOf<()> {
    CURRENT.with_borrow(|b| charge(&b.transfers, n, 1 << 20, "task transfer budget exceeded"))
}

pub struct Job<'s, T> {
    budget: Arc<Budget>,
    wait: Option<Box<dyn FnOnce() -> ResultOf<T> + 's>>,
}

impl<T> Job<'_, T> {
    pub fn join(mut self) -> ResultOf<T> {
        self.wait.take().unwrap()()
    }
}

impl<T> Drop for Job<'_, T> {
    fn drop(&mut self) {
        if let Some(wait) = self.wait.take() {
            self.budget.cancelled.store(true, Relaxed);
            let _ = wait();
        }
        self.budget.live.fetch_sub(1, Relaxed);
    }
}

pub fn start<'s, T: Send + 's>(
    work: impl FnOnce() -> ResultOf<T> + Send + 's,
) -> ResultOf<Job<'s, T>> {
    let budget = CURRENT.with_borrow(Arc::clone);
    charge(&budget.started, 1, 64, "submission task limit exceeded")?;
    charge(&budget.live, 1, 8, "live task limit exceeded")?;
    let value = work();
    Ok(Job {
        budget,
        wait: Some(Box::new(move || value)),
    })
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    #[test]
    fn overlap_and_select_by_handle_in_both_orders() {
        for order in [[0, 1], [1, 0]] {
            begin();
            let (events, seen) = mpsc::channel();
            let mut jobs = Vec::new();
            let mut gates = Vec::new();
            for n in 0..2 {
                let (release, gate) = mpsc::channel();
                gates.push(release);
                let ready = events.clone();
                jobs.push(
                    start(move || {
                        ready.send((n, std::thread::current().id())).unwrap();
                        gate.recv_timeout(Duration::from_secs(3))
                            .map_err(|_| "no overlap")?;
                        Ok((n + 1) * (n + 1) * 100)
                    })
                    .unwrap(),
                );
            }
            let first = seen.recv().unwrap();
            let second = seen.recv().unwrap();
            assert_ne!(first.1, second.1);
            for i in order {
                gates[i].send(()).unwrap();
                let job = jobs.remove(if jobs.len() == 2 { i } else { 0 });
                assert_eq!(job.join(), Ok((i + 1) * (i + 1) * 100));
            }
        }
    }
}
