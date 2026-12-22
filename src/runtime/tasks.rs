// Included verbatim in standalone programs. No interpreter or host objects
// belong in this module.
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::Relaxed},
};

type ResultOf<T> = Result<T, &'static str>;

pub const STEP_LIMIT: usize = 100_000;
pub const TEXT_WORK_LIMIT: usize = 4 << 20;
pub const TRANSFER_LIMIT: usize = 1 << 20;
pub const START_LIMIT: usize = 64;
pub const LIVE_LIMIT: usize = 8;

#[derive(Default)]
struct Budget {
    instructions: AtomicU64,
    #[cfg(test)]
    refills: AtomicUsize,
    command: bool,
    step_limit: Option<u64>,
    text: AtomicUsize,
    transfers: AtomicUsize,
    started: AtomicUsize,
    live: AtomicUsize,
    workers: AtomicUsize,
    limit: usize,
    cancelled: AtomicBool,
}

const REFILL: u64 = 4096;

// A physical execution thread owns its credit. Nested inline work shares the
// same account. A suspended host callback can install a different submission.
#[derive(Default)]
struct Account {
    budget: Arc<Budget>,
    credit: std::cell::Cell<u64>,
}
impl std::ops::Deref for Account {
    type Target = Budget;
    fn deref(&self) -> &Budget {
        &self.budget
    }
}
impl Drop for Account {
    fn drop(&mut self) {
        let unused = self.credit.get();
        if unused != 0 {
            self.instructions.fetch_sub(unused, Relaxed);
        }
    }
}
use std::rc::Rc;
thread_local! {
    static CURRENT: std::cell::RefCell<Rc<Account>> = Default::default();
}

fn install(budget: Arc<Budget>) {
    CURRENT.set(Rc::new(Account {
        budget,
        credit: Default::default(),
    }));
}

pub fn begin() {
    begin_policy(false, Some(STEP_LIMIT as u64));
}

#[allow(dead_code)]
pub fn begin_command(steps: Option<u64>) {
    begin_policy(true, steps);
}

fn begin_policy(command: bool, step_limit: Option<u64>) {
    #[cfg(target_arch = "wasm32")]
    let limit = 0;
    #[cfg(not(target_arch = "wasm32"))]
    let limit = std::env::var("KFORTH_WORKERS")
        .ok()
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(2)
        .min(2);
    install(Arc::new(Budget {
        limit,
        command,
        step_limit,
        ..Budget::default()
    }));
}

fn charge(counter: &AtomicUsize, n: usize, limit: usize, message: &'static str) -> ResultOf<()> {
    counter
        .try_update(Relaxed, Relaxed, |used| {
            used.checked_add(n).filter(|&v| v <= limit)
        })
        .map(|_| ())
        .map_err(|_| message)
}

#[cfg(target_arch = "wasm32")]
pub fn usage() -> [usize; 3] {
    CURRENT.with_borrow(|b| {
        [
            b.instructions.load(Relaxed) as usize,
            b.text.load(Relaxed),
            b.transfers.load(Relaxed),
        ]
    })
}

#[cfg(target_arch = "wasm32")]
pub fn absorb([steps, bytes, moved]: [usize; 3]) -> ResultOf<()> {
    spend(steps as u64)?;
    text(bytes)?;
    transfer(moved)
}

pub fn remaining() -> usize {
    CURRENT.with_borrow(|b| STEP_LIMIT.saturating_sub(b.instructions.load(Relaxed) as usize))
}

// A host inspecting one session may run another session on the same thread.
pub fn with_budget_saved<T>(callback: impl FnOnce() -> T) -> T {
    struct Restore(Rc<Account>);
    impl Drop for Restore {
        fn drop(&mut self) {
            CURRENT.set(Rc::clone(&self.0));
        }
    }
    let _restore = Restore(CURRENT.with_borrow(Rc::clone));
    callback()
}

fn check_cancelled(budget: &Budget) -> ResultOf<()> {
    if budget.cancelled.load(Relaxed) {
        Err("task cancelled")
    } else {
        Ok(())
    }
}

#[allow(dead_code)] // Also used by emitted poll-only workers.
pub fn poll_cancelled() -> ResultOf<()> {
    CURRENT.with_borrow(|b| check_cancelled(b))
}

pub fn tick() -> ResultOf<()> {
    spend(1)
}

#[allow(dead_code)]
pub fn charge_steps(n: u32) -> ResultOf<()> {
    if n == 1 {
        return tick();
    }
    if spend(n.into()).is_ok() {
        return Ok(());
    }
    // Only pure scalar operations are grouped. Consume the exact available
    // prefix on failure, without replaying output, ownership or host effects.
    for _ in 0..n {
        tick()?;
    }
    Ok(())
}

pub fn spend(n: u64) -> ResultOf<()> {
    CURRENT.with_borrow(|b| {
        check_cancelled(b)?;
        let limit = if b.command {
            b.step_limit
        } else {
            Some(STEP_LIMIT as u64)
        };
        let Some(limit) = limit else {
            return Ok(());
        };
        let credit = b.credit.get();
        if credit >= n {
            b.credit.set(credit - n);
            return Ok(());
        }
        let need = n - credit;
        let wanted = if limit > STEP_LIMIT as u64 {
            REFILL.max(need)
        } else {
            need
        };
        // The unused part of a refill belongs to this thread until it exits.
        // Never wait for a parent that may be blocked joining this worker.
        let old = b
            .instructions
            .try_update(Relaxed, Relaxed, |used| {
                let available = limit - used;
                (available >= need).then(|| used + wanted.min(available))
            })
            .map_err(|_| "instruction budget exceeded")?;
        b.credit.set(wanted.min(limit - old) - need);
        #[cfg(test)]
        b.refills.fetch_add(1, Relaxed);
        Ok(())
    })
}

pub fn text(n: usize) -> ResultOf<()> {
    CURRENT.with_borrow(|b| charge(&b.text, n, TEXT_WORK_LIMIT, "text budget exceeded"))
}

pub fn transfer(n: usize) -> ResultOf<()> {
    CURRENT.with_borrow(|b| {
        charge(
            &b.transfers,
            n,
            TRANSFER_LIMIT,
            "task transfer budget exceeded",
        )
    })
}

pub struct Ticket(Arc<Budget>);

impl Drop for Ticket {
    fn drop(&mut self) {
        self.0.live.fetch_sub(1, Relaxed);
    }
}

pub fn reserve() -> ResultOf<Ticket> {
    let budget = CURRENT.with_borrow(|a| a.budget.clone());
    if !budget.command {
        charge(
            &budget.started,
            1,
            START_LIMIT,
            "submission task limit exceeded",
        )?;
    }
    charge(&budget.live, 1, LIVE_LIMIT, "live task limit exceeded")?;
    Ok(Ticket(budget))
}

pub struct Job<'s, T> {
    ticket: Ticket,
    wait: Option<Wait<'s, T>>,
}

impl<T> Job<'_, T> {
    pub fn join(mut self) -> ResultOf<T> {
        self.wait.take().unwrap()()
    }
}

impl<T> Drop for Job<'_, T> {
    fn drop(&mut self) {
        if let Some(wait) = self.wait.take() {
            self.ticket.0.cancelled.store(true, Relaxed);
            let _ = wait();
        }
    }
}

type Work<'s, T> = Box<dyn FnOnce() -> ResultOf<T> + Send + 's>;
type Wait<'s, T> = Box<dyn FnOnce() -> ResultOf<T> + 's>;

struct Permit(Arc<Budget>);
impl Drop for Permit {
    fn drop(&mut self) {
        self.0.workers.fetch_sub(1, Relaxed);
    }
}

fn dispatch<'s, T: Send + 's>(
    work: impl FnOnce() -> ResultOf<T> + Send + 's,
    launch: impl FnOnce(Work<'s, T>) -> ResultOf<Wait<'s, T>>,
) -> ResultOf<Job<'s, T>> {
    let mut job = Job {
        ticket: reserve()?,
        wait: None,
    };
    let b = &job.ticket.0;
    job.wait = Some(if charge(&b.workers, 1, b.limit, "busy").is_ok() {
        let permit = Permit(b.clone());
        launch(Box::new(move || {
            let answer = with_budget_saved(|| {
                install(permit.0.clone());
                work()
            });
            drop(permit);
            answer
        }))?
    } else {
        // Never queue behind another job whose parent might be waiting.
        let value = with_budget_saved(work);
        Box::new(move || value)
    });
    Ok(job)
}

#[allow(dead_code)]
pub fn start<T: Send + 'static>(
    work: impl FnOnce() -> ResultOf<T> + Send + 'static,
) -> ResultOf<Job<'static, T>> {
    dispatch(work, |run| {
        let child = std::thread::Builder::new()
            .spawn(run)
            .map_err(|_| "worker startup failed")?;
        Ok(Box::new(move || {
            child.join().unwrap_or(Err("worker panicked"))
        }))
    })
}

pub fn scoped<'s, 'env: 's, T: Send + 's>(
    scope: &'s std::thread::Scope<'s, 'env>,
    work: impl FnOnce() -> ResultOf<T> + Send + 's,
) -> ResultOf<Job<'s, T>> {
    dispatch(work, |run| {
        let child = std::thread::Builder::new()
            .spawn_scoped(scope, run)
            .map_err(|_| "worker startup failed")?;
        Ok(Box::new(move || {
            child.join().unwrap_or(Err("worker panicked"))
        }))
    })
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    #[test]
    fn poll_only_worker_releases_owner_on_sibling_error() {
        use std::sync::Weak;
        install(Arc::new(Budget {
            limit: 2,
            ..Budget::default()
        }));
        let (ready, entered) = mpsc::channel();
        let (observed, stopped) = mpsc::channel();
        let owned = Arc::new(String::from("owned by worker"));
        let witness: Weak<String> = Arc::downgrade(&owned);
        let looping = start(move || {
            let _owner = owned;
            ready.send(()).unwrap();
            // A missing poll must fail even if detaching the worker makes Drop return.
            let deadline = std::time::Instant::now() + Duration::from_secs(3);
            loop {
                if poll_cancelled().is_err() {
                    observed.send(()).unwrap();
                    return Ok(());
                }
                assert!(
                    std::time::Instant::now() < deadline,
                    "worker missed cancellation"
                );
                std::thread::yield_now();
            }
        })
        .unwrap();
        entered.recv_timeout(Duration::from_secs(3)).unwrap();
        let failure = start(|| Err::<(), _>("sibling failed")).unwrap();
        assert_eq!(failure.join(), Err("sibling failed"));
        drop(looping);
        stopped.recv_timeout(Duration::from_secs(3)).unwrap();
        assert_eq!(poll_cancelled(), Err("task cancelled"));
        assert_eq!(remaining(), STEP_LIMIT);
        assert_eq!(outstanding(), (0, 0));
        assert!(witness.upgrade().is_none());
        begin();
        assert!(poll_cancelled().is_ok());
        assert_eq!(start(|| Ok(42)).unwrap().join(), Ok(42));
    }

    #[test]
    fn inline_child_restores_submission_on_return_and_unwind() {
        install(Arc::new(Budget::default()));
        tick().unwrap();
        let thread = std::thread::current().id();
        let job = start(move || {
            assert_eq!(thread, std::thread::current().id());
            assert_eq!(remaining(), STEP_LIMIT - 1);
            begin();
            Ok(42)
        })
        .unwrap();
        assert_eq!(job.join(), Ok(42));
        assert_eq!(remaining(), STEP_LIMIT - 1);
        assert!(
            std::panic::catch_unwind(|| {
                with_budget_saved(|| {
                    begin();
                    panic!("nested host unwound")
                });
            })
            .is_err()
        );
        assert_eq!(remaining(), STEP_LIMIT - 1);
        assert_eq!(outstanding(), (0, 0));
    }

    #[test]
    fn finite_accounts_conserve_steps_in_both_completion_orders() {
        for limit in [99_999, 100_000, 100_001] {
            for first in [0, 1] {
                let b = Arc::new(Budget {
                    command: true,
                    step_limit: Some(limit),
                    limit: 2,
                    ..Budget::default()
                });
                install(b.clone());
                let mut jobs = Vec::new();
                let (tx, rx) = mpsc::channel();
                for n in [REFILL - 1, REFILL + 1] {
                    let (release, gate) = mpsc::channel();
                    let ready = tx.clone();
                    let job = start(move || {
                        spend(n)?;
                        ready.send(()).unwrap();
                        gate.recv().unwrap();
                        Ok(())
                    })
                    .unwrap();
                    jobs.push((release, job));
                }
                rx.recv_timeout(Duration::from_secs(3)).unwrap();
                rx.recv_timeout(Duration::from_secs(3)).unwrap();
                let reserved = if limit > STEP_LIMIT as u64 {
                    2 * REFILL + 1
                } else {
                    2 * REFILL
                };
                assert_eq!(b.instructions.load(Relaxed), reserved);
                for index in [first, 0] {
                    let (release, job) = jobs.remove(index);
                    release.send(()).unwrap();
                    job.join().unwrap();
                }
                assert_eq!(b.instructions.load(Relaxed), 2 * REFILL);
                spend(limit - 2 * REFILL).unwrap();
                assert_eq!(tick(), Err("instruction budget exceeded"));
                assert_eq!(outstanding(), (0, 0));
            }
        }
    }

    #[test]
    fn a_parked_lease_never_blocks_join_and_all_exit_paths_refund_it() {
        let b = Arc::new(Budget {
            command: true,
            step_limit: Some(100_001),
            limit: 2,
            ..Budget::default()
        });
        install(b.clone());
        tick().unwrap(); // Parent holds 4,095 credits.
        let job = start(|| {
            spend(100_001 - REFILL)?;
            assert_eq!(tick(), Err("instruction budget exceeded"));
            Ok(())
        })
        .unwrap();
        job.join().unwrap();
        spend(REFILL - 1).unwrap();
        assert!(tick().is_err());
        for fail in [false, true] {
            let b = Arc::new(Budget {
                command: true,
                step_limit: Some(100_001),
                limit: 2,
                ..Budget::default()
            });
            install(b.clone());
            let (ready, entered) = mpsc::channel();
            let job = start(move || -> ResultOf<()> {
                tick()?;
                ready.send(()).unwrap();
                if fail {
                    panic!("worker unwound");
                }
                while poll_cancelled().is_ok() {
                    std::thread::yield_now();
                }
                Ok(())
            })
            .unwrap();
            entered.recv_timeout(Duration::from_secs(3)).unwrap();
            if fail {
                assert_eq!(job.join(), Err("worker panicked"));
            } else {
                drop(job);
            }
            assert_eq!(b.instructions.load(Relaxed), 1);
            assert_eq!(outstanding(), (0, 0));
        }
        begin_command(Some(100_001));
        let failed = dispatch(|| Ok(()), |_| Err("worker startup failed"));
        assert!(matches!(failed, Err("worker startup failed")));
        assert_eq!(outstanding(), (0, 0));
        spend(100_001).unwrap();
    }

    #[test]
    fn two_parked_accounts_bound_early_exhaustion_at_8190() {
        let b = Arc::new(Budget {
            command: true,
            step_limit: Some(100_001),
            limit: 2,
            ..Budget::default()
        });
        install(b.clone());
        tick().unwrap();
        let (ready, entered) = mpsc::channel();
        let (release, gate) = mpsc::channel();
        let parked = start(move || {
            tick()?;
            ready.send(()).unwrap();
            gate.recv().unwrap();
            Ok(())
        })
        .unwrap();
        entered.recv_timeout(Duration::from_secs(3)).unwrap();
        start(|| {
            spend(100_001 - 2 * REFILL)?;
            assert_eq!(tick(), Err("instruction budget exceeded"));
            Ok(())
        })
        .unwrap()
        .join()
        .unwrap();
        release.send(()).unwrap();
        parked.join().unwrap();
        spend(REFILL).unwrap(); // Combine the parent's tail with returned credits.
        spend(REFILL - 2).unwrap();
        assert!(tick().is_err());
        assert_eq!(b.instructions.load(Relaxed), 100_001);
    }

    #[test]
    fn inline_refill_cost_and_unlimited_shared_writes() {
        for (limit, expected) in [(Some(100_000), 4097), (Some(100_001), 2), (None, 0)] {
            let b = Arc::new(Budget {
                command: true,
                step_limit: limit,
                limit: 0,
                ..Budget::default()
            });
            install(b.clone());
            let job = start(|| {
                for _ in 0..=REFILL {
                    tick()?;
                }
                Ok(())
            })
            .unwrap();
            job.join().unwrap();
            assert_eq!(b.refills.load(Relaxed), expected);
            if let Some(limit) = limit {
                spend(limit - REFILL - 1).unwrap();
                assert!(tick().is_err());
            } else {
                assert_eq!(b.instructions.load(Relaxed), 0);
            }
        }
    }

    #[test]
    fn overlap_and_select_by_handle_in_both_orders() {
        for order in [[0, 1], [1, 0]] {
            install(Arc::new(Budget {
                limit: 2,
                ..Budget::default()
            }));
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

#[cfg(test)]
pub fn outstanding() -> (usize, usize) {
    CURRENT.with_borrow(|b| (b.live.load(Relaxed), b.workers.load(Relaxed)))
}
