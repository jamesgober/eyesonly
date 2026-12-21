//! Hold secrets in memory.
//!
//! A [`Secret<T>`] owns one value and keeps it out of sight: it prints as
//! `[REDACTED]`, has no `==`, is wiped when dropped, and is read through
//! a call that is easy to find in review.
//!
//! ```
//! use eyesonly::{ExposeSecret, Secret, SecretString};
//!
//! let password = SecretString::from("hunter2");
//! let key = Secret::from([0x2Au8; 32]);
//!
//! // Nothing leaks through formatting.
//! assert_eq!(format!("{password:?}"), "[REDACTED]");
//!
//! // Reading is explicit.
//! assert_eq!(password.expose_secret().len(), 7);
//!
//! // Or use the value in place and let nothing out.
//! let first = key.with(|k| k[0]);
//! assert_eq!(first, 0x2A);
//!
//! // Compare tokens without a data-dependent exit.
//! assert!(password.ct_eq("hunter2"));
//! ```
//!
//! # What a secret gets
//!
//! | | Without `std` | With `std` (default) |
//! |---|---|---|
//! | Redacted `Debug`, no `Display`, no `==` | yes | yes |
//! | Wiped on drop, storage zeroed | yes | yes |
//! | Value never moves once stored | yes | yes |
//! | Locked in RAM (not swapped) | no | where the system allows |
//! | Left out of crash dumps | no | Linux, Android, Windows |
//! | Plain data hidden from forked children | no | Linux, Android, Apple |
//! | Guard pages around the storage | no | where memory is mapped |
//!
//! "Plain data" is text, bytes, numbers and arrays, slices and tuples of
//! them: a forked child sees zeros in their place. A value that owns
//! other memory, such as a struct with a `String` in it, is inherited as
//! usual, because zeroing it would leave the child with broken pointers.
//! Windows has no `fork`.
//!
//! The operating-system protections are requests, and a request can be
//! refused. [`Secret::protection`] reports what was done for a given
//! secret, [`Protection::supported`] what the platform can do, and
//! [`Secret::strict`] refuses to store a value that could not be locked.
//!
//! # A vault of named secrets
//!
//! With `std`, a `Vault` keeps secrets by name for the whole program.
//! An entry can live until it is removed, be used once, run out after a
//! time, last for a scope, or be handed to a storage trait as well. A
//! private entry can be matched against and used to derive keys, and
//! never fetched.
//!
//! ```
//! # #[cfg(feature = "std")] {
//! use std::time::Duration;
//! use eyesonly::{SecretBytes, SecretString, Vault};
//!
//! let vault = Vault::new();
//! vault.insert("db.password", SecretString::from("hunter2"))?;
//! vault
//!     .entry("reset.code")
//!     .once()
//!     .expires_in(Duration::from_secs(600))
//!     .insert(SecretString::from("481516"))?;
//! vault.entry("master.key").private().insert(SecretBytes::from(vec![0x42; 32]))?;
//!
//! // Use a secret in place.
//! let length = vault.with("db.password", |password: &str| password.len())?;
//! assert_eq!(length, 7);
//!
//! // Check a presented code without reading the stored one.
//! assert!(vault.matches("reset.code", "481516")?);
//!
//! // A private entry cannot be read back.
//! assert!(vault.with("master.key", |key: &[u8]| key.len()).is_err());
//! # }
//! # Ok::<(), eyesonly::Error>(())
//! ```
//!
//! Reading takes no lock on the secret, and removing an entry never
//! waits for readers: the secret is wiped as soon as the last reader
//! already inside has finished. Named keys are derived from private
//! entries through the `Kdf` trait, an optional `Observer` is told what
//! happens without ever being given a secret, and `Store` is the seam
//! for keeping a secret between runs.
//!
//! # What it does not do
//!
//! No library can hide memory from something that is allowed to read
//! it. A debugger, another process with the right privilege, the kernel,
//! a hypervisor and code running inside your own process can all read a
//! secret while it is in use. Page locking keeps a secret out of swap but
//! not out of a hibernation image. Dump exclusion covers the dumps the
//! operating system writes, not ones taken by other tools. The crate
//! narrows the ways a secret leaks by accident; it does not make a
//! compromised machine safe.
//!
//! Copies you make are yours to look after: `expose_secret().to_owned()`
//! or passing the value to a function that keeps it puts the secret back
//! in ordinary memory.
//!
//! # Coming from `secrecy`
//!
//! The names match `secrecy` 0.10: [`SecretBox`], [`SecretString`],
//! [`SecretSlice`], [`ExposeSecret`], [`ExposeSecretMut`],
//! [`CloneableSecret`] and `SerializableSecret`, with the same
//! constructors. The bound on the value's type is [`Wipe`] instead of
//! `zeroize::Zeroize`; the README lists the differences.
//!
//! # Features
//!
//! * `std` (default): the operating-system protections, the vault and
//!   `std::error::Error`. Without it the crate is `no_std` and needs
//!   `alloc`.
//! * `serde`: `Deserialize` for secrets, and `Serialize` for types that
//!   opt in with `SerializableSecret`.
//! * `zeroize`: `zeroize::Zeroize` for [`Secret`], and `Zeroized` to hold
//!   a type that implements `Zeroize` but not [`Wipe`].
//! * `crypt-io`: HKDF for the vault's derived keys, from the `crypt-io`
//!   crate. Needs Rust 1.85.
//!
//! With no feature beyond `std` the crate has no dependencies.

#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic))]

extern crate alloc;
// The unit tests use thread-locals whether or not the `std` feature is on.
#[cfg(all(test, not(feature = "std")))]
extern crate std;

mod ct;
mod error;
mod mem;
mod protection;
mod secret;
#[cfg(feature = "std")]
mod sys;
#[cfg(feature = "std")]
mod vault;
mod wipe;

#[cfg(feature = "serde")]
mod serde_impl;
#[cfg(feature = "zeroize")]
mod zeroize_impl;

pub use crate::ct::ct_eq;
pub use crate::error::Error;
pub use crate::protection::Protection;
pub use crate::secret::{
    CloneableSecret, ExposeSecret, ExposeSecretMut, IntoSecret, Secret, SecretBox, SecretBytes,
    SecretSlice, SecretString,
};
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub use crate::serde_impl::SerializableSecret;
#[cfg(feature = "std")]
#[cfg_attr(docsrs, doc(cfg(feature = "std")))]
pub use crate::vault::{
    Clock, EntryBuilder, Event, EventKind, Guard, Handle, Kdf, KdfError, Observer, Scope, Store,
    StoreError, Vault, VaultBuilder,
};
#[cfg(feature = "crypt-io")]
#[cfg_attr(docsrs, doc(cfg(feature = "crypt-io")))]
pub use crate::vault::{HkdfSha256, HkdfSha512};
pub use crate::wipe::{wipe_bytes, Wipe};
#[cfg(feature = "zeroize")]
#[cfg_attr(docsrs, doc(cfg(feature = "zeroize")))]
pub use crate::zeroize_impl::Zeroized;

// Compile and run the examples in the README with the rest of the docs.
#[cfg(all(doctest, feature = "std"))]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

/// The version of this crate.
///
/// ```
/// assert!(!eyesonly::VERSION.is_empty());
/// ```
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
