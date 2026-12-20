# Security

`eyesonly` holds secrets in memory. This page says what it protects against, what it cannot, how
the claims are checked, and how to report a problem.

## Reporting

Report a vulnerability privately through GitHub's security advisories for `jamesgober/eyesonly`
("Report a vulnerability" on the repository's Security tab). Please include the version, the
platform, the features in use, and a way to reproduce it.

## What the crate is for

Most secrets leak by accident: a struct with a password in it gets logged, a key sits in freed
memory until something else reuses the page, a crash dump with a token in it is attached to a bug
report, a worker process inherits credentials it never needed. `eyesonly` closes those paths.

| Leak | What the crate does |
|---|---|
| Logged or printed | `Debug` prints `[REDACTED]`. There is no `Display`. |
| Serialized by accident | No `Serialize` unless the type opts in with `SerializableSecret`. |
| Quoted in an error | `Deserialize` errors never include the value. |
| Compared with `==` | There is no `PartialEq`. `ct_eq` has no data-dependent exit. |
| Left in freed memory | The value is wiped and its storage zeroed on drop, with writes the compiler cannot remove. |
| Left behind by a move | The value is stored once and never moves. Moving a `Secret` moves a pointer. |
| Left in a `String` or `Vec` you passed in | The source buffer is wiped, spare capacity included, before it is freed. |
| Written to swap | The storage is locked in RAM where the system allows. |
| Written to a crash dump | The storage is left out of dumps on Linux, Android and Windows. |
| Inherited by a forked child | Plain data is hidden from children on Linux, Android and Apple systems. |
| Reached by a buffer overrun | Each mapping sits between pages that cannot be read or written. |

Each operating-system protection is a request that can be refused. `Secret::protection` reports
what was actually done, and `Secret::strict` refuses to store a value that could not be locked.
[PLATFORM-NOTES.md](./PLATFORM-NOTES.md) has the detail for each system.

## What no library can do

- **Hide memory from something allowed to read it.** Root, a debugger attached to the process,
  another process with the right privilege, the kernel, a hypervisor and code running inside your
  own process can all read a secret while it exists.
- **Protect a secret while it is in use.** To use a key the program has to read it, and at that
  moment it is in registers, on the stack and in whatever the code you pass it to does with it.
- **Follow copies.** `expose_secret().to_owned()`, formatting the value yourself, or handing it to
  a function that keeps it puts the secret back in ordinary memory.
- **Clean up before the value arrived.** A password read from a socket has already been in the
  network stack's and the parser's buffers. A value built on the stack and then passed to
  `Secret::from` leaves the bytes of that stack slot for the compiler to reuse. Build keys in place
  with `init_with_mut` or `SecretBytes::zeroed` when that matters.
- **Keep a secret out of a hibernation image.** Suspend-to-disk writes all of RAM, locked or not.
- **Stop hardware attacks.** Cold-boot, DMA and speculative-execution attacks are outside what
  user-space code can address.

The crate narrows the ways a secret leaks by accident. It does not make a compromised machine safe.

## Timing

`ct_eq` looks at every byte of the candidate whatever the result, so the time it takes does not
say where two values first differ. It does not hide the length of the candidate, and it does not
promise to hide the length of the secret. It is meant for tokens, keys and MAC tags.

It is not for passwords. A password should be stored as the output of a password-hashing function
and checked by that function.

The comparison is written in Rust, not assembly. The compiler is kept from rewriting it with
`black_box` and by not inlining it, which is the common practice and not a formal guarantee.

## Unsafe code

The crate needs `unsafe` to place values in memory it manages and to call the operating system.
It is kept in three places: the storage type (`src/mem`), the wiping primitives (`src/wipe.rs`)
and the system backends (`src/sys`). The container types above them are safe code. Every `unsafe`
block has a comment giving the reason it is sound, and the build denies blocks without one.

How it is checked:

- The unit and integration tests run under Miri, which checks for undefined behaviour, including
  with several threads. Miri cannot make system calls, so there the pool runs on a stand-in built
  on the global allocator; everything above the system calls is the real code.
- The tests run on Linux (x86-64, AArch64, 32-bit x86, musl), macOS and Windows (64 and 32-bit).
- The fork tests check in a real child process that plain data reads as zeros, that other values
  are intact, and that the child can go on making and dropping secrets.
- Tests that fill and release the pool from many threads check that no two secrets overlap and
  that released memory is zero before it is reused.

## Dependencies

With default features the crate has no dependencies. `serde` and `zeroize` are each behind a
feature of the same name.
