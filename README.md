# make-noop

[![Crates.io](https://img.shields.io/crates/v/make-noop.svg)](https://crates.io/crates/make-noop)
[![Docs.rs](https://docs.rs/make-noop/badge.svg)](https://docs.rs/make-noop)
[![CI](https://github.com/s23b/make-noop/actions/workflows/ci.yml/badge.svg)](https://github.com/s23b/make-noop/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/crates/l/make-noop.svg)](#license)

Attribute macros that replace function, method, and `impl`-block bodies with
no-ops — handy for stubbing out dangerous, slow, or not-yet-implemented code in
tests, feature-gated builds, and prototypes.

```rust
use make_noop::{make_noop, noop_returns};

#[make_noop]
fn launch_missiles() {
    panic!("not today"); // never runs
}

#[noop_returns(42)]
fn answer() -> u32 {
    unreachable!() // never runs; the function returns 42
}
```

## Highlights

- `#[make_noop]` applies to a free function, a single method, or an entire
  `impl` block (every method becomes a no-op).
- Value-returning functions return `Default::default()` by default; override the
  returned value with `#[noop_returns(EXPR)]`.
- `#[noop_returns(EXPR)]` works standalone on a function/method, **or** on a
  whole `impl` block — where it sets a shared return value for every method,
  except those carrying their own `#[noop_returns(OTHER)]`.
- Functions with no return value get an empty body and never return a value.
- No spurious `unused` warnings: the original body is preserved in a dead
  `if false { … }` branch so its imports and parameters still count as used —
  while the compiler folds that branch away, so it never reaches the binary.

## Installation

```sh
cargo add make-noop
```

## Usage

### Free functions

```rust
use make_noop::{make_noop, noop_returns};

#[make_noop]
fn does_nothing() {
    panic!("skipped");
}

#[make_noop]
fn returns_default() -> Vec<u8> {
    unreachable!() // returns Vec::new()
}

#[noop_returns(String::from("hi"))]
fn greeting() -> String {
    unreachable!() // returns "hi"
}
```

### Impl blocks

`#[make_noop]` on an `impl` block makes every method a no-op. Individual methods
can opt into a custom return value with `#[noop_returns(EXPR)]`:

```rust
use make_noop::{make_noop, noop_returns};

struct Service;

#[make_noop]
impl Service {
    fn code(&self) -> i32 {
        unreachable!() // returns 0 (Default)
    }

    #[noop_returns(String::from("hi"))]
    fn greeting(&self) -> String {
        unreachable!() // returns "hi"
    }
}
```

`#[noop_returns(EXPR)]` can also be applied to the `impl` block itself to set a
shared default for all methods, still overridable per method:

```rust
use make_noop::noop_returns;

struct Codes;

#[noop_returns(3)]
impl Codes {
    fn first(&self) -> i32 {
        unreachable!() // returns 3
    }

    #[noop_returns(42)]
    fn second(&self) -> i32 {
        unreachable!() // returns 42
    }
}
```

## Notes

- A function that returns a value must have a return type implementing
  [`Default`] unless you supply `#[noop_returns(EXPR)]`.
- The original body is type-checked and borrow-checked (that is what keeps its
  imports and parameters "used"), but it is never executed and is eliminated by
  the compiler — it does not appear in release **or** debug binaries.

## Minimum supported Rust version

`make-noop` requires **Rust 1.87** or newer. The MSRV is verified in CI and may
be raised in a minor version bump.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
  <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or
  <http://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
