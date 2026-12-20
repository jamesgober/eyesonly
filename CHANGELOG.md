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

[Unreleased]: https://github.com/jamesgober/eyesonly/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/jamesgober/eyesonly/releases/tag/v0.1.0
