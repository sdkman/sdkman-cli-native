# Version Names One Installed Version Specification

## Overview

[`003-version-is-a-single-name.md`](003-version-is-a-single-name.md) made `sdk home`, `sdk default` and `sdk uninstall` accept only a version that is a single name. Three cases still pass that rule and then reach the wrong directory or leave the SDK broken:

| Typed | Today |
|---|---|
| `sdk default java current` | points `candidates/java/current` at itself and prints `✓ Set java current as the default version`. java now has a broken default version. |
| `sdk uninstall java current` | removes the `current` link and prints `✓ Uninstalled java current`. java silently loses its default version. |
| `sdk home java current` | prints the path of the `current` link, not of a version |
| `sdk uninstall java 17.0.9-TEM` on macOS or Windows, with `17.0.9-tem` installed and the default version | finds `17.0.9-tem` because the file system ignores case, misses that it is the default version, removes it and leaves `current` pointing at nothing. No `--force` is needed. |
| `sdk default java 21.0.2-tem` when neither the link nor the copy to `current` works | removes the old `current` first, then fails. java is left with no default version, and a failed copy can leave files in `tmp`. |

This spec makes a version name exactly one installed version, and makes a failed `sdk default` leave the previous default version in place.

**Key Properties:**
- `current` is never a version. All three commands reject it.
- A version is installed only when its spelling matches an installed version exactly, on every file system. A version that differs only in case gets a hint with the right spelling.
- When `sdk default` fails, the previous default version stays as it was.
- This spec overrides `003-version-is-a-single-name.md` where they differ. It takes over 003's non-goal about `current`.

## Context

An SDK's folder, `$SDKMAN_DIR/candidates/<sdk>/`, holds one entry per installed version and the entry `current`. `current` is a link to the default version. Where the system cannot create a link, as on some Windows machines, `current` is a copy of the default version's directory instead. `sdk current <sdk>` shows the default version when `current` is a link, and prints `current` when it is a copy.

The file systems that macOS and Windows use by default ignore case. There, `candidates/java/17.0.9-TEM` opens the directory `17.0.9-tem`. On Linux it names nothing.

Today the three commands check a version in this order (003 R6):
1. the SDK is known
2. the version is a single name
3. the version is installed: `candidates/<sdk>/<version>` is a directory

`uninstall` decides whether a version is the default version by comparing the spelling of its path with the target of the `current` link. `default` removes `current` before it creates the new link or copy.

## Non-Goals

**Out of scope for this spec:**
- **`sdk current`** and every other command. Only `home`, `default` and `uninstall` change.
- **A failed `uninstall`.** Removing a directory cannot be undone halfway. An `uninstall` that fails part way keeps today's behaviour.
- **`current` as a copy.** When `current` is a copy rather than a link, `uninstall` cannot tell which version is the default version and warns, as it does today. The R1 hint then leads to `sdk current`, which prints `current`. A later spec fixes `sdk current`.
- **Versions that differ only in Unicode normalisation.** Versions are ASCII in practice.
- **Tests and dependencies.** Test clean-up and unused dependencies are handled separately.
- **Help text.** No help page changes.

## Requirements

### `current` is not a version

- **R1. Rejected everywhere.** `home`, `default` and `uninstall` reject the version `current` with this error on stderr, and exit `1`:

  ```
  error: java current is not a valid version
    hint: run sdk current java to see the default version
  ```

  The SDK and version are styled as in every other message, and the command in the hint is cyan, following `docs/STYLE.md`. stdout is empty. This holds with or without `--force`.
- **R2. Exact spelling.** Only the exact spelling `current` gets R1. Other spellings, such as `Current` or `CURRENT`, are handled by R3 and R4: they are not installed.

### A version must match exactly

- **R3. Installed means spelled the same.** A version is installed only when `candidates/<sdk>/` holds an entry whose name is exactly the version, character for character, and that entry is a directory or a link to a directory. This holds on every file system. On macOS and Windows, `17.0.9-TEM` is not installed when only `17.0.9-tem` is.
- **R4. Hint for a spelling that differs in case.** When a version is not installed, and `candidates/<sdk>/` holds a version whose name differs from it only in case, the "is not installed" error keeps its message but gets this hint instead of the command's usual one:

  ```
  error: java 17.0.9-TEM is not installed
    hint: did you mean java 17.0.9-tem?
  ```

  The SDK and the suggested version are bold together, as in every other message. `current` is never suggested. If more than one version differs only in case, which can happen on Linux, the first in byte order is suggested. When no version matches apart from case, each command keeps its hint from today.
- **R5. Local versions.** A local version is an entry in `candidates/<sdk>/` that links to a directory elsewhere. R3 applies to the entry's name, not to its target, so local versions keep working as in 003 R4.

### A failed `default` keeps the previous default

- **R6. Previous default kept.** When `sdk default` cannot make the new version the default version, it prints its error, exits `1`, and leaves `candidates/<sdk>/current` exactly as it was before the command ran: the same link with the same target, the same copied directory, a link whose target is gone (003 R9), or still absent. This covers every way the change can fail: the old `current` cannot be moved aside, the link cannot be created, the copy fails, or the new link or copy cannot be moved into place. The old `current`, link or copy, is never deleted or changed before the new one is in place. While the change runs, the old `current` is kept aside in `$SDKMAN_DIR/tmp`, never elsewhere in `candidates/<sdk>/`, where it would show up as a version.
- **R7. Nothing left behind.** After a failed `sdk default`, nothing the command created remains, in `tmp` or in `candidates/<sdk>/`. Staged entries live in `tmp`, never in `candidates/<sdk>/`, and use names unique to each run, so nothing an earlier run left behind can make `default` fail. `default` creates `tmp` when it is missing, so a missing `tmp` never makes it fail where it succeeds today.
- **R8. Success unchanged.** When `sdk default` succeeds, its output and result are as today: a link where the system allows one, otherwise a copy with the existing warning. 003 R9 still holds.

### Order of checks

- **R9. Order.** The checks run in this order, and the first one that fails is the only error printed. This extends 003 R6:
  1. The SDK is known.
  2. The version is a single name (003 R1, R2).
  3. The version is not `current` (R1).
  4. The version is installed (R3), with the R4 hint where it applies.
- **R10. Nothing changes on rejection.** A version rejected by any check of R9 leaves the file system as it was, as in 003 R7. This includes `uninstall --force java current`.

### The default-version check in `uninstall`

- **R11. Default guard by identity.** `uninstall` treats a version as the default version when `current` is a link that resolves to the same directory as `candidates/<sdk>/<version>`, whatever the spelling of the link's target. It compares file identity, not paths.

## Rules

**Before implementing, read and internalise:**
- [`003-version-is-a-single-name.md`](003-version-is-a-single-name.md): R1 to R9. This spec builds on them.
- [`docs/STYLE.md`](../docs/STYLE.md) and [`CONTEXT.md`](../CONTEXT.md) for the new hints.
- The project `CLAUDE.md`: verification gate, snapshot rules and boundaries.

## Extra Considerations

- **Why `home` rejects `current` too.** `sdk home java current` printed a path that always exists, so a script could use `export JAVA_HOME=$(sdk home java current)`. Such a script now gets an error and an empty result. The path of the default version is always `$SDKMAN_DIR/candidates/<sdk>/current`, so a script that needs it can build it without `sdk home`.
- **Case and `current`.** On macOS and Windows, `CURRENT` opens the `current` link today. Under R2 and R3 it is not installed, and R4 never suggests `current`, so it gets the command's usual hint.
- **R6 is about the end state.** How `default` keeps the previous default version is left to the implementation, for example by building the new link or copy in `tmp` first and moving it into place. What matters is that no failure leaves the SDK with a different or missing default version.
- **Help snapshots.** No help page changes, so no `.snap` file changes. A `.snap.new` file is a failure.

## Planning Decisions

Decisions made while planning the work. Each one settles a point that the requirements leave open.

- **P1. Fault seam for the R6 and R7 tests.** Assumption: no state of the file system makes a link fail while a copy works, on Linux, macOS and Windows alike, without root. `default` therefore has a seam for tests. In a debug build only (`cfg!(debug_assertions)`), it reads the environment variable `SDKMAN_DEFAULT_FAULT`, a comma-separated list of the steps that must fail:
  - `link`: create the new link
  - `copy`: copy the version
  - `aside`: move the old `current` aside
  - `place`: move the new link or copy into place

  A step named there is not attempted and fails with the reason `injected fault`. A release build never reads the variable. The tests that set it are in `tests/default.rs` and are compiled only in a debug build, which is what `cargo test` uses in the verification gate and in the pull request workflow.
- **P2. Steps of the change in `default`.** After the R9 checks, `default`:
  1. creates a directory named `default-<process id>-<nanoseconds since the epoch>` in `tmp`, and `tmp` with it when missing. If this fails, the error is `error: cannot create <directory>: <os reason>`, with no hint.
  2. builds the new link in that directory, or the copy when the link fails.
  3. moves the old `current`, if there is one, into that directory.
  4. moves the new link or copy to `candidates/<sdk>/current`.
  5. moves the old `current` back if step 4 failed.
  6. removes the directory, whatever happened before.

  A failed copy is reported as `cannot copy <source> to <target>: <os reason>` and a failed move as `cannot move <source> to <target>: <os reason>`, as today. Assumption: a second failure, in step 5, is outside R6. The directory is still removed then, so `tmp` stays clean.
- **P3. File identity (R11).** `uninstall` compares identity with the `same-file` crate, because the standard library has no stable file identity on Windows. If the identity cannot be read, `uninstall` prints the existing `cannot tell which version is the default version` warning and continues, as it does for a `current` that is a copy.
- **P4. "Differs only in case" (R4).** Two names differ only in case when they are not equal, and are equal after `str::to_lowercase`.

## Testing Considerations

**Framework:** the integration tests in `tests/home.rs`, `tests/default.rs` and `tests/uninstall.rs`, built on `tests/support`, and `tests/helpers.rs` for shared helpers. Tests follow the pattern of spec 003: `#[serial]`, `SDKMAN_DIR` set per test, plain-text assertions. Every command is started with `support::command`, which clears the colour variables the shell may export (`CLICOLOR_FORCE`, `NO_COLOR`, `CLICOLOR`). A test that checks colour sets the ones it needs on the result.

The pull request workflow runs on Linux, macOS and Windows. The case tests must run on all three. On Linux they pass without the fix, because Linux names are case-sensitive. On macOS and Windows they fail without it.

- **R1**, for each command: `current` gives the exact error and hint, empty stdout and exit `1`. For `default` and `uninstall`, `current` keeps its target afterwards. For `uninstall`, also with `--force`, and every installed version still exists.
- **R2 and R3**, for each command: with `17.0.9-tem` installed, `17.0.9-TEM` gives "is not installed". `uninstall` and `uninstall --force` with `17.0.9-TEM`, where `17.0.9-tem` is the default version, remove nothing and leave `current` unchanged. `CURRENT` gives "is not installed" with the command's usual hint.
- **R4**, for each command: the `did you mean` hint for a version that differs only in case. The usual hint when no version matches apart from case. On Linux only (`#[cfg(target_os = "linux")]`), with `17.0.9-Tem` and `17.0.9-tem` both installed, `17.0.9-TEM` suggests `17.0.9-Tem`.
- **R5**: a local version still works in all three commands. The existing 003 tests cover this and must stay green.
- **R6 and R7**: make both the link and the copy fail, once with an existing `current` link, once with a dangling one, once with a copied directory and once with none. Each time, `default` exits `1` and `current` is as it was. Create `tmp` in the fixture first, and assert it holds no entry afterwards. Also cover a copy that succeeds but cannot be moved into place. Finding a way to make the link and copy fail without root is part of the work. P1 records the way.
- **R7**: start with a stale `tmp/<version>` in the fixture and force the copy fallback. `default` still succeeds, and nothing it created remains in `tmp` or in `candidates/<sdk>/`. With no `tmp` at all, `default` with a valid version still succeeds with today's output.
- **P2**: with a file at `tmp`, which no platform can turn into a directory, `default` with a valid version exits `1` with an error that starts `error: cannot create`, prints no hint, and leaves `current` and the file as they were.
- **R8**: the existing `default` tests stay green unchanged.
- **R9**: an invalid SDK with `current` reports the unknown SDK. `a/` still gets the 003 error, not the R1 error.
- **R11**: on macOS and Windows, with `current` linked to `<SDKMAN_DIR>/candidates/java/17.0.9-TEM` and `17.0.9-tem` installed, `uninstall java 17.0.9-tem` without `--force` gives "is the default version" and removes nothing.

## Suggested Slice Breakdown

Each slice is one or more Conventional Commits. Each commit holds one test path and its implementation, and passes the verification gate in `CLAUDE.md`.

1. **`fix(helpers): reject current as a version`** (R1, R2, R9, R10), with tests for all three commands.
2. **`fix(helpers): match installed versions by exact spelling`** (R3, R5).
3. **`fix(uninstall): keep the default guard for a version in another case`** (R11).
4. **`feat(helpers): suggest the spelling of a version that differs in case`** (R4).
5. **`fix(default): keep the previous default when the change fails`** (R6, R7, R8).

## Verification

After all slices are merged:

- [ ] `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass, on Linux, macOS and Windows in the pull request workflow.
- [ ] `sdk home java current`, `sdk default java current` and `sdk uninstall --force java current` each print the R1 error and exit `1`, and `current` is unchanged.
- [ ] On macOS and Windows, `sdk uninstall java 17.0.9-TEM` with the default version `17.0.9-tem` reports "is not installed" with the `did you mean java 17.0.9-tem?` hint, and removes nothing.
- [ ] A `sdk default` whose link and copy both fail leaves `current` as it was and `tmp` empty.
- [ ] No `.snap` file changed and no `.snap.new` file remains.
