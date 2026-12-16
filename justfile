# List available recipes
default:
  @just --list

alias b := build
alias t := test
alias l := lint
alias e := examples

# Run cargo doc and open result in browser
[group('build')]
doc:
  cargo doc --all-features --no-deps --open

# Run cargo build
[group('build')]
build:
  cargo build

# Run cargo clean
[group('build')]
clean:
  cargo clean

# Install cargo tools used in package maintenance
[group('build')]
install_dev_tools:
  echo "Installing optional tools for depelopment."
  cargo install --locked release-plz
  cargo install --locked cargo-audit
  cargo install --locked cargo-outdated
  cargo install --locked cargo-llvm-cov
  cargo install --locked cargo-expand

# Format source code with cargo fmt
[group('lint')]
fmt:
  cargo fmt --all

# Lint source code CI linter
[group('lint')]
lint:
  cargo check
  cargo clippy --all -- -D warnings

# Lint source code with strict linter
[group('lint')]
pedantic:
  cargo clippy -- -W clippy::pedantic

# Run cargo audit to vet dependencies
[group('lint')]
audit:
  cargo audit
# Run cargo audit to vet dependencies
[group('lint')]
outdated:
  cargo outdated

set positional-arguments
# Run tests for all features
[group('test')]
test args='':
  cargo test --all-features $1 -- --show-output

# Run llvm-cov code coverage tool and open report in browser
[group('test')]
cov:
  cargo llvm-cov --open

# Check no_std compilation on a bare-metal embedded target
[group('lint')]
check-no-std:
  cargo check -p uf_ulog --target thumbv7em-none-eabihf --no-default-features
  cargo check -p uf_ulog --target thumbv7em-none-eabihf --all-features

# Run same testing commands as on CI server
[group('test')]
ci:
  cargo clippy --all -- -D warnings
  just check-no-std
  cargo build
  cargo test --all-features
  cargo llvm-cov --all-features --workspace --lcov --output-path lcov.info

# Run examples
[group('test')]
examples:
  cargo run -p uf_ulog --example simple
  cargo run -p uf_ulog --example simple_async --features async
  cargo run -p uf_ulog --example simple_tuned
  cargo run -p uf_ulog --example minimal

# Run examples
[group('test')]
demo:
  @echo "Writing file with uf_ulog"
  cargo run --manifest-path ./examples/simple-file/Cargo.toml
  @echo "Reding file with pyulog"
  uv run ./examples/simple-file/read_ulg.py

# Run Embassy std executor file example
[group('test')]
demo_embassy:
  cargo run --manifest-path ./examples/embassy-tasks-file/Cargo.toml
