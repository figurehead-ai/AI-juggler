//! What a job's model wrote for a turn, kept in memory so it is written
//! once (the turn review's lines, the feed's summary): a bounded map,
//! cleared whole when it fills (a turn asked again after that is written
//! again, never wrong).
//!
//! **A missed wait is not an answer** (ADR-0041 §6, amended 2026-11-30):
//! [`Kept::get_or_write`] writes a turn's result on a thread of its own,
//! so when the caller's wait ends first the request stays in its lane and
//! finishes; its result is kept and handed to `landed` (the window's
//! event), and an ask meanwhile joins it instead of writing again. Only an
//! answer is kept (a line, or every draft refused); a failure or a
//! timeout never is, so the next ask writes again.

use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

/// A writing that ended without an answer: an engine failure, or the
/// stop or the deadline came first (never kept).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoAnswer;

/// What [`Kept::get_or_write`] has for its caller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Got<V> {
    /// The answer, kept (now, or before).
    Kept(V),
    /// The writing ended without an answer (an engine failure); nothing
    /// kept.
    Failed,
    /// Still being written after the caller's wait: it lands by
    /// `landed`.
    Later,
}

/// One result being written, and who waits on it.
struct Flight<V> {
    state: Mutex<Flown<V>>,
    done: Condvar,
}

enum Flown<V> {
    /// Writing; `missed` once a caller's wait ended first.
    Writing { missed: bool },
    /// Written: the answer, or none.
    Done(Result<V, NoAnswer>),
}

/// A bounded map of results by key.
pub struct Kept<K, V> {
    map: Mutex<HashMap<K, V>>,
    max: usize,
    /// The results being written now, by key.
    flying: Mutex<HashMap<K, Arc<Flight<V>>>>,
}

impl<K: Eq + Hash, V: Clone> Kept<K, V> {
    /// An empty map that keeps at most `max` results.
    #[must_use]
    pub fn new(max: usize) -> Self {
        Self {
            map: Mutex::new(HashMap::new()),
            max,
            flying: Mutex::new(HashMap::new()),
        }
    }

    /// The result kept for `key`, if any.
    #[must_use]
    pub fn get(&self, key: &K) -> Option<V> {
        self.map.lock().ok().and_then(|map| map.get(key).cloned())
    }

    /// Keeps `value` for `key`, clearing the map first when it is full.
    pub fn keep(&self, key: K, value: V) {
        if let Ok(mut map) = self.map.lock() {
            if map.len() >= self.max {
                map.clear();
            }
            map.insert(key, value);
        }
    }
}

impl<K, V> Kept<K, V>
where
    K: Eq + Hash + Clone + Send + Sync + 'static,
    V: Clone + Send + Sync + 'static,
{
    /// The result for `key`: kept already, or written now by `write` on a
    /// thread of its own (named `name`) while the caller waits at most
    /// `wait`. `write` answers `Ok` with a result to keep (a line, or a
    /// refusal) or [`NoAnswer`] (a failure, a timeout: never kept). An
    /// ask while it is written joins it. When a caller's wait ended
    /// first, `landed` gets the outcome once it is done, after it is
    /// kept: the window's event.
    pub fn get_or_write(
        &'static self,
        key: K,
        wait: Duration,
        name: &str,
        write: impl FnOnce() -> Result<V, NoAnswer> + Send + 'static,
        landed: impl FnOnce(Result<V, NoAnswer>) + Send + 'static,
    ) -> Got<V> {
        if let Some(value) = self.get(&key) {
            return Got::Kept(value);
        }
        let until = Instant::now() + wait;
        let Ok(mut flying) = self.flying.lock() else {
            return Got::Failed;
        };
        // Kept between the look above and this lock: done.
        if let Some(value) = self.get(&key) {
            return Got::Kept(value);
        }
        let flight = if let Some(flight) = flying.get(&key) {
            Arc::clone(flight)
        } else {
            let flight = Arc::new(Flight {
                state: Mutex::new(Flown::Writing { missed: false }),
                done: Condvar::new(),
            });
            let (theirs, mine) = (Arc::clone(&flight), key.clone());
            let spawned = std::thread::Builder::new()
                .name(name.to_owned())
                .spawn(move || self.fly(&mine, &theirs, write, landed));
            if spawned.is_err() {
                return Got::Failed;
            }
            flying.insert(key, Arc::clone(&flight));
            flight
        };
        drop(flying);
        Self::wait_on(&flight, until)
    }

    /// The writing thread: writes, keeps an answer, lets the key go,
    /// wakes the waiters, and tells `landed` when no one waited for it.
    fn fly(
        &self,
        key: &K,
        flight: &Flight<V>,
        write: impl FnOnce() -> Result<V, NoAnswer>,
        landed: impl FnOnce(Result<V, NoAnswer>),
    ) {
        let out = write();
        if let Ok(value) = &out {
            self.keep(key.clone(), value.clone());
        }
        if let Ok(mut flying) = self.flying.lock() {
            flying.remove(key);
        }
        let missed = flight.state.lock().is_ok_and(|mut state| {
            let missed = matches!(*state, Flown::Writing { missed: true });
            *state = Flown::Done(out.clone());
            missed
        });
        flight.done.notify_all();
        if missed {
            landed(out);
        }
    }

    fn wait_on(flight: &Flight<V>, until: Instant) -> Got<V> {
        let Ok(mut state) = flight.state.lock() else {
            return Got::Failed;
        };
        loop {
            match &mut *state {
                Flown::Done(Ok(value)) => return Got::Kept(value.clone()),
                Flown::Done(Err(NoAnswer)) => return Got::Failed,
                Flown::Writing { missed } => {
                    let left = until.saturating_duration_since(Instant::now());
                    if left.is_zero() {
                        *missed = true;
                        return Got::Later;
                    }
                    state = match flight.done.wait_timeout(state, left) {
                        Ok((state, _)) => state,
                        Err(_) => return Got::Failed,
                    };
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::LazyLock;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::mpsc;
    use std::time::Duration;

    use super::{Got, Kept, NoAnswer};

    #[test]
    fn a_full_map_is_cleared_before_the_next_result_is_kept() {
        let kept = Kept::new(2);
        kept.keep("a", 1);
        kept.keep("b", 2);
        assert_eq!(kept.get(&"a"), Some(1));
        kept.keep("c", 3);
        assert_eq!(kept.get(&"a"), None);
        assert_eq!(kept.get(&"c"), Some(3));
    }

    const SHORT: Duration = Duration::from_millis(30);
    const LONG: Duration = Duration::from_secs(5);

    #[test]
    fn an_answer_inside_the_wait_is_kept_and_returned() {
        static KEPT: LazyLock<Kept<u32, Option<String>>> = LazyLock::new(|| Kept::new(8));
        static LANDED: AtomicU32 = AtomicU32::new(0);
        static WRITES: AtomicU32 = AtomicU32::new(0);
        let landed = |_| {
            LANDED.fetch_add(1, Ordering::SeqCst);
        };
        let write = |out: Option<String>| {
            move || {
                WRITES.fetch_add(1, Ordering::SeqCst);
                Ok(out)
            }
        };
        let got = KEPT.get_or_write(1, LONG, "t", write(Some("line".into())), landed);
        assert_eq!(got, Got::Kept(Some("line".into())));
        // A refusal is an answer too: kept as none.
        let got = KEPT.get_or_write(2, LONG, "t", write(None), landed);
        assert_eq!(got, Got::Kept(None));
        assert_eq!(KEPT.get(&2), Some(None));
        // Asked again: kept, nothing written.
        let got = KEPT.get_or_write(1, LONG, "t", write(None), landed);
        assert_eq!(got, Got::Kept(Some("line".into())));
        assert_eq!(WRITES.load(Ordering::SeqCst), 2);
        // No one missed them: nothing told.
        std::thread::sleep(SHORT);
        assert_eq!(LANDED.load(Ordering::SeqCst), 0);
    }

    /// The caller's wait ends first: the writing goes on, lands, is kept,
    /// and the next ask finds it.
    #[test]
    fn a_missed_wait_still_lands_and_is_kept() {
        static KEPT: LazyLock<Kept<u32, Option<String>>> = LazyLock::new(|| Kept::new(8));
        let (go, gate) = mpsc::channel::<()>();
        let (tell, heard) = mpsc::channel();
        let got = KEPT.get_or_write(
            7,
            SHORT,
            "t",
            move || {
                gate.recv().ok();
                Ok(Some("late line".into()))
            },
            move |out| tell.send(out).unwrap(),
        );
        assert_eq!(got, Got::Later);
        assert_eq!(KEPT.get(&7), None);
        go.send(()).unwrap();
        assert_eq!(
            heard.recv_timeout(LONG).unwrap(),
            Ok(Some("late line".into()))
        );
        assert_eq!(KEPT.get(&7), Some(Some("late line".into())));
    }

    /// A timeout or a failure is never kept: the next ask writes again.
    #[test]
    fn a_failure_is_never_kept() {
        static KEPT: LazyLock<Kept<u32, Option<String>>> = LazyLock::new(|| Kept::new(8));
        static WRITES: AtomicU32 = AtomicU32::new(0);
        let fail = || {
            WRITES.fetch_add(1, Ordering::SeqCst);
            Err(NoAnswer)
        };
        assert_eq!(KEPT.get_or_write(3, LONG, "t", fail, |_| {}), Got::Failed);
        assert_eq!(KEPT.get(&3), None);
        assert_eq!(KEPT.get_or_write(3, LONG, "t", fail, |_| {}), Got::Failed);
        assert_eq!(WRITES.load(Ordering::SeqCst), 2);
        // A late failure is told (the window stops waiting), not kept.
        let (go, gate) = mpsc::channel::<()>();
        let (tell, heard) = mpsc::channel();
        let late = move || {
            gate.recv().ok();
            Err(NoAnswer)
        };
        assert_eq!(
            KEPT.get_or_write(4, SHORT, "t", late, move |out| tell.send(out).unwrap()),
            Got::Later
        );
        go.send(()).unwrap();
        assert_eq!(heard.recv_timeout(LONG).unwrap(), Err(NoAnswer));
        assert_eq!(KEPT.get(&4), None);
    }

    /// An ask while the result is written joins it: one writing, and the
    /// joiner gets the answer inside its own wait.
    #[test]
    fn an_ask_meanwhile_joins_the_writing() {
        static KEPT: LazyLock<Kept<u32, Option<String>>> = LazyLock::new(|| Kept::new(8));
        static WRITES: AtomicU32 = AtomicU32::new(0);
        let (go, gate) = mpsc::channel::<()>();
        let (tell, heard) = mpsc::channel();
        let first = KEPT.get_or_write(
            5,
            SHORT,
            "t",
            move || {
                WRITES.fetch_add(1, Ordering::SeqCst);
                gate.recv().ok();
                Ok(Some("one".into()))
            },
            move |out| tell.send(out).unwrap(),
        );
        assert_eq!(first, Got::Later);
        let joiner = std::thread::spawn(|| {
            let again = || {
                WRITES.fetch_add(1, Ordering::SeqCst);
                Ok(None)
            };
            KEPT.get_or_write(5, LONG, "t", again, |_| {})
        });
        std::thread::sleep(SHORT);
        go.send(()).unwrap();
        assert_eq!(joiner.join().unwrap(), Got::Kept(Some("one".into())));
        // The first caller missed it: told too.
        assert_eq!(heard.recv_timeout(LONG).unwrap(), Ok(Some("one".into())));
        assert_eq!(WRITES.load(Ordering::SeqCst), 1);
    }
}
