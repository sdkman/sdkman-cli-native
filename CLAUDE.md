# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is sdkman-cli-native, a Rust project containing native CLI subcommands for SDKMAN!. The project builds multiple binary executables that replace bash functions in the main SDKMAN! shell wrapper for performance optimization.

## Architecture

### Binary Structure
The project is a single Cargo package (not a workspace) that builds one binary per file in `src/bin/`:
- `src/lib.rs` - Contains shared constants and helper functions used across all binaries
- `src/bin/*.rs` - Individual subcommand implementations:
  - `current` - Shows current versions of SDK candidates
  - `default` - Manages default SDK versions
  - `help` - Provides contextual help for all subcommands
  - `home` - Shows SDK installation directories
  - `uninstall` - Removes SDK installations
  - `version` - Shows SDKMAN CLI and native component versions

### Core Components
- `helpers` module - Provides shared utilities for SDKMAN directory inference, candidate validation, and file operations
- `constants` module - Defines SDKMAN directory structure constants
- `ui` module - The ui module is the only code that writes messages and applies styling: message types, data output, semantic tokens and `CliError`
- `cli` module - The cli module holds the shared clap command definitions, so each command's help has a single source
- All binaries use `clap` for command-line argument parsing with consistent patterns

### SDKMAN Integration
The binaries are designed to be installed into `$SDKMAN_DIR/libexec/` and called by the main `sdk` shell wrapper function. They expect the standard SDKMAN directory structure:
```
$SDKMAN_DIR/
├── candidates/           # SDK installations
├── var/                 # Metadata files
│   ├── candidates       # List of available candidates
│   └── version         # CLI version
└── libexec/            # Native binaries location
```

## Development Commands

### Building
```bash
cargo build                    # Build all binaries in debug mode
cargo build --release         # Build optimized release binaries
```

### Testing
```bash
cargo test                     # Run all unit and integration tests
cargo test --test current     # Run specific integration test file
```

Test layout:
- `tests/*.rs` - Integration tests, one file per binary, plus `tests/helpers.rs` for `src/lib.rs`
- `tests/support/` - Custom test harness that creates virtual SDKMAN environments
- `tests/next_version.rs` - Tests of `bin/next-version.sh`, run in a throwaway git repository
- `tests/set_version.rs` - Tests of `bin/set-version.sh`
- `src/lib.rs` - Unit tests for the helpers in a `#[cfg(test)]` module
- `tests/help.rs` - `insta` snapshot tests for help text formatting, with snapshots in `tests/snapshots/`

The tests use:
- `assert_cmd` and `predicates` for CLI testing
- `serial_test` for tests requiring sequential execution
- `insta` for snapshot testing (`cargo insta review` to accept changes)

### Installing for Local Development
```bash
./install.sh              # Build and install binaries to $SDKMAN_DIR/libexec/
```

### Code Quality
```bash
cargo fmt                  # Format code
cargo clippy               # Lint code
```

## Testing Patterns

Tests use a virtual environment pattern where temporary SDKMAN directories are created with:
- Mock candidate installations
- Symlinked "current" versions
- Realistic directory structures

Tests are marked `#[serial]` because they manipulate global environment variables and must run sequentially.

## Verification Gate

Run these commands in this order. Work is done only when every command exits with status 0:
```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Snapshot rules:
- When a change alters help text on purpose, accept the new snapshots with `cargo insta accept` and commit the `.snap` files with the change.
- In every other case, a `.snap.new` file is a failure. Fix the code, not the snapshot.
- Never run `cargo insta review`. It is interactive.

## Boundaries

- Never run `./install.sh`. It overwrites the binaries in the real `$SDKMAN_DIR/libexec/`.
- Never create, change or delete files outside this repository.
- Never push, switch branches, rebase or rewrite Git history.
- Never start Docker containers. This project does not need a database.
- Never edit `~/.sdkman/etc/config` or any other SDKMAN configuration.

## Release Process

Releases are started by hand from the Actions tab on `master`. Every job fails on any other ref. JReleaser publishes the release for:
- Linux: x86_64, i686, aarch64
- macOS: x86_64, aarch64
- Windows: x86_64

Release configuration is in `jreleaser.yml` with conventional commits changelog generation.

Two workflows share the `release` concurrency group:
- `beta.yml` ("Beta"), started with a `level` of `patch`, `minor` or `major`. The version is the newest `vX.Y.Z` tag, bumped at that level by `bin/next-version.sh`. Each of the six build legs checks out `GITHUB_SHA` and writes the version into `Cargo.toml` and `Cargo.lock` with `bin/set-version.sh`, uncommitted. Job `release` creates the annotated tag `v<version>` on `GITHUB_SHA` only after all six builds pass, then publishes a GitHub prerelease. Nothing is announced. A release commits nothing to `master`, and `Cargo.toml` on `master` holds the placeholder `0.0.0`: releases take their version from the tag. Its `publish` job then calls `sdkman/.github/actions/cli-publish` with `beta`.
- `promote.yml` ("Promote"), started with an optional `version`, which defaults to the current beta. `resolve` plans the promote and `publish` calls `cli-publish` with `promote`. `release` acts only for a forward or no-op promote of a prerelease newer than every full release, and only while the target still carries `stable`: it turns the prerelease into the latest full release and announces it on Mastodon and Bluesky. Every other promote, a rollback included, changes no release and announces nothing.

`cli-publish` writes the Mongo field first (`betaNativeCliVersion` or `stableNativeCliVersion`) and then the State rows (`latest` for a beta, `stable` for a promote). A failed `publish` is retried with "Re-run failed jobs", never by running Beta again. The design is in `specs/08-cli-release-through-state.md` of the meta repo.

## Documentation

- `CONTEXT.md` - Glossary of user-facing terms
- `docs/STYLE.md` - Output style guide
- `docs/adr/` - Architecture decision records
- `specs/` - Feature specifications

### Spec ordering

Specs are numbered in the order they were written: `001-output-style-alignment.md`, `002-help-flags-through-the-core.md`, and so on. Give a new spec the next number.

A later spec overrides an earlier one wherever they differ. Do not edit an older spec to match a newer one. The specs are not a combined description of how the app behaves today. They are a narrative of how it got there, one step at a time. To learn current behaviour, read the code and tests, then the newest spec that touches the area.

## User-Facing Text

Every message, prompt and help page must follow `docs/STYLE.md` and use only the terms in `CONTEXT.md`. Check new or changed text against both when writing or reviewing it. The key rules are:
- Say "SDK", never "candidate", in output. Code keeps `candidate` (ADR 0001).
- Warm and plain voice: speak to "you", use active voice, no contractions, no filler, no exclamation marks (except in the name SDKMAN!).
- Success messages reuse the command's verb: `✓ Uninstalled java 17.0.0 (Temurin)`.
- Labels follow Rust and clap: `error:`, `warning:` and `hint:` are lowercase, and the text after them starts lowercase with no trailing full stop.
- stdout is for data only. Everything conversational goes to stderr (ADR 0003).
