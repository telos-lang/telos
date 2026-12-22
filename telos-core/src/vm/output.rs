//! Output sinks owned by each [`super::VM`].

use std::io::{self, IsTerminal, Write};
use std::sync::{Arc, Mutex};

/// Destination for bytes emitted by Telos-visible runtime output.
pub trait RuntimeOutput: Send {
    /// Writes bytes without adding separators or line endings.
    fn write(&mut self, bytes: &[u8]) -> io::Result<()>;

    /// Flushes buffered output when the sink has buffering semantics.
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }

    /// Returns whether this sink is attached to an interactive terminal.
    fn is_tty(&self) -> bool {
        false
    }

    /// Returns the terminal width in columns when known.
    fn terminal_width(&self) -> Option<usize> {
        None
    }
}

/// Paired standard output and standard error sinks owned by a [`super::VM`].
pub struct RuntimeIo {
    pub stdout: Box<dyn RuntimeOutput>,
    pub stderr: Box<dyn RuntimeOutput>,
}

impl RuntimeIo {
    /// Pairs the default process `stdout` and `stderr` sinks.
    pub fn stdio() -> Self {
        Self {
            stdout: Box::new(StdoutOutput),
            stderr: Box::new(StderrOutput),
        }
    }

    /// Pairs explicit `stdout` and `stderr` sinks.
    pub fn new(stdout: Box<dyn RuntimeOutput>, stderr: Box<dyn RuntimeOutput>) -> Self {
        Self { stdout, stderr }
    }

    /// Pairs an explicit `stdout` sink with the default `stderr` sink.
    pub fn with_stdout(stdout: Box<dyn RuntimeOutput>) -> Self {
        Self {
            stdout,
            stderr: Box::new(StderrOutput),
        }
    }
}

impl Default for RuntimeIo {
    fn default() -> Self {
        Self::stdio()
    }
}

/// Destination for structured events a guest program sends to its embedding host
/// with `System.hostEmit(_, _)`. Unlike [`RuntimeOutput`], this channel is
/// separate from program output, so a program cannot spoof or corrupt events by
/// printing.
pub trait HostEventSink: Send {
    /// Delivers one event: `channel` names the protocol, `payload` is opaque text.
    fn emit(&mut self, channel: &str, payload: &str);
}

/// Shipping sink that preserves the historical stdout behavior.
#[derive(Debug, Default, Clone, Copy)]
pub struct StdoutOutput;

impl RuntimeOutput for StdoutOutput {
    fn write(&mut self, bytes: &[u8]) -> io::Result<()> {
        io::stdout().lock().write_all(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        io::stdout().lock().flush()
    }

    fn is_tty(&self) -> bool {
        io::stdout().is_terminal()
    }

    fn terminal_width(&self) -> Option<usize> {
        terminal_width_for_fd(1, self.is_tty())
    }
}

/// Shipping sink for standard error.
#[derive(Debug, Default, Clone, Copy)]
pub struct StderrOutput;

impl RuntimeOutput for StderrOutput {
    fn write(&mut self, bytes: &[u8]) -> io::Result<()> {
        io::stderr().lock().write_all(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        io::stderr().lock().flush()
    }

    fn is_tty(&self) -> bool {
        io::stderr().is_terminal()
    }

    fn terminal_width(&self) -> Option<usize> {
        terminal_width_for_fd(2, self.is_tty())
    }
}

#[cfg(unix)]
fn terminal_width_for_fd(fd: i32, is_tty: bool) -> Option<usize> {
    if !is_tty {
        return None;
    }
    #[repr(C)]
    struct Winsize {
        ws_row: u16,
        ws_col: u16,
        ws_xpixel: u16,
        ws_ypixel: u16,
    }
    // POSIX ioctl TIOCGWINSZ (macOS/BSD vs Linux).
    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "freebsd", target_os = "openbsd", target_os = "netbsd"))]
    const TIOCGWINSZ: u64 = 0x4008_7468;
    #[cfg(not(any(target_os = "macos", target_os = "ios", target_os = "freebsd", target_os = "openbsd", target_os = "netbsd")))]
    const TIOCGWINSZ: u64 = 0x5413;

    unsafe extern "C" {
        fn ioctl(fd: i32, request: u64, ...) -> i32;
    }

    let mut ws = Winsize {
        ws_row: 0,
        ws_col: 0,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    let rc = unsafe { ioctl(fd, TIOCGWINSZ, &mut ws) };
    if rc == 0 && ws.ws_col > 0 {
        return Some(ws.ws_col as usize);
    }
    std::env::var("COLUMNS")
        .ok()
        .and_then(|s| s.parse::<usize>().ok())
        .filter(|&w| w > 0)
}

#[cfg(not(unix))]
fn terminal_width_for_fd(_fd: i32, is_tty: bool) -> Option<usize> {
    if !is_tty {
        return None;
    }
    std::env::var("COLUMNS")
        .ok()
        .and_then(|s| s.parse::<usize>().ok())
        .filter(|&w| w > 0)
}

/// In-memory sink for embedders and fixture-local golden assertions.
pub struct BufferedOutput {
    bytes: Arc<Mutex<Vec<u8>>>,
    is_tty: bool,
    terminal_width: Option<usize>,
}

impl BufferedOutput {
    /// Creates an empty output buffer with non-TTY defaults.
    pub fn new() -> Self {
        Self::with_terminal(false, None)
    }

    /// Creates an empty output buffer with deterministic terminal metadata.
    pub fn with_terminal(is_tty: bool, terminal_width: Option<usize>) -> Self {
        Self {
            bytes: Arc::new(Mutex::new(Vec::new())),
            is_tty,
            terminal_width,
        }
    }

    /// Returns a read handle that remains usable after this sink is moved into a VM.
    pub fn handle(&self) -> OutputHandle {
        OutputHandle {
            bytes: Arc::clone(&self.bytes),
        }
    }

    /// Returns a snapshot of bytes written so far.
    pub fn bytes(&self) -> Vec<u8> {
        snapshot(&self.bytes)
    }
}

impl Default for BufferedOutput {
    fn default() -> Self {
        Self::new()
    }
}

impl RuntimeOutput for BufferedOutput {
    fn write(&mut self, bytes: &[u8]) -> io::Result<()> {
        let mut output = self.bytes.lock().map_err(|_| io::Error::other("runtime output sink poisoned"))?;
        output.extend_from_slice(bytes);
        Ok(())
    }

    fn is_tty(&self) -> bool {
        self.is_tty
    }

    fn terminal_width(&self) -> Option<usize> {
        self.terminal_width
    }
}

/// Read-only handle for a [`BufferedOutput`] owned by a VM.
#[derive(Clone)]
pub struct OutputHandle {
    bytes: Arc<Mutex<Vec<u8>>>,
}

impl OutputHandle {
    /// Returns a snapshot of all bytes emitted through the associated sink.
    pub fn bytes(&self) -> Vec<u8> {
        snapshot(&self.bytes)
    }
}

fn snapshot(bytes: &Arc<Mutex<Vec<u8>>>) -> Vec<u8> {
    match bytes.lock() {
        Ok(output) => output.clone(),
        Err(poisoned) => poisoned.into_inner().clone(),
    }
}
