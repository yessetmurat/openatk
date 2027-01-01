//! The thread that reads the keyboard while a capture is open.

use std::io;
use std::io::{PipeReader, PipeWriter};
use std::os::fd::BorrowedFd;
use std::thread;
use std::thread::JoinHandle;

use rustix::event;
use rustix::event::{PollFd, PollFlags};

/// A running reader of the keyboard. The drop stops the reader and returns once it has ended, so
/// whatever the reader held is free by then.
#[derive(Debug)]
pub(super) struct CaptureThread {
    /// The reader stops when this end of the pipe closes.
    stop: Option<PipeWriter>,
    reader: Option<JoinHandle<()>>,
}

/// What ends the wait of a reader.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Wake {
    /// There may be something to read.
    Input,
    /// The capture was dropped.
    Stop,
}

/// Tells a reader when the capture is dropped.
#[derive(Debug)]
pub(super) struct StopSignal(PipeReader);

impl StopSignal {
    /// Waits until `input` can be read or the capture is dropped.
    pub(super) fn wait(&self, input: BorrowedFd<'_>) -> io::Result<Wake> {
        let mut ends = [
            PollFd::from_borrowed_fd(input, PollFlags::IN),
            PollFd::new(&self.0, PollFlags::IN),
        ];

        rustix::io::retry_on_intr(|| event::poll(&mut ends, None))?;

        Ok(if ends[1].revents().is_empty() {
            Wake::Input
        } else {
            Wake::Stop
        })
    }
}

impl CaptureThread {
    /// Runs `read` on an own thread. It has to return once its signal wakes it with
    /// [`Wake::Stop`].
    ///
    /// # Errors
    /// The system's error when it gives no pipe or no thread.
    pub(super) fn spawn(read: impl FnOnce(&StopSignal) + Send + 'static) -> io::Result<Self> {
        let (signal, stop) = io::pipe()?;
        let signal = StopSignal(signal);
        let reader = thread::Builder::new()
            .name("key capture".to_owned())
            .spawn(move || read(&signal))?;

        Ok(Self {
            stop: Some(stop),
            reader: Some(reader),
        })
    }
}

impl Drop for CaptureThread {
    fn drop(&mut self) {
        self.stop = None;

        if let Some(reader) = self.reader.take() {
            // This fails only when the reader panicked, and then it is over as well.
            let _ = reader.join();
        }
    }
}
