# Performance

What a secret costs next to a plain value and next to `secrecy` 0.10.3, what a vault read costs
next to the maps one would write by hand, and how it was measured.

## Results

Measured on 2026-12-20, the single secret for version 0.1.0 and the vault for 0.2.0, on an x86-64
desktop running Windows 11, with Rust
1.100.0 and the release profile in `perf/Cargo.toml` (`opt-level = 3`, fat LTO, one codegen unit).
Each figure is criterion's median. Other machines and systems will give other numbers; the
comparison between rows is the useful part.

### Reading

Folding the 32 bytes of a key into one byte.

| | Time |
|---|---|
| `Box<[u8; 32]>` | 0.59 ns |
| `secrecy::SecretBox<[u8; 32]>`, `expose_secret()` | 0.58 ns |
| `eyesonly::Secret<[u8; 32]>`, `expose_secret()` | 0.58 ns |
| `eyesonly::Secret<[u8; 32]>`, `with(...)` | 0.58 ns |
| The same `eyesonly` secret read from 8 threads at once | 0.88 ns |

Reading a secret is a pointer dereference, the same as reading through a `Box`. No lock is taken
and nothing is counted.

### Making and dropping

| | Plain | `secrecy` | `eyesonly` |
|---|---|---|---|
| 32-byte key | 20.3 ns (`Box`) | 21.6 ns | 18.1 ns |
| 32-byte key, `Secret::strict` | | | 18.2 ns |
| 32-byte key with 1,000 other secrets alive | | | 17.7 ns |
| 16-byte string | 23.0 ns (`String`) | 23.0 ns | 17.4 ns |
| 64 KiB of bytes | 2.4 µs (`Vec`) | | 29.2 µs |

A small secret takes a block from a chunk that is already mapped and locked, so there is no system
call on this path, and dropping it is a wipe and a bitmap update.

A secret larger than a quarter of a chunk (4 KiB on most systems) gets a mapping of its own. That
is four or five system calls each way plus the page faults for fresh memory, which is where the
29 µs goes. If you make large secrets at a high rate, keep them alive and reuse them.

### Making and dropping from 8 threads at once

Eight threads each make and drop a 32-byte value in a loop with nothing else to do. The figure is
the time per operation one thread sees.

| | Time |
|---|---|
| `Box<[u8; 32]>` | 25 ns |
| `eyesonly::Secret<[u8; 32]>` | 496 ns |

The pool has one lock, taken once to make a secret and once to drop it, so under this load the
threads take turns. Real programs do other work between secrets and see far less of this. A
per-thread cache would remove it and is on the list for before 1.0. Reading is not affected: it
takes no lock.

### Comparing

| | Time |
|---|---|
| `==` on two equal 32-byte arrays | 0.64 ns |
| `ct_eq`, equal | 3.42 ns |
| `ct_eq`, first byte differs | 3.42 ns |

`ct_eq` costs about five times a plain comparison at this size and takes the same time whether the
values match or differ in the first byte.

### The vault

Reading a 32-byte key by name from a vault of about a hundred entries. The two maps are what one
would write without the crate: a `HashMap<String, Box<[u8; 32]>>` behind a `RwLock` or a `Mutex`.

One thread:

| Case | Time |
|---|---|
| `RwLock<HashMap>` by name | 15.7 ns |
| `Mutex<HashMap>` by name | 15.2 ns |
| `vault.with(name, ...)` | 20.4 ns |
| `vault.get(name)`, read, drop the guard | 26.2 ns |
| `vault.matches(name, candidate)` | 22.8 ns |
| `handle.with(...)` | 13.1 ns |
| `handle.get()`, read, drop the guard | 19.4 ns |
| `handle.with(...)` with an observer counting reads | 18.4 ns |

Eight threads reading the same key at once, time per read as one thread sees it:

| Case | Time |
|---|---|
| `RwLock<HashMap>` by name | 205 ns |
| `Mutex<HashMap>` by name | 1,096 ns |
| `vault.with(name, ...)` | 31.7 ns |
| `handle.with(...)` | 13.3 ns |
| `handle.get()`, read, drop the guard | 20.6 ns |
| `vault.with(name, ...)` while a ninth thread replaces the key in a loop | 124 ns |

Alone, a vault read costs a few nanoseconds more than a map behind a lock, because it announces
the reader and checks the entry on the way in and out. With eight threads the maps slow down by
13 and 70 times, because every reader writes to the lock, and the vault barely moves, because a
reader writes only to a slot of its own. That is the case the design is for. The last row is the
worst case for readers: every replacement makes them look the name up again.

Writing, one thread:

| Case | Time |
|---|---|
| `insert` then `remove` | 316 ns |
| `entry(name).replace().insert(...)` | 297 ns |
| One-time `insert` then `take` | 352 ns |

A write makes a secret, an entry and a map slot, and wipes the old value. It takes the exclusive
lock of one of sixteen maps, so writers to different names mostly do not meet.

The threaded figures move by tens of percent from run to run on a machine that is doing other
work; the ratios between rows hold.

## Costs that are not time

- **Address space and locked memory.** The first secret maps a chunk of 16 KiB plus two guard
  pages and locks the 16 KiB. Text, bytes and numbers go in one kind of chunk and values that own
  other memory in another, so a program using both has two. One empty chunk is kept after the last
  secret is dropped.
- **Size.** A `Secret<T>` is a pointer and a 4-byte tag: 16 bytes on a 64-bit target, 24 for
  `SecretString` and slices.
- **Rounding.** Blocks are multiples of 16 bytes.
- **A vault.** An empty vault is sixteen empty maps and a 4 KiB table of reader slots. An entry is
  its secret plus about a hundred bytes and its name.
- **What threads remember.** Each thread that reads by name keeps a reference to the last entries
  it read, up to sixteen. That holds the small entry record, not the secret, which is wiped when
  the entry ends whatever any thread remembers.

## Method

The benchmarks are in [`perf/`](../perf/), a separate crate so that the main crate's
dev-dependencies stay small. It builds `eyesonly` from this checkout and `secrecy` 0.10.3 into one
binary.

```bash
cargo bench --manifest-path perf/Cargo.toml                 # everything
cargo bench --manifest-path perf/Cargo.toml --bench perf    # the single secret
cargo bench --manifest-path perf/Cargo.toml --bench vault   # the vault
```

The cases run one after another and none holds more than a few hundred kilobytes. Values and
results pass through `black_box` so the compiler cannot fold the work away. The 8-thread cases
start all threads on a barrier and time the whole run.
