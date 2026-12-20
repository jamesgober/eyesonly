<h1 align="center">
    <img width="99" alt="Rust logo" src="https://raw.githubusercontent.com/jamesgober/rust-collection/72baabd71f00e14aa9184efcb16fa3deddda3a0a/assets/rust-logo.svg">
    <br>
    <b>eyesonly</b>
    <br>
    <sub>
        <sup>SECRETS IN MEMORY</sup>
    </sub>
</h1>

<p align="center">
    <a href="https://crates.io/crates/eyesonly"><img src="https://img.shields.io/crates/v/eyesonly.svg" alt="Crates.io"></a>
    <a href="https://crates.io/crates/eyesonly" alt="Download"><img alt="Crates.io Downloads" src="https://img.shields.io/crates/d/eyesonly?color=%230099ff"></a>
    <a href="https://docs.rs/eyesonly"><img src="https://docs.rs/eyesonly/badge.svg" alt="Documentation"></a>
    <a href="https://github.com/jamesgober/eyesonly/actions"><img alt="GitHub CI" src="https://github.com/jamesgober/eyesonly/actions/workflows/ci.yml/badge.svg"></a>
    <a href="https://github.com/rust-lang/rfcs/blob/master/text/2495-min-rust-version.md"><img alt="MSRV" src="https://img.shields.io/badge/MSRV-1.75%2B-blue"></a>
    <a href="#license"><img src="https://img.shields.io/badge/license-Apache--2.0%20OR%20MIT-blue.svg" alt="License"></a>
</p>

<p align="center">
    <b>Hold passwords, keys and tokens in memory without leaking them by accident</b>
    <br>
    <i>Redacted, wiped, locked in RAM, with no required dependencies</i>
</p>

<br>

<p>
    <strong>eyesonly</strong> gives a secret a type of its own. A <code>Secret</code> prints as <code>[REDACTED]</code>, cannot be compared with <code>==</code> or serialized by accident, is read through one call you can search for, and is wiped when it is dropped.
</p>

<p>
    With the default <code>std</code> feature the value also lives in memory that is locked in RAM, left out of crash dumps and hidden from forked children, between guard pages, wherever the operating system allows it. Each secret can tell you which of those it actually got, and a strict constructor refuses to store a value that could not be locked.
</p>

<p>
    The names follow <a href="https://crates.io/crates/secrecy"><code>secrecy</code></a>, so most code moves over by changing the import. It builds on Rust 1.75 and newer, on Linux, macOS, Windows, iOS, Android and WebAssembly, and without <code>std</code>.
</p>

```rust
use eyesonly::{ExposeSecret, Secret, SecretString};

let password = SecretString::from("hunter2");
let key = Secret::from([0x2Au8; 32]);

// Nothing leaks through formatting.
assert_eq!(format!("{password:?}"), "[REDACTED]");

// Reading is a call you can search for.
assert_eq!(password.expose_secret().len(), 7);

// Or use the value in place.
let first = key.with(|k| k[0]);

// Compare a presented token without a data-dependent exit.
assert!(password.ct_eq("hunter2"));

// Ask what the operating system did for this secret.
println!("{:?}", key.protection());
```

## What a secret gets

| | Without `std` | With `std` (default) |
|---|---|---|
| `Debug` prints `[REDACTED]`; no `Display`, `==` or `Hash` | yes | yes |
| No `Serialize` unless the type opts in | yes | yes |
| Wiped on drop, storage zeroed with volatile writes | yes | yes |
| Stored once, never moved or reallocated | yes | yes |
| Source `String` or `Vec` wiped when moved in | yes | yes |
| Comparison without a data-dependent exit | yes | yes |
| Locked in RAM, not written to swap | no | where the system allows |
| Left out of crash dumps | no | Linux, Android, Windows |
| Plain data hidden from forked children | no | Linux, Android, Apple systems |
| Guard pages around the storage | no | Linux, Android, Apple systems, Windows |

The operating-system protections are requests, and a request can be refused, most often because
of the limit on locked memory. `eyesonly` does not assume:

```rust
use eyesonly::{Error, Protection, SecretString};

// What can this platform do at all?
let can = Protection::supported();

// What did this secret get?
let token = SecretString::from("s3cr3t");
let got = token.protection();
if can.locked && !got.locked {
    // Stored, but not locked. Log it, raise the limit, or carry on.
}

// Or refuse to hold a secret that is not locked.
match SecretString::strict("s3cr3t") {
    Ok(locked) => assert!(locked.protection().locked),
    Err(Error::LockRefused) => { /* the system said no */ }
    Err(other) => { /* this platform cannot lock memory */ let _ = other; }
}
```

## Limits

I would rather you know what this does not do.

- **Nothing here stops something that is allowed to read your memory.** Root, a debugger, the
  kernel, a hypervisor and code running inside your own process can all read a secret while it
  exists. No library changes that.
- **A secret is exposed while you use it.** Reading a key puts it in registers and on the stack,
  and whatever you pass it to may copy it. `expose_secret().to_owned()` puts it back in ordinary
  memory.
- **The crate cannot clean up before the value arrived.** A password that came off a socket was in
  the network buffers first. A key built on the stack and passed to `Secret::from` leaves that
  stack slot behind. Build keys in place with `Secret::init_with_mut` or `SecretBytes::zeroed`.
- **Locking keeps a secret out of swap, not out of a hibernation image.**
- **Dump exclusion covers the dumps the operating system writes.** A dump taken by a debugger or
  another tool does not consult it. Apple systems have no such call at all.
- **Fork exclusion covers plain data:** text, bytes, numbers and arrays of them. A struct that
  owns other memory is inherited as usual, because zeroing it would break the child.
- **The protections cover the value itself.** `Secret<String>` protects the pointer, not the text.
  Use `SecretString` and `SecretSlice`.
- **The comparison is written in Rust.** It has no data-dependent exit and the compiler is kept
  from adding one, which is common practice and not a proof.

What each protection means on each system is in [docs/PLATFORM-NOTES.md](./docs/PLATFORM-NOTES.md),
and the threat model is in [docs/SECURITY.md](./docs/SECURITY.md).

## Coming from secrecy

`eyesonly` uses the names of `secrecy` 0.10: `SecretBox`, `SecretString`, `SecretSlice`,
`ExposeSecret`, `ExposeSecretMut`, `CloneableSecret`, `SerializableSecret`, with `new`,
`init_with_mut`, `init_with` and `try_init_with`. For most code the change is the dependency and
the import:

```diff
- use secrecy::{ExposeSecret, SecretBox, SecretString};
+ use eyesonly::{ExposeSecret, SecretBox, SecretString};
```

What `eyesonly` adds on top: storage that is locked, left out of dumps and hidden from forked
children; a report of what was applied; a strict constructor; `Secret::from` for unboxed values;
`with` and `with_mut`; `ct_eq`; and `Deserialize` errors that do not quote the value.

What is different:

| | `secrecy` 0.10 | `eyesonly` |
|---|---|---|
| Bound on the value's type | `zeroize::Zeroize` | `eyesonly::Wipe` |
| Required dependencies | `zeroize` | none |
| `Debug` output | `SecretBox<type>([REDACTED])` | `[REDACTED]` |
| `init_with`, `try_init_with` | need `T: Clone` | no `Clone` needed |
| `SecretBox::from(boxed)` with no type named | infers the type | needs the type named |
| Minimum Rust | 1.60 | 1.75 |

A type of your own needs a `Wipe` implementation where it had a `Zeroize` one. It is the same
shape:

```rust
use eyesonly::Wipe;

struct ApiKey([u8; 32]);

impl Wipe for ApiKey {
    fn wipe(&mut self) {
        self.0.wipe();
    }
}
```

For a type from another crate that only implements `Zeroize`, turn on the `zeroize` feature and
wrap it: `Secret::from(Zeroized(their_key))`.

## Features

- **Redaction by default** - `Debug` prints `[REDACTED]` and there is no `Display`, so a secret
  inside a struct you log stays out of the log.
- **One way to read** - `expose_secret()`, or `with(|value| ...)` to use the value in place.
- **Wiped on drop** - the value is wiped, dropped, and its storage zeroed with writes the compiler
  cannot remove. A `String` or `Vec` you hand over has its buffer wiped too.
- **No stray copies** - the value is stored once and never moves. Moving a `Secret` moves a
  pointer.
- **Protected storage** - locked in RAM, left out of crash dumps, hidden from forked children,
  between guard pages. Thousands of small secrets share a few locked pages.
- **Honest reporting** - `protection()` says what the system did, `Protection::supported()` what
  it can do, and `strict()` refuses a value that could not be locked.
- **Timing-safe comparison** - `ct_eq` for tokens, keys and MAC tags. No `==`.
- **Careful serde** - `Deserialize` behind the `serde` feature with errors that never quote the
  value; `Serialize` only for types that opt in.
- **No required dependencies** - `serde` and `zeroize` are optional. Without `std` the crate is
  `no_std` with `alloc`.

## Why Choose eyesonly?

### It tells you what it did

Page locking fails quietly on real systems: a container with a small lock limit, a phone, a
platform with no such call. A secret here reports what it actually got, and you can make failure
to lock an error.

### It is cheap enough to use everywhere

Reading a secret costs the same as reading a plain value. Making and dropping one costs about what
a `Box` does, because secrets share locked pages and do not get one each. The numbers are in
[docs/PERFORMANCE.md](./docs/PERFORMANCE.md).

### It does not oversell

The [Limits](#limits) section is part of the documentation, not a footnote.

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
eyesonly = "0.1"

# With optional features:
eyesonly = { version = "0.1", features = [
    "serde",      # Deserialize for secrets; Serialize for types that opt in
    "zeroize",    # Zeroize for Secret, and Zeroized<T> for Zeroize-only types
] }

# Without std: no operating-system protection, still redacted and wiped
eyesonly = { version = "0.1", default-features = false }
```

## Quick Start

```rust
use eyesonly::{ExposeSecret, ExposeSecretMut, Secret, SecretBytes, SecretString, Wipe};

fn main() {
    // Text. The String's own buffer is wiped once the text has moved in.
    let password = SecretString::from(String::from("hunter2"));

    // A key built in place, so it never exists anywhere else.
    let mut key = SecretBytes::zeroed(32);
    key.expose_secret_mut().fill(0x11); // fill from your random source

    // A fixed-size key.
    let fixed = Secret::<[u8; 32]>::init_with_mut(|k| k.fill(0x22));

    // A struct of your own.
    struct Login {
        user: String,
        password: SecretString,
    }
    impl Wipe for Login {
        fn wipe(&mut self) {
            self.user.wipe();
            self.password.wipe();
        }
    }
    let login = Secret::from(Login { user: "ada".into(), password: "pw".into() });

    // Reading.
    assert_eq!(password.expose_secret(), "hunter2");
    let sum: u32 = fixed.with(|k| k.iter().map(|&b| u32::from(b)).sum());
    assert_eq!(sum, 32 * 0x22);
    assert_eq!(login.expose_secret().user, "ada");

    // Checking a presented token.
    assert!(key.ct_eq([0x11; 32]));

    // Everything is wiped when it goes out of scope.
}
```

## Status

0.1.0 is the single-secret layer. Next come a growable secret buffer, a mode that makes a secret
unreadable between reads, encryption while idle, and a vault of named secrets with lifetimes and
derived keys. 0.x releases may change the API; changes are listed in the
[changelog](./CHANGELOG.md).

## Performance

On the machine these were measured on (Windows 11, x86-64), reading a 32-byte key takes 0.6 ns
whether it is a plain `Box`, a `secrecy` secret or an `eyesonly` secret. Making and dropping one
takes 18 ns, against 20 ns for a `Box` and 22 ns for `secrecy`. A secret larger than a quarter of
a chunk (4 KiB on most systems) gets a mapping of its own, which costs system calls. The full table and the method are in
[docs/PERFORMANCE.md](./docs/PERFORMANCE.md).

## Documentation & Resources

- [API reference](./docs/API.md): every public item with examples
- [Platform notes](./docs/PLATFORM-NOTES.md): what each protection means on each system
- [Security](./docs/SECURITY.md): the threat model, the limits, how the unsafe code is checked
- [Performance](./docs/PERFORMANCE.md): measurements and method
- [Changelog](./CHANGELOG.md) and [release notes](./docs/release/)
- [docs.rs/eyesonly](https://docs.rs/eyesonly)

## Version Compatibility

- **MSRV**: Rust 1.75.
- **Edition**: 2021.
- **Platforms**: Linux, macOS and Windows are tested. iOS, Android, WebAssembly, FreeBSD and bare
  metal are built in CI; where there is no backend, secrets are redacted and wiped and report that
  nothing more was applied.
- **API stability**: 0.x releases may change the API.
- **Features**: `std` (default), `serde`, `zeroize`.

### Development Setup

```bash
git clone https://github.com/jamesgober/eyesonly.git
cd eyesonly
cargo test --all-features
cargo clippy --all-targets --all-features -- -D warnings
cargo bench --manifest-path perf/Cargo.toml
```

To build on 1.75, copy `ci/msrv.lock` to `Cargo.lock` first: newer releases of some
dev-dependencies need a newer compiler.

## Contributing

Bug reports and pull requests are welcome. A protection that is reported as applied when it was
not is a bug of the highest priority. Before sending a change, run `cargo fmt --all`,
`cargo clippy --all-targets --all-features -- -D warnings` and `cargo test --all-features`.

<div id="license">
    <h2>License</h2>
    <p><b>eyesonly</b> is dual-licensed under either of:</p>
    <ul>
        <li><b>Apache License, Version 2.0</b>: see <a href="./LICENSE-APACHE" title="Apache-2.0 License">LICENSE-APACHE</a> or <a href="http://www.apache.org/licenses/LICENSE-2.0" title="Apache-2.0 License" target="_blank">apache.org/licenses/LICENSE-2.0</a></li>
        <li><b>MIT License</b>: see <a href="./LICENSE-MIT" title="MIT License">LICENSE-MIT</a> or <a href="https://opensource.org/licenses/MIT" title="MIT License" target="_blank">opensource.org/licenses/MIT</a></li>
    </ul>
    <p>at your option. The type and trait names follow <code>secrecy</code>, by the iqlusion developers.</p>
    <h3>Contribution</h3>
    <p>Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in <b>eyesonly</b> by you, as defined in the Apache-2.0 license, shall be dual-licensed as above, without any additional terms or conditions.</p>
    <p>Unless required by applicable law or agreed to in writing, software distributed under the Licenses is distributed on an <b>"AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND</b>, either express or implied.</p>
</div>

<div align="center">
  <h2></h2>
  <sup>COPYRIGHT <small>&copy;</small> 2026 <strong>JAMES GOBER.</strong></sup>
</div>
