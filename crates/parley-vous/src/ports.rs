//! Operating-system implementations of the core's non-filesystem ports.

use parley_vous_core::port::{
    Clock, EnvError, EnvErrorKind, Environment, MonotonicNanos, Randomness, StreamError,
    StreamName, Streams, UnixMillis,
};
use std::ffi::OsString;
use std::io::{self, Write};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// Unbuffered delivery to the process's stdout and stderr. Each write holds the stream lock
/// through its flush so a deferred write error belongs to the call that caused it.
#[derive(Debug, Default)]
pub struct NativeStreams;

impl Streams for NativeStreams {
    fn write(&mut self, stream: StreamName, bytes: &[u8]) -> Result<(), StreamError> {
        fn deliver(mut target: impl Write, bytes: &[u8]) -> io::Result<()> {
            target.write_all(bytes)?;
            target.flush()
        }
        match stream {
            StreamName::Stdout => deliver(io::stdout().lock(), bytes),
            StreamName::Stderr => deliver(io::stderr().lock(), bytes),
        }
        .map_err(|e| StreamError::new(stream, e.to_string()))
    }
}

/// The operating system's environment, working directory and home directory.
#[derive(Debug, Default)]
pub struct NativeEnvironment;

fn unicode(value: OsString) -> Result<String, EnvError> {
    value
        .into_string()
        .map_err(|_| EnvError::new(EnvErrorKind::NotUnicode, "invalid UTF-8".into()))
}

impl Environment for NativeEnvironment {
    fn var(&self, name: &str) -> Result<Option<String>, EnvError> {
        if name.is_empty() || name.contains(['=', '\0']) {
            return Err(EnvError::new(
                EnvErrorKind::Unavailable,
                "invalid environment variable name".into(),
            ));
        }
        std::env::var_os(name).map(unicode).transpose()
    }

    fn current_dir(&self) -> Result<String, EnvError> {
        let cwd = std::env::current_dir()
            .map_err(|e| EnvError::new(EnvErrorKind::Unavailable, e.to_string()))?;
        unicode(cwd.into_os_string())
    }

    fn home_dir(&self) -> Result<Option<String>, EnvError> {
        let home = std::env::home_dir()
            .map(|p| unicode(p.into_os_string()))
            .transpose()?;
        Ok(home.filter(|path| std::path::Path::new(path).is_absolute()))
    }
}

/// A process argument cannot be represented in a bridge JSON string (ADR 0001, Table 7).
/// Its position after the program name is safe to report; the argument itself is never retained.
#[derive(Debug, PartialEq, Eq)]
pub struct NonUnicodeArgument {
    /// Zero-based index into the arguments after the program name.
    pub index: usize,
}

impl NonUnicodeArgument {
    /// The adapter refusal callers can match across language boundaries.
    pub const CODE: &'static str = "bridge.not_unicode";
}

impl std::fmt::Display for NonUnicodeArgument {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} at argv[{}]", Self::CODE, self.index)
    }
}

impl std::error::Error for NonUnicodeArgument {}

/// Collects arguments after the program name without lossy replacement.
///
/// # Errors
///
/// Returns [`NonUnicodeArgument`] with the first argument position that cannot cross
/// the UTF-8 bridge boundary.
pub fn process_arguments() -> Result<Vec<String>, NonUnicodeArgument> {
    std::env::args_os()
        .skip(1)
        .enumerate()
        .map(|(index, arg)| arg.into_string().map_err(|_| NonUnicodeArgument { index }))
        .collect()
}

/// Unix wall time and a monotonic clock with an instance-local origin.
#[derive(Debug)]
pub struct NativeClock(Instant);

impl Default for NativeClock {
    fn default() -> Self {
        Self(Instant::now())
    }
}

impl Clock for NativeClock {
    fn wall(&mut self) -> UnixMillis {
        let millis = match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(elapsed) => i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX),
            Err(before) => {
                let millis = before.duration().as_nanos().div_ceil(1_000_000);
                i64::try_from(millis).map_or(i64::MIN, |value| -value)
            }
        };
        UnixMillis::new(millis)
    }
    fn monotonic(&mut self) -> MonotonicNanos {
        MonotonicNanos::new(u64::try_from(self.0.elapsed().as_nanos()).unwrap_or(u64::MAX))
    }
}

/// The operating system's cryptographic randomness. A failed random source cannot run the
/// core, whose randomness port is infallible. Such a failure unwinds the caller.
#[derive(Debug, Default)]
pub struct NativeRandomness;

impl Randomness for NativeRandomness {
    #[allow(
        clippy::expect_used,
        reason = "the core cannot continue without OS entropy; no substitute is safe"
    )]
    fn fill(&mut self, dest: &mut [u8]) {
        getrandom::fill(dest).expect("operating-system randomness unavailable");
    }
}
