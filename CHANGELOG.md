# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-05-30

### Added

- `#[make_noop]` attribute macro that replaces the body of a free function, a
  single method, or every method in an `impl` block with a no-op. Functions that
  return a value yield `Default::default()`.
- `#[noop_returns(EXPR)]` attribute macro to return a custom expression. Works on
  a free function or method, and on an entire `impl` block — where `EXPR` is the
  shared return value for every method, overridable per method with another
  `#[noop_returns(OTHER)]`.
- Functions with no return value are given an empty body and never return a value.
- The original body is preserved inside a dead `if false { … }` branch so that
  imports and parameters it references are not reported as unused, while the
  branch is folded away by the compiler and never reaches the binary. Warnings
  that would exist without the annotation are left intact.

[Unreleased]: https://github.com/s23b/make-noop/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/s23b/make-noop/releases/tag/v0.1.0
