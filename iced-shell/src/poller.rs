//! Turns the blocking C API poll into an iced stream.
//!
//! One dedicated thread calls `zigram_poll_event`; events cross into the
//! ui as messages on an mpsc channel. The thread exits when the window
//! closes (the receiver is gone), on a poll error, or when [`Bridge::stop`]
//! raises the stop flag. `stop` joins the thread, so `zigram_stop` in
//! `Core::drop` can never run while another thread is inside
//! `zigram_poll_event`.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use iced::futures::channel::mpsc;
use iced::futures::Stream;

use crate::app::Message;
use iced_shell::Core;

/// Events buffered before the poll thread has to wait for the ui.
const QUEUE_CAPACITY: usize = 64;

/// How long `zigram_poll_event` waits per call; also bounds how fast the
/// thread notices the stop flag or a gone receiver.
const POLL_TIMEOUT_MS: u32 = 200;

/// How long the thread waits when the queue is full.
const RETRY_DELAY: Duration = Duration::from_millis(20);

/// Owns the poll thread. Dropping it stops and joins the thread, so the
/// core cannot be torn down while `zigram_poll_event` is still running.
pub struct Bridge {
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl Bridge {
    /// Signals the poll thread and waits for it to exit. Idempotent; the
    /// thread leaves within one poll timeout (or one queue retry).
    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for Bridge {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Starts the poll thread; returns the lifecycle handle for the owner and
/// the stream of events for the app.
pub fn start(core: Arc<Core>) -> (Bridge, impl Stream<Item = Message>) {
    let (mut sender, receiver) = mpsc::channel(QUEUE_CAPACITY);
    let stop = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&stop);
    let handle = thread::spawn(move || {
        while !flag.load(Ordering::Relaxed) {
            match core.poll(POLL_TIMEOUT_MS) {
                Ok(Some(event)) => {
                    let (json, extra) = event.into_parts();
                    if !send_blocking(&mut sender, Message::Event { json, extra }, &flag) {
                        break; // window closed or stop requested
                    }
                }
                Ok(None) => continue, // timeout, keep waiting
                Err(err) => {
                    // The window must learn that the bridge is gone;
                    // dropping the stream silently would freeze the ui.
                    let detail = err.to_string();
                    let _ = send_blocking(&mut sender, Message::PollFailed { detail }, &flag);
                    break;
                }
            }
        }
    });
    (
        Bridge {
            stop,
            handle: Some(handle),
        },
        receiver,
    )
}

/// Sends one message, waiting while the queue is full. Returns false when
/// the receiver is gone or the bridge is stopping.
fn send_blocking(sender: &mut mpsc::Sender<Message>, message: Message, stop: &AtomicBool) -> bool {
    let mut message = message;
    while !stop.load(Ordering::Relaxed) {
        match sender.try_send(message) {
            Ok(()) => return true,
            Err(err) if err.is_full() => {
                message = err.into_inner();
                thread::sleep(RETRY_DELAY);
            }
            Err(_) => return false,
        }
    }
    false
}
