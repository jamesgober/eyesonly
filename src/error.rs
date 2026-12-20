//! The crate's error type.

use core::fmt;

/// What can go wrong.
///
/// No variant carries secret data, and none ever will: an error is safe
/// to log.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Error {
    /// A strict secret was asked for, and this platform or build has no
    /// way to lock memory. Build with the `std` feature on a supported
    /// system, or use the non-strict constructor and read
    /// [`Secret::protection`](crate::Secret::protection).
    LockUnsupported,
    /// A strict secret was asked for, and the operating system refused to
    /// lock the memory. The usual cause is the limit on locked memory:
    /// raise `RLIMIT_MEMLOCK` (`ulimit -l`) on Unix, or lock fewer
    /// secrets at once.
    LockRefused,
    /// The bytes are not valid UTF-8, so they cannot become a
    /// [`SecretString`](crate::SecretString).
    InvalidUtf8,
}

impl Error {
    /// A short, stable code for this error, for logs and metrics.
    ///
    /// ```
    /// assert_eq!(eyesonly::Error::LockRefused.code(), "lock_refused");
    /// ```
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::LockUnsupported => "lock_unsupported",
            Self::LockRefused => "lock_refused",
            Self::InvalidUtf8 => "invalid_utf8",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::LockUnsupported => "memory locking is not available on this platform or build",
            Self::LockRefused => "the operating system refused to lock the memory",
            Self::InvalidUtf8 => "the secret bytes are not valid UTF-8",
        })
    }
}

#[cfg(feature = "std")]
#[cfg_attr(docsrs, doc(cfg(feature = "std")))]
impl std::error::Error for Error {}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn test_error_codes_are_distinct_and_messages_non_empty() {
        let all = [
            Error::LockUnsupported,
            Error::LockRefused,
            Error::InvalidUtf8,
        ];
        for (i, a) in all.iter().enumerate() {
            assert!(!a.to_string().is_empty());
            for b in &all[i + 1..] {
                assert_ne!(a.code(), b.code());
            }
        }
    }
}
