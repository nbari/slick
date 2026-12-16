# Format the code, run the full test suite, and list the recipes
default: fmt test
  @just --list

import '.justfiles/release.just'

# CHANGELOG.md is part of every version bump: `just bump` dates its Unreleased section.
export RELEASE_BUMP_FILES := "CHANGELOG.md"

_release-bump-metadata version:
    @bash .github/scripts/changelog.sh release {{quote(version)}}

# Run all checks without changing files (used by `just bump`)
test: clippy fmt-check build
    cargo test
    ./test.sh
    bash tests/bump_regression.sh
    bash tests/release_develop_regression.sh

# Verify formatting without modifying source files
fmt-check:
  cargo fmt --all -- --check

# Release the tested develop commit and fast-forward main (see RELEASING.md)
release:
    @bash .github/scripts/release-develop.sh

# Run benchmarks
bench:
    cargo bench

# Run clippy with the same flags as CI
clippy:
  cargo clippy --all-targets --all-features -- -D clippy::all -D clippy::nursery -D warnings

# Build release binary
build:
  cargo build --release

# Run all checks (test + format)
check: clippy
  cargo test
  cargo fmt -- --check
  ./test.sh

# Format code
fmt:
  cargo fmt --all

# Preview all prompt contexts, or select offline, worktree, fonts, or jobs
preview mode="once":
  zsh scripts/preview_prompt.zsh {{quote(mode)}}

# Continuously refresh the prompt preview
preview-watch:
  zsh scripts/preview_prompt.zsh --watch

# Clean build artifacts
clean:
  cargo clean

# Run integration tests only
integration: build
  ./test.sh

# Show version
version:
  @cargo pkgid | cut -d# -f2
