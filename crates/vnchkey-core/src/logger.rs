//! Zero-cost-when-disabled debug logger with non-blocking background file writer and rotation.
//!
//! Inspired by XKey's `DebugLogger`:
//! - Lazy message closure (`log_lazy`): zero formatting or heap allocation when disabled.
//! - Decoupled `LogCallback` (`Arc<dyn Fn(&str) + Send + Sync>`) for in-memory test capture or UI.
//! - Bounded `SyncSender` + background writer thread (`try_send` never blocks keystroke hot-path).
//! - Automatic log file rotation (`*.log` -> `*.log.1`) when exceeding `max_bytes`.

use std::collections::VecDeque;
use std::fs::{self, File, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, SyncSender};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

/// Log severity level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    /// Critical error.
    Error,
    /// Non-fatal warning.
    Warning,
    /// Key engine state transition (bigram, auto-restore, macro, undo).
    Info,
    /// Successful operation.
    Success,
    /// Per-keystroke verbose trace (only emitted when `verbose == true`).
    Debug,
}

impl LogLevel {
    #[inline]
    const fn tag(self) -> &'static str {
        match self {
            Self::Error => "❌",
            Self::Warning => "⚠️",
            Self::Info => "ℹ️",
            Self::Success => "✅",
            Self::Debug => "🔍",
        }
    }
}

/// Callback type invoked for every emitted log line.
pub type LogCallback = Arc<dyn Fn(&str) + Send + Sync>;

/// Maximum number of recent formatted lines retained in memory for quick inspection.
const MAX_RECENT_LINES: usize = 200;

/// Non-blocking, fire-and-forget background file logger with size-based rotation.
#[derive(Clone)]
pub struct AsyncFileLogger {
    tx: SyncSender<String>,
    path: PathBuf,
}

impl std::fmt::Debug for AsyncFileLogger {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AsyncFileLogger")
            .field("path", &self.path)
            .finish()
    }
}

impl AsyncFileLogger {
    /// Spawns a background writer thread for `path`, rotating to `<path>.1` when size >= `max_bytes`.
    pub fn start(path: impl Into<PathBuf>, max_bytes: u64) -> Self {
        let path = path.into();
        let worker_path = path.clone();
        let (tx, rx) = mpsc::sync_channel::<String>(1024);

        let _ = std::thread::Builder::new()
            .name("vnchkey-logger".to_string())
            .spawn(move || {
                if let Some(parent) = worker_path.parent() {
                    if !parent.as_os_str().is_empty() {
                        let _ = fs::create_dir_all(parent);
                    }
                }
                while let Ok(first) = rx.recv() {
                    rotate_if_needed(&worker_path, max_bytes);
                    if let Ok(file) = OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(&worker_path)
                    {
                        let mut writer = BufWriter::new(file);
                        let _ = writeln!(writer, "{first}");
                        while let Ok(next) = rx.try_recv() {
                            let _ = writeln!(writer, "{next}");
                        }
                        let _ = writer.flush();
                    }
                }
            });

        Self { tx, path }
    }

    /// Returns the log file path.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Enqueues a log line without blocking the caller; drops silently if the buffer is full.
    #[inline]
    pub fn write_line(&self, line: &str) {
        let _ = self.tx.try_send(line.to_string());
    }

    /// Creates a `LogCallback` closure backed by this `AsyncFileLogger`.
    pub fn into_callback(self) -> LogCallback {
        Arc::new(move |line: &str| {
            self.write_line(line);
        })
    }
}

fn rotate_if_needed(path: &Path, max_bytes: u64) {
    if max_bytes == 0 {
        return;
    }
    if let Ok(meta) = fs::metadata(path) {
        if meta.len() >= max_bytes {
            let mut backup = path.as_os_str().to_os_string();
            backup.push(".1");
            let backup_path = PathBuf::from(backup);
            let _ = fs::remove_file(&backup_path);
            let _ = fs::rename(path, &backup_path);
            // Touch a fresh empty file so readers don't see ENOENT transiently.
            let _ = File::create(path);
        }
    }
}

/// Formats current UTC time-of-day as `HH:MM:SS.mmm` without external crates.
fn format_timestamp() -> String {
    let dur = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let total_secs = dur.as_secs() % 86_400;
    let hours = total_secs / 3_600;
    let mins = (total_secs % 3_600) / 60;
    let secs = total_secs % 60;
    let millis = dur.subsec_millis();
    format!("{hours:02}:{mins:02}:{secs:02}.{millis:03}")
}

/// Engine-embedded debug logger (disabled by default for zero hot-path overhead).
#[derive(Clone)]
pub struct DebugLogger {
    enabled: bool,
    verbose: bool,
    callback: Option<LogCallback>,
    recent: VecDeque<String>,
    file_path: Option<PathBuf>,
}

impl std::fmt::Debug for DebugLogger {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DebugLogger")
            .field("enabled", &self.enabled)
            .field("verbose", &self.verbose)
            .field("recent_len", &self.recent.len())
            .field("file_path", &self.file_path)
            .finish()
    }
}

impl Default for DebugLogger {
    fn default() -> Self {
        Self::new()
    }
}

impl DebugLogger {
    /// Creates a disabled `DebugLogger`.
    pub fn new() -> Self {
        Self {
            enabled: false,
            verbose: true,
            callback: None,
            recent: VecDeque::new(),
            file_path: None,
        }
    }

    /// Enables or disables logging.
    #[inline]
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// Returns whether logging is currently enabled.
    #[inline]
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Enables or disables `LogLevel::Debug` verbose per-keystroke logs.
    #[inline]
    pub fn set_verbose(&mut self, verbose: bool) {
        self.verbose = verbose;
    }

    /// Returns whether verbose logging is enabled.
    #[inline]
    pub fn is_verbose(&self) -> bool {
        self.verbose
    }

    /// Attaches or clears a custom `LogCallback` (used by tests or OS file writers).
    pub fn set_callback(&mut self, callback: Option<LogCallback>) {
        self.callback = callback;
    }

    /// Attaches an `AsyncFileLogger` writing to `path` with `max_bytes` rotation.
    pub fn attach_file(&mut self, path: impl Into<PathBuf>, max_bytes: u64) {
        let p = path.into();
        if self.file_path.as_ref() == Some(&p) && self.callback.is_some() {
            return;
        }
        let logger = AsyncFileLogger::start(p.clone(), max_bytes);
        self.file_path = Some(p);
        self.callback = Some(logger.into_callback());
    }

    /// Detaches any attached file logger.
    pub fn detach_file(&mut self) {
        self.file_path = None;
        self.callback = None;
    }

    /// Lazily formats and emits a log entry only when enabled (and verbose if `Debug`).
    #[inline]
    pub fn log_lazy<F>(&mut self, level: LogLevel, source: &str, build_msg: F)
    where
        F: FnOnce() -> String,
    {
        if !self.enabled {
            return;
        }
        if level == LogLevel::Debug && !self.verbose {
            return;
        }
        let msg = build_msg();
        let ts = format_timestamp();
        let line = if source.is_empty() {
            format!("[{ts}] {} {msg}", level.tag())
        } else {
            format!("[{ts}] {} [{source}] {msg}", level.tag())
        };
        if self.recent.len() >= MAX_RECENT_LINES {
            self.recent.pop_front();
        }
        self.recent.push_back(line.clone());
        if let Some(cb) = &self.callback {
            cb(&line);
        }
    }

    /// Returns a snapshot of recent in-memory log lines.
    pub fn recent_lines(&self) -> Vec<String> {
        self.recent.iter().cloned().collect()
    }

    /// Clears the in-memory ring buffer.
    pub fn clear(&mut self) {
        self.recent.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Mutex;

    #[test]
    fn test_disabled_logger_never_evaluates_closure() {
        let mut logger = DebugLogger::new();
        let evaluated = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&evaluated);

        logger.log_lazy(LogLevel::Info, "Engine", || {
            flag.store(true, Ordering::SeqCst);
            "should not run".to_string()
        });
        assert!(!evaluated.load(Ordering::SeqCst));
        assert!(logger.recent_lines().is_empty());
    }

    #[test]
    fn test_enabled_logger_invokes_callback_and_respects_verbose() {
        let mut logger = DebugLogger::new();
        logger.set_enabled(true);
        logger.set_verbose(false);

        let captured: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let cap_clone = Arc::clone(&captured);
        logger.set_callback(Some(Arc::new(move |line: &str| {
            cap_clone.lock().unwrap().push(line.to_string());
        })));

        logger.log_lazy(LogLevel::Debug, "Telex", || "verbose key".to_string());
        assert!(captured.lock().unwrap().is_empty());

        logger.log_lazy(LogLevel::Info, "Bigram", || "chè + her -> hẻ".to_string());
        let lines = captured.lock().unwrap();
        assert_eq!(lines.len(), 1);
        assert!(lines[0].contains("[Bigram] chè + her -> hẻ"));
        assert_eq!(logger.recent_lines().len(), 1);
    }

    #[test]
    fn test_async_file_logger_writes_and_rotates() {
        let dir = std::env::temp_dir().join("vnchkey_logger_test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let log_path = dir.join("vnchkey-debug.log");
        let backup_path = dir.join("vnchkey-debug.log.1");

        {
            let file_logger = AsyncFileLogger::start(&log_path, 80);
            for i in 0..10 {
                file_logger.write_line(&format!("[00:00:0{i}.000] ℹ️ [Test] entry number {i} padding"));
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            // Allow background worker to flush
            std::thread::sleep(std::time::Duration::from_millis(60));
        }

        assert!(log_path.exists());
        assert!(backup_path.exists(), "expected rotated .1 backup log file");
        let _ = fs::remove_dir_all(&dir);
    }
}
