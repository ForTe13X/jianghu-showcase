//! Bound the offscreen startup burst at the point where models are
//! requested. Loading one glTF can run a texture scope on the I/O pool.
//! That scope can poll more glTF requests on the same worker's stack.
//! Space is returned when Bevy finishes the load task, including errors.
//! No worker waits for a later frame and no new thread is spawned.
use bevy::{asset::AssetPath, prelude::*};
use std::{
    cell::Cell,
    sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, sync_channel},
    time::{Duration, Instant},
};

const IN_FLIGHT: usize = 4;

struct Permit(SyncSender<()>);

impl Drop for Permit {
    fn drop(&mut self) {
        // Never block an asset worker. The receiver may already have
        // gone away after submitting the final batch.
        let _ = self.0.try_send(());
    }
}

struct Window {
    free: Receiver<()>,
    release: SyncSender<()>,
    submitted: Cell<usize>,
    start: Instant,
    stalled: Cell<bool>,
}

impl Window {
    fn new() -> Self {
        let (release, free) = sync_channel(IN_FLIGHT);
        for _ in 0..IN_FLIGHT {
            release.try_send(()).expect("new model load window");
        }
        Self {
            free,
            release,
            submitted: Cell::default(),
            start: Instant::now(),
            stalled: Cell::new(false),
        }
    }

    fn acquire(&self, wait: Duration) -> Result<Permit, RecvTimeoutError> {
        self.free.recv_timeout(wait)?;
        self.submitted.set(self.submitted.get() + 1);
        Ok(Permit(self.release.clone()))
    }
}

pub(super) struct Models<'a> {
    server: &'a AssetServer,
    window: Option<Window>,
}

impl<'a> Models<'a> {
    pub(super) fn new(server: &'a AssetServer, offscreen: bool) -> Self {
        Self {
            server,
            window: offscreen.then(Window::new),
        }
    }

    pub(super) fn load<A: Asset>(&self, path: AssetPath<'static>) -> Handle<A> {
        let Some(w) = &self.window else {
            return self.server.load(path);
        };
        // Only the script's startup system can wait, before the first
        // frame. The interactive game always uses the asynchronous path.
        if w.stalled.get() {
            return Handle::default();
        }
        let wait = Duration::from_secs(45)
            .saturating_sub(w.start.elapsed())
            .min(Duration::from_secs(12));
        let Ok(ticket) = w.acquire(wait) else {
            w.stalled.set(true);
            eprintln!("[capture] timed out waiting for room to load {path}");
            return Handle::default();
        };
        self.server.load_builder().with_guard(ticket).load(path)
    }

    pub(super) fn finish(self) -> Result<(), String> {
        if let Some(w) = &self.window {
            if w.stalled.get() {
                return Err(format!(
                    "stopped startup after {} model requests",
                    w.submitted.get()
                ));
            }
            eprintln!(
                "[capture] {} model requests in {:.2}s with at most {IN_FLIGHT} outstanding",
                w.submitted.get(),
                w.start.elapsed().as_secs_f32()
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn qinghe_offscreen_queue_bounds_nested_loads_and_returns_permits_on_drop() {
        let w = Window::new();
        let mut pending: Vec<_> = (0..IN_FLIGHT)
            .map(|_| w.acquire(Duration::ZERO).unwrap())
            .collect();
        assert!(matches!(
            w.acquire(Duration::ZERO),
            Err(RecvTimeoutError::Timeout)
        ));
        for _ in 0..240 {
            drop(pending.pop());
            pending.push(w.acquire(Duration::ZERO).unwrap());
        }
        assert!(w.acquire(Duration::ZERO).is_err());
        drop(w);
        drop(pending); // late completion after the last startup request
    }
}
