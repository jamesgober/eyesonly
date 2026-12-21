<h1 align="center">
    <img width="90px" height="auto" src="https://raw.githubusercontent.com/jamesgober/jamesgober/main/media/icons/hexagon-3.svg" alt="Triple Hexagon">
    <br><b>CHANGELOG</b>
</h1>
<p>
  All notable changes to <code>eyesonly</code> are documented in this file. The format is based on <a href="https://keepachangelog.com/en/1.1.0/">Keep a Changelog</a>,
  and this project adheres to <a href="https://semver.org/spec/v2.0.0.html">Semantic Versioning</a>.
</p>

---

## [Unreleased]

## [0.2.0] - 2026-12-20

The vault: named secrets with lifetimes, for many threads.

### Added

- `Vault`: a set of named secrets, `Send + Sync` and cheap to clone. `insert`, `with`, `get`,
  `take`, `handle`, `remove`, `clear`, `contains`, `len`, `is_empty`. Needs `std`.
- Entry lifetimes through `Vault::entry`: `once()` for an entry that is used up by its first
  read, take or successful match; `expires_in()` for one that runs out on a monotonic clock;
  `Vault::scoped` for one that is removed when the returned `Scope` is dropped; `saved()` for one
  that is also written to a `Store`; `replace()` to rotate a secret in place.
- Private entries (`private()`): never fetched, only matched against and derived from.
- `Vault::matches`: compares a presented token or key with a stored one, with no data-dependent
  exit and without handing the stored value out.
- `Vault::derive` and the `Kdf` trait: a named key derived from one or more entries and a label,
  written straight into protected memory.
- `crypt-io` feature: `HkdfSha256` and `HkdfSha512`, HKDF from the `crypt-io` crate, for derived
  keys.
- `Handle`: a resolved name, for reading one secret many times at full speed. `Guard`: a secret
  borrowed from the vault.
- `Store`: the seam for keeping a secret between runs, with `Vault::load` and `Vault::erase`. The
  crate has no file format and does not encrypt at rest.
- `Observer`, `Event`, `EventKind`: an optional hook told about reads, expiries, failed matches,
  failed locks and strict-mode refusals, by entry name. It never receives any part of a secret.
- `Clock`: the monotonic clock timed entries are measured on, replaceable for tests and for
  platforms without one.
- `VaultBuilder::strict`: a vault that refuses any secret whose memory is not locked.
- `Error` variants `NotFound`, `AlreadyExists`, `Expired`, `Private`, `WrongType`, `NotBytes`,
  `InUse`, `Kdf`, `Store`, `NoStore`.

### Notes

- Reading a vault entry takes no lock on the secret. Removing or replacing an entry never waits
  for readers: the entry is closed at once and the secret is wiped when the last reader inside
  has finished. The rule that makes this safe is checked with the `loom` model checker and under
  Miri.
- The crate still has no required dependencies and still builds on Rust 1.75. The `crypt-io`
  feature needs Rust 1.85, which is that crate's minimum. `sha2`, which it depends on, raised its
  own minimum to 1.88 in 0.11.1, so on 1.85 to 1.87 pin `sha2` to 0.11.0.
- The vault compares tokens and keys. It does not check passwords: store a password hash and
  let the hashing function compare.

## [0.1.0] - 2026-12-20

The first release: one secret value, held properly.

### Added

- `Secret<T>`: a container that prints as `[REDACTED]`, has no `Display`, `PartialEq`, `Hash` or
  `Deref`, wipes its value on drop and zeroes the storage. The value is stored once and never
  moves, so moving a `Secret` leaves no copy behind.
- `SecretString`, `SecretSlice<T>`, `SecretBytes` and `SecretBox<T>` as names for the common
  shapes. A `String` or `Vec` passed in has its buffer wiped, spare capacity included.
- `ExposeSecret` and `ExposeSecretMut` to read and change the value, and `Secret::with` and
  `with_mut` to use it in place.
- With the `std` feature (default), protected storage: secrets are placed in memory that is locked
  in RAM, left out of crash dumps and hidden from forked children, between guard pages, on Linux,
  Android, Apple systems and Windows. Thousands of small secrets share a few locked pages.
- `Secret::protection` and `Protection` report what the operating system did for a secret, and
  `Protection::supported` what the platform can do. Nothing is assumed: a refused request shows
  as `false`.
- `Secret::strict` stores a value only if its memory could be locked, and returns
  `Error::LockRefused` or `Error::LockUnsupported` otherwise.
- `Secret::ct_eq` and the free function `ct_eq` compare bytes without a data-dependent exit.
- `Secret::init_with_mut`, `init_with`, `try_init_with` and `SecretBytes::zeroed` to build a value
  in place; `into_string` and `into_bytes` to change between text and bytes without a copy.
- `Wipe`, the trait a value implements to overwrite itself, with implementations for the integer
  and float types, `bool`, `char`, arrays, slices, `str`, `String`, `Vec`, `Box`, `Option` and
  small tuples. `wipe_bytes` clears a byte slice with volatile writes.
- `CloneableSecret` to opt a type in to `Clone`.
- `serde` feature: `Deserialize` for secrets, with errors that never quote the value, and
  `Serialize` only for types that implement `SerializableSecret`.
- `zeroize` feature: `Zeroize` and `ZeroizeOnDrop` for `Secret`, and `Zeroized<T>` to hold a type
  that implements `Zeroize` but not `Wipe`.
- Without `std` the crate is `no_std` with `alloc`: secrets are redacted and wiped, nothing is
  asked of the operating system, and `Protection` says so.

### Notes

- **Edition 2021, Rust 1.75 or newer.** 1.75 is the compiler Ubuntu 24.04 LTS ships, and nothing
  in the crate needs a newer one. The crate has no required dependencies, so the floor is its own.
- The names follow `secrecy` 0.10 so that most code moves over by changing the import. The
  README lists the differences.

[Unreleased]: https://github.com/jamesgober/eyesonly/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/jamesgober/eyesonly/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/jamesgober/eyesonly/releases/tag/v0.1.0
