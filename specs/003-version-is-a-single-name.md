# Version Is a Single Name Specification

## Overview

`sdk home`, `sdk default` and `sdk uninstall` take a version typed by the user and turn it into the directory `$SDKMAN_DIR/candidates/<sdk>/<version>`. Today nothing checks that the version is a plain name. A version that is a path reaches a directory outside the SDK's folder:

| Typed | Today |
|---|---|
| `sdk home java ../../../project/tools` | prints a directory outside `candidates/java`, exit `0` |
| `sdk home java /etc` | prints `/etc`, exit `0` |
| `sdk home java .` or `sdk home java ""` | prints `candidates/java` itself, exit `0` |
| `sdk default java ../../../project/tools` | points `candidates/java/current` into the project and prints `✓ Set java ../../../project/tools as the default version`. Every new shell then runs the project's `java`. |
| `sdk uninstall java <path>` | removes the directory the path names. With `..` that is the whole `candidates` directory. |

This is the native half of the advisory GHSA-q78g-4225-w34f. The core (`sdkman-cli` 5.24.2) rejects such versions in its own `default` and `home`. With `sdkman_native_enable=true`, the installer's default, the core hands both commands to the native binaries without checking them. Its fix therefore does not reach these commands.

This spec makes the three native commands accept only a version that is a single name, using the same rule as the core.

**Key Properties:**
- A version is a single name: not empty, no `/`, and not `.` or `..`. On Windows it also contains no `\` or `:`, and does not end in `.` or a space.
- A rejected version gets one error and one hint, and exits `1`. Nothing on disk changes.
- Every version that works today and is a single name keeps working: plain, `+` and local versions.
- The SDK is still checked first.

## Context

The core runs a native command with `"$native_command" "${@:2}"` when `sdkman_native_enable=true` and the binary exists in `$SDKMAN_DIR/libexec`. The native command receives the arguments exactly as typed, including an empty string.

The core's rule, from `sdkman-env-helpers.sh` in 5.24.2:

```bash
[[ -n "$segment" && "$segment" != */* && "$segment" != "." && "$segment" != ".." ]]
```

and its message: `Stop! <version> is not a valid <sdk> version.`, exit `1`.

The core does not take a version from a project config (`.sdkmanrc`) through any native command, so the native gap is reached only by a version the user types or a script passes. A local version is a symlink inside `candidates/<sdk>/` that points to a directory anywhere on the machine. The rule is about the name the user types, not about where the directory finally resolves.

## Non-Goals

**Out of scope for this spec:**
- **The core.** Its fix, the release and the advisory text are handled in `sdkman-cli`.
- **Release order.** This fix ships under its own advisory on `sdkman-cli-native`. Nothing about it is public before that advisory is published: no push to `origin` and no public pull request. It is released on the same day as `sdkman-cli` 5.24.2, so both go live together.
- **The SDK argument.** It already accepts only names from `var/candidates`. Its behaviour does not change.
- **The version `current`.** It is a single name, so it passes the rule. Today `sdk default java current` points `current` at itself, which leaves java with a broken default, and still prints `✓`. `sdk uninstall java current` removes the default version and prints `✓ Uninstalled java current`. `sdk home java current` prints the path of the `current` link. A later spec handles these.
- **Repairing earlier damage.** No command looks for a `current` link that already points outside its SDK's folder. Users find and fix those by following the advisory. `sdk default` with a valid version replaces such a link, also when its target is gone (R9).
- **Other commands.** `sdk current` and `sdk version` take no version.
- **Help text.** No help page changes.

## Requirements

### The rule

- **R1. Single name.** A version is valid only if all of these hold:
  - it is not empty
  - it contains no `/`
  - it is not `.` and not `..`
- **R2. Windows.** On Windows, a version is also invalid if it contains `\` or `:`. These act as path separators and drive markers there (`..\..\x`, `C:\x`, `C:x`, `\\server\share`). Windows file names cannot contain either character, so no installed version is lost. Windows also silently drops a trailing `.` or space from a name. A version ending in either is therefore invalid on Windows too, so that `".. "` or `"..."` can never act as `..`.
- **R3. Same as the core elsewhere.** On Linux and macOS, exactly the versions the core accepts are valid. `\` and `:` are ordinary characters there.
- **R4. What stays valid.** Every single name that works today keeps working, including:
  - plain versions: `17.0.9-tem`, `3.9.6`
  - `+` versions: `21.0.1+12-open`
  - local versions: `my-jdk`, `11-local`

### Behaviour of `home`, `default` and `uninstall`

- **R5. The error.** When the version is invalid, the command prints this on stderr and exits `1`:

  ```
  error: java ../../x is not a valid version
    hint: run sdk list java to see installed versions
  ```

  The SDK and version are styled as in every other message (bold, `java ../../x`), and the command in the hint is cyan, following `docs/STYLE.md`. stdout is empty.
- **R6. Order of checks.** The checks run in this order, and the first one that fails is the only error printed:
  1. The SDK is known. Otherwise the existing `error: unknown SDK <sdk>` with its "did you mean" hint, so `sdk home jav ../../x` reports `jav`.
  2. The version is valid (R1, R2). Otherwise R5.
  3. The version is installed. Otherwise the existing "is not installed" error and hint of each command.
- **R7. Nothing changes.** A rejected version leaves the file system as it was:
  - `default` leaves `candidates/<sdk>/current` as it was: same target, or still absent.
  - `uninstall` removes nothing, with or without `--force`, and leaves `current` as it was.
  - No command writes to `tmp`.
- **R8. Same across commands.** `home`, `default` and `uninstall` reject the same versions, with the same message and hint, and exit `1`.
- **R9. Dangling default.** When `candidates/<sdk>/current` is a link whose target is gone, `default` with a valid version replaces it like any other default version: it prints today's success line, `current` points to the new version, and nothing is left in `tmp`.

## Rules

**Before implementing, read and internalise:**
- [`docs/STYLE.md`](../docs/STYLE.md) and [`CONTEXT.md`](../CONTEXT.md) for the new message.
- The project `CLAUDE.md`: verification gate, snapshot rules and boundaries.
- [ADR 0003](../docs/adr/0003-conversational-output-on-stderr.md): the error goes to stderr. stdout stays empty.

## Extra Considerations

- **One rule, one place.** R8 requires that the three commands never disagree, so they must share the rule.
- **Empty version.** `sdk home java ""` reaches the native command as an empty argument. Today it prints the SDK's folder. It gets the R5 error. The message then shows nothing between the SDK and `is not a valid version`. That is acceptable, because the user typed nothing. The line is `error: java  is not a valid version`, with two spaces, because the empty version still sits between them.
- **The `uninstall` hint already matches.** Its "is not installed" error already uses the `sdk list <sdk>` hint. `home` and `default` keep their `sdk install` hint for "is not installed". Only the invalid-version error uses the `sdk list` hint in those two commands.
- **Absolute paths.** `/etc` is rejected by R1 because it contains `/`. On Windows, `C:\x` and `C:x` are rejected by R2. No absolute or drive-relative form passes either rule.
- **The copy fallback in `default`.** When `default` cannot create a symlink, it copies the version through `tmp`. R7 holds there too. The rule is checked before any of that work starts.
- **Help snapshots.** No help page changes, so no `.snap` file changes. A `.snap.new` file is a failure.

## Testing Considerations

**Framework:** the integration tests in `tests/home.rs`, `tests/default.rs` and `tests/uninstall.rs`, built on `support::virtual_env`, plus `tests/helpers.rs` for the shared rule. The existing tests set `SDKMAN_DIR` with `env::set_var` and are `#[serial]`. New tests follow the same pattern and assert plain text with `NO_COLOR=1` or the colour variables removed, as the existing ones do.

For a realistic attack, the virtual SDKMAN! directory sits next to a "project" directory that contains a `bin` folder, so a traversal version names an existing directory. A rejection must come from the rule, not from the directory being missing.

The virtual SDKMAN! directory and the project sit together in one temporary directory that is made for the test. A version such as `../../..` then names that temporary directory and nothing above it, so a failing run can remove only test files. A test that passes a path as the version never uses a virtual SDKMAN! directory that sits directly in the system's temporary directory.

- **R1, rule cases**, in `tests/helpers.rs`. Invalid: `""`, `.`, `..`, `/`, `a/`, `/a`, `a/b`, `../x`, `../../../project`, `/etc`. Valid: `17.0.9-tem`, `21.0.1+12-open`, `my-jdk`, `a.b`, `..a`.
- **R2, on every platform:** the Windows rule is tested in every `cargo test`, not only in Windows builds. Its cases are invalid for Windows: `a\b`, `..\x`, `C:\x`, `C:x`, `\\server\share`, `a:b`, `x.`, `x `, `.. `, `...`, `a..`.
- **R3, on every platform:** for Linux and macOS, `a\b`, `a:b` and `a..` are valid by the rule. On Linux and macOS they give "is not installed" when no such directory exists.
- **R5 and R8**, for each of `home`, `default` and `uninstall`: `../../../project`, the absolute path of the project directory, `.`, `..`, `a/` and `""`. Each asserts the exact stderr, empty stdout and exit code `1`.
- **R6**, for each command: an unknown SDK with an invalid version gives the unknown-SDK error only. A known SDK with a valid name that is not installed still gives the existing "is not installed" error and hint.
- **R7:**
  - `default` with a traversal version, once with an existing `current` and once with none: afterwards `current` has the same target, or is still absent.
  - `uninstall` and `uninstall --force` with a traversal version to the project directory: the project directory and every installed version still exist, and `current` is unchanged.
  - `uninstall` and `uninstall --force` with `..` and with `../../..`: the `candidates` directory, the SDKMAN! directory and the directory that holds it still exist with all their contents.
- **R9:** with a `current` link whose target was deleted, `default` with a valid version succeeds with today's output and leaves `tmp` empty.
- **R4, regressions**, for each command: a `+` version and a local version (a symlink inside `candidates/<sdk>/` to a directory outside it) still succeed with today's output. The existing tests for plain versions stay unchanged.

## Suggested Slice Breakdown

Each slice is one or more Conventional Commits. Each commit holds one test path and its implementation, and passes the verification gate in `CLAUDE.md`.

1. **`ci: run clippy in the pull request workflow`**. Add `clippy` to `components` and add a step `cargo clippy --all-targets -- -D warnings`.
2. **`feat(helpers): add the single-name rule for versions`** (R1, R2, R3). The rule and its unit tests, not yet used by any command.
3. **`fix(home): reject versions that are not a single name`** (R5, R6, R8 for `home`).
4. **`fix(default): reject versions that are not a single name`** (R5 to R8 for `default`).
5. **`fix(default): replace a dangling default link`** (R9).
6. **`fix(uninstall): reject versions that are not a single name`** (R5 to R8 for `uninstall`).
7. **`test: cover plus and local versions in home, default and uninstall`** (R4).

## Verification

After all slices are merged:

- [ ] `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass, on Linux, macOS and Windows in the pull request workflow.
- [ ] `sdk home java ../x`, `sdk default java ../x` and `sdk uninstall java ../x` each print the R5 error and exit `1`.
- [ ] After a rejected `sdk default`, `current` is unchanged. After a rejected `sdk uninstall`, with or without `--force`, nothing is removed.
- [ ] `sdk default` with a valid version replaces a `current` link whose target is gone (R9).
- [ ] Plain, `+` and local versions behave as before in all three commands.
- [ ] No `.snap` file changed and no `.snap.new` file remains.
