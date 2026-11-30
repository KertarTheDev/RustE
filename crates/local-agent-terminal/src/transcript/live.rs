//! Latest-snapshot display work. The worker owns text and produces rows only.
use super::Snapshot;
use std::{
    sync::{
        Arc, Condvar, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
};

#[derive(Clone, Default)]
pub(crate) struct Cancellation(Arc<AtomicBool>);
impl Cancellation {
    fn cancel(&self) {
        self.0.store(true, Ordering::Release);
    }
    pub(crate) fn cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Key {
    pub revision: u64,
    pub width: usize,
}

struct Job {
    key: Key,
    snapshot: Snapshot,
    cancellation: Cancellation,
}
struct Frame {
    key: Key,
    rows: Vec<String>,
}
#[derive(Default)]
struct State {
    pending: Option<Job>,
    running: Option<Cancellation>,
    ready: Option<Frame>,
    closed: bool,
}
#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    wake: Condvar,
}
struct Worker {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}
impl Worker {
    fn start() -> Option<Self> {
        let shared = Arc::new(Shared::default());
        let worker_shared = Arc::clone(&shared);
        let thread = thread::Builder::new()
            .name("terminal-markdown".into())
            .spawn(move || run(worker_shared))
            .ok()?;
        Some(Self {
            shared,
            thread: Some(thread),
        })
    }
    fn submit(&self, job: Job) -> Option<()> {
        let old = {
            let mut state = self.shared.state.lock().ok()?;
            if state.closed {
                return None;
            }
            state.pending.replace(job)
        };
        // Release potentially large replaced text outside the mutex.
        drop(old);
        self.shared.wake.notify_one();
        Some(())
    }
    fn take_ready(&self) -> Option<Frame> {
        self.shared.state.lock().ok()?.ready.take()
    }
    fn invalidate(&self) {
        let old = {
            let Ok(mut state) = self.shared.state.lock() else {
                return;
            };
            if let Some(cancel) = &state.running {
                cancel.cancel();
            }
            if let Some(job) = &state.pending {
                job.cancellation.cancel();
            }
            (state.pending.take(), state.ready.take())
        };
        drop(old);
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.invalidate();
        if let Ok(mut state) = self.shared.state.lock() {
            state.closed = true;
        }
        self.shared.wake.notify_one();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
fn run(shared: Arc<Shared>) {
    loop {
        let job = {
            let Ok(mut state) = shared.state.lock() else {
                return;
            };
            while state.pending.is_none() && !state.closed {
                state = match shared.wake.wait(state) {
                    Ok(state) => state,
                    Err(_) => return,
                };
            }
            if state.closed {
                return;
            }
            let Some(job) = state.pending.take() else {
                continue;
            };
            state.running = Some(job.cancellation.clone());
            job
        };
        let rows = job.snapshot.render(job.key.width, &job.cancellation);
        let old = {
            let Ok(mut state) = shared.state.lock() else {
                return;
            };
            state.running = None;
            if state.closed || job.cancellation.cancelled() {
                None
            } else {
                state.ready.replace(Frame { key: job.key, rows })
            }
        };
        drop(old);
    }
}

/// One active snapshot, one replacement, and one completed/cached frame.
/// Syntax parsing and grammar initialization never run under the shared mutex.
#[derive(Default)]
pub(super) struct Display {
    key: Option<Key>,
    frame: Option<Vec<String>>,
    cancellation: Option<Cancellation>,
    worker: Option<Worker>,
}
impl Display {
    pub fn render(&mut self, key: Key, snapshot: impl FnOnce() -> Snapshot) -> Option<Vec<String>> {
        if self.key != Some(key) {
            self.cancel();
            self.key = Some(key);
        }
        if let Some(frame) = &self.frame {
            return Some(frame.clone());
        }
        if self.cancellation.is_none() {
            if self.worker.is_none() {
                self.worker = Worker::start();
            }
            let worker = self.worker.as_ref()?;
            let cancellation = Cancellation::default();
            worker.submit(Job {
                key,
                snapshot: snapshot(),
                cancellation: cancellation.clone(),
            })?;
            self.cancellation = Some(cancellation);
        }
        None
    }
    pub fn updates(&mut self) -> bool {
        let Some(frame) = self.worker.as_ref().and_then(Worker::take_ready) else {
            return false;
        };
        if self.key != Some(frame.key)
            || self
                .cancellation
                .as_ref()
                .is_none_or(Cancellation::cancelled)
        {
            return false;
        }
        self.frame = Some(frame.rows);
        self.cancellation = None;
        true
    }
    pub fn cancel(&mut self) {
        if let Some(cancel) = self.cancellation.take() {
            cancel.cancel();
        }
        if let Some(worker) = &self.worker {
            worker.invalidate();
        }
        self.key = None;
        self.frame = None;
    }
}
impl Drop for Display {
    fn drop(&mut self) {
        self.cancel();
    }
}
