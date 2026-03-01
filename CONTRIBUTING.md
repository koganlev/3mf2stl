# Contributing to threemf2stl

Thank you for your interest in contributing! This project is open source under the MIT license.

## Getting Started

1. Fork the repository
2. Clone your fork: `git clone https://github.com/YOUR_USERNAME/3dmftostl.git`
3. Create a branch: `git checkout -b my-feature`
4. Make your changes
5. Run tests: `cargo test`
6. Commit and push
7. Open a Pull Request

## Development Setup

- Rust toolchain (1.85+ / edition 2024): https://rustup.rs/
- Run `cargo build` to compile
- Run `cargo test` to run the test suite
- Run `cargo clippy` for lint checks

## Guidelines

- Follow existing code style (run `cargo fmt` before committing)
- Add tests for new functionality
- Keep PRs focused — one feature or fix per PR
- Update documentation if behavior changes
- Error handling: return `Result` with descriptive errors, never panic on user input

## Reporting Issues

- Include the `.3mf` file (or a minimal reproduction) if reporting a conversion bug
- Include the full error output
- Mention your OS and Rust version

## Code of Conduct

Be respectful and constructive. We follow the [Rust Code of Conduct](https://www.rust-lang.org/policies/code-of-conduct).
