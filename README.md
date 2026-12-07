# xmas-rs 🦀🎄

> **Blazingly fast. Memory safe\*. Rewritten in Rust.**
>
> \* Not memory safe.

[![CI](https://github.com/askarzh/xmas-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/askarzh/xmas-rs/actions/workflows/ci.yml)
![unsafe](https://img.shields.io/badge/unsafe-100%25-red)
![loops](https://img.shields.io/badge/loops-0-blue)
![segfaults](https://img.shields.io/badge/segfaults-0%20(was%201)-brightgreen)
![exit code](https://img.shields.io/badge/exit%20code-9-yellow)
![clippy](https://img.shields.io/badge/clippy-1%20warning-orange)
![rewritten by](https://img.shields.io/badge/rewritten%20by-an%20LLM-purple)

In 1988, Ian Phillipps won the International Obfuscated C Code Contest with `xmas.c`.
The award was **"Least likely to compile successfully"**.
The program prints all twelve verses of *The Twelve Days of Christmas*.
The judges said that it looked like "what you would get by pounding on the keys of an old typewriter at random".

In 2026, we did what every responsible engineering team does with a 38-year-old C program that works.
We rewrote it in Rust. With an LLM.

```rust
#![cfg_attr(rustfmt,rustfmt::skip)]use std::io::Write;fn
m(t:i32,__:i32,a:*const u8)->i32{unsafe{if 1<t{let _=if t<3{m(-79,-13,a.
wrapping_offset(m(-87,1-__,a.wrapping_offset(m(-86,0,a.wrapping_add(1))as
isize))as isize))}else{1};let _=if t<__{m(t+1,__,a)}else{3};if m(-94,-27+t,a)
!=0&&t==2{if __<13{m(2,__+1,b"%s %d %d\n".as_ptr())}else{9}}else{16}}else if t
```

You get the idea. The full source is in [`src/main.rs`](src/main.rs).

## Quick start

```sh
cargo run --release
```

```text
On the first day of Christmas my true love gave to me
a partridge in a pear tree.

On the second day of Christmas my true love gave to me
two turtle doves
and a partridge in a pear tree.
...
```

Run the tests:

```sh
cargo test
```

Build the C original, for nostalgia:

```sh
gcc -w -fpermissive xmas.c -o xmas && ./xmas
```

## Features

- 🚀 **Blazingly fast.** About 1.5 ms for each run. See [Benchmarks](#benchmarks) for the full truth.
- 🦀 **100% Rust.** 0% idiomatic Rust.
- 🔒 **Memory safe\*.** \*All the code is in one `unsafe` block.
- 🔁 **Zero loops.** Only recursion, as nature intended.
- 🧬 **Faithful port.** The same cipher table, the same magic numbers (`-79`, `-13`, `-87`, `-86`, `-94`, `-27`, `-61`, `-65`), the same pointer walk.
- ♻️ **Backward compatible.** The exit code is still `9`. Your CI pipelines that depend on it do not break.
- 🧪 **Tested.** One integration test compares the output with the C original, byte for byte.
  CI runs it on x86_64 and on aarch64, where the C original once crashed.
  CI also builds the C original with AddressSanitizer, so the tabs never come back.
- 📦 **Enterprise-grade binary size.** 458 KiB, 6.6 times larger than the C binary. Safety has a size.

## The migration story (a postmortem)

1. The C program crashed on aarch64 after 45 bytes:
   `On the first day of Christmas my true love ga`. Then `SIGSEGV`.
   The true love gave nothing.
2. **Root cause:** somebody indented the code.
   In C, a backslash-newline inside a string keeps the leading tabs of the next line.
   The tabs went into the encoded lyrics.
   A tab is not in the cipher table, so the lookup walked off the end of the table.
   AddressSanitizer said `global-buffer-overflow`.
3. **Bonus bug:** one `}` had become `)`.
   The program sang about "two **tuptle** doves", eleven times.
4. The LLM fixed both bugs.
   Then it rewrote the program in clean, idiomatic Rust: named constants, `Result`, unit tests, no `unsafe`.
5. The human read the clean version and said:
   *"The C code was a joke. Please write the Rust version in the same style."*
6. The LLM obeyed.
   The clean version was deleted.
   It is not in the git history.
   It never happened.

## Porting notes

Things that Rust made us do:

| C | Rust | Why |
|---|---|---|
| `main(t,_,a)` calls itself | `m(t,__,a)` calls itself | `main` takes no arguments in Rust. |
| `_` | `__` | `_` is not a variable in Rust. Clippy says: *"consider choosing a more descriptive name"*. We considered it. |
| `t<-72` | `-72>t` | Rust reads `<-` as one token. Yoda conditions, readable they are not. |
| `a+main(...)` | `a.wrapping_offset(m(...) as isize)` | Pointer arithmetic needs a passport in Rust. |
| `31[a]` | `*a.add(31)` | Rust does not accept `31[a]`. Coward. |
| *(nothing)* | `#![cfg_attr(rustfmt,rustfmt::skip)]` | `cargo fmt` wants to make it readable. We said no. |

The tabs that crashed the C program are still in `src/main.rs`.
In Rust, a `\` line continuation removes the leading whitespace of the next line, so the tabs do no harm.
We kept them as a memorial.

## Benchmarks

1000 runs of each binary on aarch64, Debian 13. Output to `/dev/null`.

| Implementation | Compiler | Time for each run |
|---|---|---|
| `xmas.c` | GCC 14.2, `-O0` | 1.3–1.6 ms |
| `src/main.rs` | rustc 1.99.1, `--release` | 1.5–1.6 ms |

The difference is in the noise. Process start-up takes most of the time.
We call this a tie, and we call a tie a win.

## Roadmap

- [x] Rewrite in Rust
- [x] Make it unreadable again
- [ ] Rewrite in Rust again, but `async`
- [ ] A `tokio` runtime that prints one verse each day, from 25 December to 5 January
- [ ] `GET /api/v1/verses/{day}`, as a microservice, in Kubernetes
- [ ] Compile to WebAssembly, so that the browser can sing too
- [ ] Rewrite in Zig, when the LLM gets bored

## FAQ

**Is it safe?**
It has no known bugs. It has one known `unsafe` block. These are different things.

**Why?**
Because it is December.

**Can I contribute?**
Yes. We reject pull requests that make the code more readable.

**Did an LLM write this README?**
Yes. A human approved it. The human also approved the code above, so take that into account.

## Credits

- **Original program:** Ian Phillipps, IOCCC 1988, "Least likely to compile successfully".
  The source is in the official IOCCC archive: [ioccc-src/winner, 1988/phillipps](https://github.com/ioccc-src/winner/tree/master/1988/phillipps).
- **Crash diagnosis, Rust port and this README:** Claude, in Claude Code.
- **Human in the loop:** [askarzh](https://github.com/askarzh).

## License

[CC BY-SA 4.0](LICENSE).
The IOCCC publishes the winning entries under CC BY-SA 4.0.
This repository adapts one of them, so it uses the same license.
