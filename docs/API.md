<h1 align="center">
    <img width="99" alt="Rust logo" src="https://raw.githubusercontent.com/jamesgober/rust-collection/72baabd71f00e14aa9184efcb16fa3deddda3a0a/assets/rust-logo.svg">
    <br><b>eyesonly</b><br>
    <sub><sup>API REFERENCE</sup></sub>
</h1>
<div align="center">
    <sup>
        <a href="../README.md" title="Project Home"><b>HOME</b></a>
        <span>&nbsp;│&nbsp;</span>
        <a href="./README.md" title="Documentation"><b>DOCS</b></a>
        <span>&nbsp;│&nbsp;</span>
        <span>API</span>
    </sup>
</div>
<br>

## Table of contents

- [Features](#features)
- [Which type to use](#which-type-to-use)
- [`Secret<T>`](#secrett)
  - [Making a secret](#making-a-secret)
  - [`Secret::new`](#secretnew)
  - [`Secret::strict`](#secretstrict)
  - [`init_with_mut`, `init_with`, `try_init_with`](#init_with_mut-init_with-try_init_with)
  - [`SecretBytes::zeroed`](#secretbyteszeroed)
  - [Reading: `expose_secret`, `with`](#reading-expose_secret-with)
  - [Changing: `expose_secret_mut`, `with_mut`](#changing-expose_secret_mut-with_mut)
  - [`ct_eq`](#ct_eq)
  - [`protection`](#protection)
  - [`into_string` and `into_bytes`](#into_string-and-into_bytes)
  - [Traits a secret has, and does not have](#traits-a-secret-has-and-does-not-have)
- [Type aliases](#type-aliases)
- [`Protection`](#protection-1)
- [`Error`](#error)
- [Traits](#traits)
  - [`ExposeSecret` and `ExposeSecretMut`](#exposesecret-and-exposesecretmut)
  - [`Wipe`](#wipe)
  - [`CloneableSecret`](#cloneablesecret)
  - [`IntoSecret`](#intosecret)
  - [`SerializableSecret`](#serializablesecret)
- [Free functions](#free-functions)
  - [`ct_eq`](#ct_eq-1)
  - [`wipe_bytes`](#wipe_bytes)
- [`serde` feature](#serde-feature)
- [`zeroize` feature](#zeroize-feature)
  - [`Zeroized<T>`](#zeroizedt)
- [`VERSION`](#version)

## Features

| Feature | Default | What it adds |
|---|---|---|
| `std` | yes | Protected storage (page locking, dump and fork exclusion, guard pages) and `std::error::Error` for `Error`. Without it the crate is `no_std` and needs `alloc`. |
| `serde` | no | `Deserialize` for secrets; `Serialize` for types that implement `SerializableSecret`. |
| `zeroize` | no | `Zeroize` and `ZeroizeOnDrop` for `Secret`; `Zeroized<T>`. |

## Which type to use

| You have | Use |
|---|---|
| A password, token or other text | `SecretString` |
| Raw bytes of a length known at run time | `SecretBytes` |
| A fixed-size key | `Secret<[u8; N]>` |
| Several values of one type | `SecretSlice<T>` |
| A struct of your own | `Secret<YourType>` with a `Wipe` implementation |

Prefer `SecretString` to `Secret<String>` and `SecretSlice<T>` to `Secret<Vec<T>>`: the first of
each pair keeps the contents in protected memory, the second only the pointer to them.

## `Secret<T>`

```rust
pub struct Secret<T: ?Sized + Wipe> { /* private */ }
```

Owns one `T` at a fixed place in memory. With `std`, that place is locked in RAM, left out of
crash dumps and hidden from forked children where the operating system allows. On drop the value
is wiped with `Wipe::wipe`, dropped, and its storage zeroed.

`Secret<T>` is `Send` when `T` is `Send` and `Sync` when `T` is `Sync`. It is the size of a pointer
(two for `str` and slices) plus four bytes.

### Making a secret

`Secret::from` and `.into()` accept:

| From | Makes | Notes |
|---|---|---|
| `T` | `Secret<T>` | The value is moved in. |
| `Box<T>` | `Secret<T>` | Moved in; the box's memory is wiped and freed. |
| `String` | `SecretString` | Moved in; the string's buffer is wiped. |
| `&str` | `SecretString` | Copied in. |
| `Box<str>` | `SecretString` | Moved in; the box's memory is wiped. |
| `Vec<T>` | `SecretSlice<T>` | Elements moved in; the buffer and its spare capacity are wiped. |
| `Box<[T]>` | `SecretSlice<T>` | As for `Vec<T>`. |
| `&[T]` where `T: Clone` | `SecretSlice<T>` | Elements cloned in. |

```rust
use eyesonly::{Secret, SecretBytes, SecretString};

let password = SecretString::from("hunter2");
let key = Secret::from([0x2Au8; 32]);
let token: SecretBytes = vec![1, 2, 3, 4].into();
```

None of these can fail. If the system will not lock the memory the secret is stored without the
lock, and `protection()` says so.

Name the target type when the source is a `String`, `Vec` or `Box`: `Secret::from(a_string)` on
its own could mean `Secret<String>` or `SecretString`, and the compiler asks which.

`SecretString` also implements `FromStr`, so it works as an argument type in command-line parsers,
and every sized `Secret<T: Default>`, `SecretString` and `SecretSlice<T>` implements `Default`.

### `Secret::new`

```rust
pub fn new(boxed: Box<T>) -> Secret<T>
```

Takes a boxed value, as `secrecy::SecretBox::new` does. Works for `Box<T>`, `Box<str>` and
`Box<[T]>`. The value is moved into the secret's own storage and the box's memory is wiped.

```rust
use eyesonly::{Secret, SecretString};

let key = Secret::new(Box::new([9u8; 32]));
let name: SecretString = Secret::new("ada".into());
```

### `Secret::strict`

```rust
pub fn strict<V: IntoSecret<T>>(value: V) -> Result<Secret<T>, Error>
```

Stores the value only if its memory was locked in RAM. Accepts everything `Secret::from` does.

Returns `Error::LockRefused` if the system refused the lock (usually the limit on locked memory)
and `Error::LockUnsupported` if the platform or build cannot lock at all. In both cases the value
is wiped and dropped.

```rust
use eyesonly::{Error, SecretString};

match SecretString::strict("hunter2") {
    Ok(password) => assert!(password.protection().locked),
    Err(Error::LockRefused) => { /* raise the limit, or decide to go on without */ }
    Err(other) => println!("not stored: {other}"),
}
```

### `init_with_mut`, `init_with`, `try_init_with`

```rust
pub fn init_with_mut(ctr: impl FnOnce(&mut T)) -> Secret<T> where T: Default
pub fn init_with(ctr: impl FnOnce() -> T) -> Secret<T>
pub fn try_init_with<E>(ctr: impl FnOnce() -> Result<T, E>) -> Result<Secret<T>, E>
```

`init_with_mut` creates `T::default()` inside the secret and lets the closure fill it in, so the
value never exists anywhere else. Use it for keys.

```rust
use eyesonly::Secret;

let key = Secret::<[u8; 32]>::init_with_mut(|k| k.fill(0x5A));
```

`init_with` and `try_init_with` store what the closure returns. Unlike in `secrecy`, they need no
`Clone` bound.

### `SecretBytes::zeroed`

```rust
pub fn zeroed(len: usize) -> SecretBytes
```

`len` zero bytes, to be filled in place through `expose_secret_mut` or `with_mut`.

```rust
use eyesonly::{ExposeSecretMut, SecretBytes};

let mut key = SecretBytes::zeroed(32);
key.expose_secret_mut().copy_from_slice(&[7; 32]);
```

### Reading: `expose_secret`, `with`

```rust
fn expose_secret(&self) -> &T                           // ExposeSecret
pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R
```

`expose_secret` borrows the value. The name is the same everywhere so that a search for it finds
every read. `with` passes the value to a closure and returns what the closure returns, which keeps
the borrow short.

```rust
use eyesonly::{ExposeSecret, SecretString};

let password = SecretString::from("hunter2");
let length = password.expose_secret().len();
let long_enough = password.with(|p| p.len() >= 7);
```

### Changing: `expose_secret_mut`, `with_mut`

```rust
fn expose_secret_mut(&mut self) -> &mut T               // ExposeSecretMut
pub fn with_mut<R>(&mut self, f: impl FnOnce(&mut T) -> R) -> R
```

A `SecretString` or slice cannot change length: its storage is a fixed size, which is what keeps a
growing buffer from leaving copies behind.

### `ct_eq`

```rust
pub fn ct_eq(&self, candidate: impl AsRef<[u8]>) -> bool   // T: AsRef<[u8]>
```

Compares the secret's bytes with a candidate without stopping at the first difference. Available
for `SecretString`, `SecretBytes`, byte arrays and any `T: AsRef<[u8]>`.

```rust
use eyesonly::SecretString;

let token = SecretString::from("s3cr3t-token");
assert!(token.ct_eq("s3cr3t-token"));
assert!(!token.ct_eq("s3cr3t-tokeN"));
```

For passwords, store a hash made by a password-hashing function and let that function check it.

### `protection`

```rust
pub fn protection(&self) -> Protection
```

What the operating system did for this secret. See [`Protection`](#protection-1).

### `into_string` and `into_bytes`

```rust
pub fn into_string(self) -> Result<SecretString, Error>    // SecretBytes
pub fn into_bytes(self) -> SecretBytes                     // SecretString
```

Change between text and bytes without copying. `into_string` returns `Error::InvalidUtf8`, and
drops the secret, if the bytes are not valid UTF-8.

### Traits a secret has, and does not have

| Trait | |
|---|---|
| `Debug` | Always prints `[REDACTED]`. |
| `Clone` | Only for `Secret<T: CloneableSecret>`, `SecretString` and `SecretSlice<T: CloneableSecret>`. |
| `Default` | For `T: Default`, `SecretString`, `SecretSlice<T>`. |
| `From` | See [Making a secret](#making-a-secret). |
| `FromStr` | `SecretString` only; never fails. |
| `Wipe` | Wipes the value in place and leaves the secret usable. |
| `Display`, `PartialEq`, `Eq`, `Hash`, `Ord`, `Deref` | Not implemented, on purpose. |

## Type aliases

```rust
pub type SecretBox<T>   = Secret<T>;      // the name secrecy uses
pub type SecretString   = Secret<str>;
pub type SecretSlice<T> = Secret<[T]>;
pub type SecretBytes    = Secret<[u8]>;
```

## `Protection`

```rust
#[non_exhaustive]
pub struct Protection {
    pub locked: bool,
    pub dump_excluded: bool,
    pub fork_excluded: bool,
    pub guard_pages: bool,
}
```

| Field | Meaning when `true` |
|---|---|
| `locked` | The memory is locked in RAM and is not written to swap. |
| `dump_excluded` | The memory is left out of crash dumps the operating system writes. |
| `fork_excluded` | A forked child sees zeros, not the value. Always `true` where there is no `fork`. |
| `guard_pages` | The memory sits between pages that cannot be read or written. |

| Item | |
|---|---|
| `Protection::NONE` | All `false`: a value on the ordinary heap. |
| `Protection::supported()` | What this platform and build can provide. `const`. |
| `is_complete(&self)` | `true` if everything the platform supports was applied. |

```rust
use eyesonly::{Protection, Secret};

let key = Secret::from([0u8; 32]);
let got = key.protection();
if Protection::supported().locked && !got.locked {
    // The lock was refused: most likely the limit on locked memory.
}
```

[PLATFORM-NOTES.md](./PLATFORM-NOTES.md) says what each field covers on each system.

## `Error`

```rust
#[non_exhaustive]
pub enum Error {
    LockUnsupported,
    LockRefused,
    InvalidUtf8,
}
```

| Variant | From | `code()` |
|---|---|---|
| `LockUnsupported` | `Secret::strict` on a platform or build that cannot lock memory | `lock_unsupported` |
| `LockRefused` | `Secret::strict` when the system refused the lock | `lock_refused` |
| `InvalidUtf8` | `SecretBytes::into_string` | `invalid_utf8` |

`Error` is `Copy`, implements `Display`, and with `std` implements `std::error::Error`. `code()`
returns a short stable name for logs and metrics. No error carries any part of a secret.

## Traits

### `ExposeSecret` and `ExposeSecretMut`

```rust
pub trait ExposeSecret<S: ?Sized> { fn expose_secret(&self) -> &S; }
pub trait ExposeSecretMut<S: ?Sized> { fn expose_secret_mut(&mut self) -> &mut S; }
```

Implemented by `Secret<T>`. Bring them into scope to call the methods.

### `Wipe`

```rust
pub trait Wipe {
    fn wipe(&mut self);
}
```

A value that can overwrite its own contents. `Secret` calls it before dropping the value, which is
how memory the value owns elsewhere gets cleared. After `wipe` the value must still be valid to
use and to drop.

Implemented for the integer and float types, `bool`, `char`, `()`, arrays, slices, `str`, `String`,
`Vec<T>`, `Box<T>`, `Option<T>`, tuples of up to four, and `Secret<T>` itself.

```rust
use eyesonly::{Secret, Wipe};

struct Login {
    user: String,
    password: String,
}

impl Wipe for Login {
    fn wipe(&mut self) {
        self.user.wipe();
        self.password.wipe();
    }
}

let login = Secret::from(Login { user: "ada".into(), password: "hunter2".into() });
```

The secret's own storage is zeroed after `wipe` whatever `wipe` did, so a struct of plain fields is
cleared even if its `wipe` forgets one.

### `CloneableSecret`

```rust
pub trait CloneableSecret: Clone + Wipe {}
```

Marks a type whose secrets may be cloned. Implemented for the integer types and arrays of them.
Implement it for your own type to make `Secret<YourType>` `Clone`.

### `IntoSecret`

```rust
pub trait IntoSecret<T: ?Sized + Wipe>: /* sealed */ {}
```

The values a `Secret<T>` can be made from: the bound on `Secret::strict`. It cannot be implemented
outside the crate. Use it to write a function that accepts whatever `Secret::from` accepts.

### `SerializableSecret`

```rust
pub trait SerializableSecret: Serialize {}    // feature "serde"
```

Marks a type whose secrets may be serialized. Nothing implements it by default.

## Free functions

### `ct_eq`

```rust
pub fn ct_eq(secret: &[u8], candidate: &[u8]) -> bool
```

Compares two byte strings without a data-dependent exit. Every byte of `candidate` is looked at
whatever the result. Different lengths give `false`. The time depends on the candidate's length;
treat the length of a secret as something an attacker can learn.

### `wipe_bytes`

```rust
pub fn wipe_bytes(bytes: &mut [u8])
```

Overwrites a byte slice with zeros using volatile writes, which the compiler has to keep. For
buffers of your own that held secret bytes.

## `serde` feature

`Secret<T>` implements `Deserialize` when `T: Wipe + DeserializeOwned`, as do `SecretString` and
`SecretSlice<T>`. An error from reading a secret says `invalid value for a secret` and nothing
more, because the usual message quotes the value it could not read.

```rust
use eyesonly::SecretString;
use serde::Deserialize;

#[derive(Deserialize)]
struct Config {
    user: String,
    password: SecretString,
}
```

`Secret<T>` implements `Serialize` only when `T: SerializableSecret`. Deriving `Serialize` on a
struct with a `SecretString` field therefore does not compile, which is the point: writing a secret
out has to be a decision.

The format's own buffers are outside the crate's reach. A secret read from JSON was in the input
text before it was in the `Secret`.

## `zeroize` feature

`Secret<T>` implements `zeroize::Zeroize` (it calls `Wipe::wipe`) and `ZeroizeOnDrop`.

### `Zeroized<T>`

```rust
pub struct Zeroized<T: Zeroize>(pub T);
```

Holds a type that implements `Zeroize` but not `Wipe`, such as a key type from another crate, so
it can go in a `Secret`. Its `Debug` prints `[REDACTED]`.

```rust
use eyesonly::{ExposeSecret, Secret, Zeroized};

let secret = Secret::from(Zeroized(their_key));
let key = &secret.expose_secret().0;
```

For a type of your own, implementing `Wipe` by calling `zeroize` is one line and needs no wrapper.

## `VERSION`

```rust
pub const VERSION: &str;
```

The crate version, from `Cargo.toml`.
