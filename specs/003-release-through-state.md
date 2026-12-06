---
id: "003"
title: "Release Through State"
status: draft
created: 2026-12-06
depends_on: []
---

# Release Through State

The native CLI's releases are recorded in two places. Today only one of them is written: the
release workflows set `betaNativeCliVersion` and `stableNativeCliVersion` in the Mongo
`application` document, and every reader of the CLI's version reads that. Phase 3 of the
MongoDB to PostgreSQL move makes the CLI a State candidate, `sdkrs`, with one row per release
per native platform and two tags: `latest` for the beta channel and `stable` for the stable
one. The candidate, its vendor login and the current release `0.8.0` are already in State.

This spec makes the release workflows write State as well as Mongo, and makes the release
process the same in this repository and in `sdkman-cli`
([`specs/001-release-through-state.md`](../../sdkman-cli/specs/001-release-through-state.md)
there). A beta is the only build. Promoting it to stable moves a tag and never rebuilds, so
stable users get exactly the build beta users ran.

*Reference: [`application-end-game.md`](../../../docs/specs/application-end-game.md) §3 and
§4, and [`application-execution-plan.md`](../../../docs/specs/application-execution-plan.md)
step 6, in the meta repo. Grilled on 2026-12-05.*

**Key Properties:**
- Two workflows, `beta.yml` and `promote.yml`, both started by hand only.
- A beta bumps the version, builds, publishes a GitHub prerelease and moves `latest`.
- A promote moves `stable` to an existing beta, turns its prerelease into a release and
  announces it. Nothing is rebuilt.
- Every release writes Mongo and State. Either write failing fails the release.
- The writes run in their own job, so a failed write is retried without a new version.
- The State write lives once, as a reusable workflow in `sdkman/.github` that both CLIs call.

## Behaviour

### Beta

`beta.yml` ("Beta") replaces `release.yml`. It is started from the Actions tab with a level,
`patch`, `minor` or `major` (default `patch`), and runs these jobs in order. Every job fails
unless the run was started from `master` (`github.ref` is `refs/heads/master`).

1. **version**: bumps the version at the given level from the one in `Cargo.toml`, commits
   it and tags it `v<version>`, as `release.yml` does today.
2. **build**: builds the six native targets, as today.
3. **release**: publishes the GitHub release `v<version>` with the six archives, marked as a
   **prerelease**. It never replaces another version's release. Nothing is announced.
4. **publish**: writes the release (see [Publishing](#publishing)).

### Promote

`promote.yml` ("Promote") is started from the Actions tab with an optional `version`. Every
job fails unless the run was started from `master` (`github.ref` is `refs/heads/master`).

1. **resolve**: works out the target and the kind of promote.
   - The target is the given version, or, when none is given, the version State's `latest`
     tag points at on `LINUX_X64`. A given version must be a bare `X.Y.Z`. Before any write,
     `resolve` fails unless State answers `200` for the target's row on all six native
     platforms and the GitHub release `v<target>` exists.
   - The current stable is the version State's `stable` tag points at on `LINUX_X64`.
   - The kind is **forward** when the target is newer than the current stable, **no-op**
     when it is the same, and **rollback** when it is older, comparing versions as semver.
2. **publish**: writes the promote (see [Publishing](#publishing)).
3. **release**: for a forward promote, or for a no-op promote whose target is still a GitHub
   prerelease. A target that is already a full release is left alone and not announced. Turns the GitHub prerelease `v<target>` into a
   full release, marks it as the repository's latest release, and announces it on Mastodon
   and Bluesky as `promote.yml` does today.

A no-op promote rewrites the same values in both stores and announces nothing. A rollback moves `stable` back and announces nothing; its GitHub release is left as it is.

### Publishing

Both workflows end their writes in a `publish` job, and it is the only job that declares
`environment: production`. In order:

1. **Mongo.** `bin/release-binary.sh` sets `betaNativeCliVersion` (beta) or
   `stableNativeCliVersion` (promote) to the version.
2. **State.** `bin/release-state.sh` logs in as `sdkrs@sdkman.io`, then:
   - for a beta, posts one row per native platform with `tags: ["latest"]`;
   - for a promote, assigns `stable` to the target's row on each native platform.

Before writing, `publish` reads State. A beta's `publish` fails if `latest` points at a
newer version on any native platform. A promote's `publish` fails if `stable` no longer
points where `resolve` found it. Re-running is harmless only while nothing newer has
shipped. If either fails, the job fails, and GitHub's "Re-run failed jobs" retries `publish` alone for the
same version, using the outputs of the jobs that passed.

The six rows are:

| Platform | Archive |
|---|---|
| `LINUX_X32` | `i686-unknown-linux-gnu` |
| `LINUX_X64` | `x86_64-unknown-linux-gnu` |
| `LINUX_ARM64` | `aarch64-unknown-linux-gnu` |
| `MAC_X64` | `x86_64-apple-darwin` |
| `MAC_ARM64` | `aarch64-apple-darwin` |
| `WINDOWS_X64` | `x86_64-pc-windows-msvc` |

Each row's URL is
`https://github.com/sdkman/sdkman-cli-native/releases/download/v<version>/sdkman-cli-native-<version>-<archive>.zip`.

### `bin/release-state.sh`

It lives once, as a reusable workflow in `sdkman/.github`, beside the reusable workflows both
CLIs already call, and both CLIs' workflows call it. It runs only in GitHub Actions, never from a shell, so the working agreement's
local-by-default rule does not apply to it: it always targets `https://state.sdkman.io`,
and its login comes from the `production` environment, which stands in for typing the
host back.

| Command | Does | Expects |
|---|---|---|
| `publish <candidate> <version> <tag> <PLATFORM>=<url>...` | logs in, then `POST /versions` per row with `visible: true` and `tags: [<tag>]` | `204` per row |
| `tag <candidate> <version> <tag> <PLATFORM>...` | logs in, then `POST /versions/tags` per platform | `204` per platform |
| `resolve <candidate> <tag> <PLATFORM>` | prints the version the tag points at, from State's public read | `200` |

## Business Rules

1. **Fail loudly.** A missing argument or variable fails before any request. Any status other than the expected one, or no answer at all, makes the
   script exit `1`. It prints the status, or the connection error, and State's answer on
   stderr.
   The password is never printed. `bin/release-binary.sh` likewise fails, rather than
   printing and exiting `0`, when a parameter is missing or the `mongo` shell exits non-zero, or the update does not match exactly one
   `application` document.
2. **A beta moves `latest` only.** Posting the row with `tags: ["latest"]` moves `latest` off
   the previous beta. `stable` stays where it is until a promote.
3. **A promote adds `stable` and nothing else.** It assigns the one tag, so the row keeps
   `latest` if it still has it. Re-posting a row adds the tags it lists and removes none,
   but it moves each tag it lists, so a re-post tagged `latest` takes `latest` from any
   newer beta (`sdkman-state` spec 022).
4. **Native tags move together.** Every write covers all six platforms and writes
   `LINUX_X64` last, so the version readers take from `LINUX_X64` moves only after the other
   five are written. Beta and Promote share one concurrency group. Reads that need one
   native version use `LINUX_X64`.
5. **Fresh reads.** `resolve` adds a cache-buster, because State's public reads are cached at
   the edge for up to ten minutes and a promote often follows its beta closely.
6. **Login rate limit.** State allows five logins per client address a minute. A `429` on
   login waits out the minute once and tries again.
7. **Secrets in `production` only.** `SDKRS_PASSWORD` and the `MONGO_*` secrets live in the
   `production` environment, which only `master` may use. None is a repository secret.
   The Mastodon and Bluesky secrets are repository secrets, read only by the promote's
   `release` job.

## Design Decisions

*Resolved in a grilling session on 2026-12-05.*

- **One process for both CLIs.** The native model of a beta that is promoted already matches
  State's tags, so `sdkman-cli` moves onto it rather than the other way round.
- **Writes in their own job.** Re-running a whole beta would bump again and cut a new
  version. A separate `publish` job retries only the writes.
- **Promote defaults to State's `latest`.** It promotes the newest beta whose State write completed. The
  newest git tag could be a beta whose publish failed.
- **One shared copy.** `sdkman/.github` already holds reusable workflows both CLIs call, so
  the State write lives there once rather than as two copies that can drift.
- **Mongo until step 12.** The Mongo write stays until every reader of `application` has
  moved to State (execution plan step 12), when it and its secrets are removed.

## Examples

Starting point: `0.8.0` carries `stable` and `latest`.

| Run | State afterwards | Mongo afterwards | GitHub |
|---|---|---|---|
| Beta, `patch` | `0.8.1` rows tagged `latest`; `0.8.0` keeps `stable` | beta `0.8.1`, stable `0.8.0` | prerelease `v0.8.1` |
| Promote, no version | `0.8.1` carries `stable` and `latest` | beta `0.8.1`, stable `0.8.1` | `v0.8.1` is a release, announced |
| Beta, `minor` | `0.9.0` tagged `latest`; `0.8.1` keeps `stable` | beta `0.9.0`, stable `0.8.1` | prerelease `v0.9.0` |
| Promote `0.8.1` | unchanged (no-op) | unchanged | unchanged, nothing announced |
| Promote `0.8.0` | `0.8.0` carries `stable` again (rollback) | stable `0.8.0` | unchanged, nothing announced |
| Beta whose State write answers `503` | rows posted before the `503` carry `latest`; `LINUX_X64` is unchanged; `publish` fails | beta written | prerelease exists; re-run `publish` |

## Out of Scope

- Moving `MONGO_*` from repository secrets to the `production` environment and limiting
  `production` to `master`: an operations step before this merges (execution plan step 6).
- Creating the `sdkrs` vendor login and storing its password: done in step 5, stored as an
  operations step before this merges.
- Removing the Mongo write: execution plan step 12.
- Who reads the State rows: Broker 2 (step 7) and hooks (step 8).
- Release notes, changelog format and the build matrix, which stay as they are.

## Acceptance Criteria

- [ ] `release.yml` is gone; `beta.yml` and `promote.yml` are started by hand only.
- [ ] A beta publishes a GitHub prerelease `v<version>` with six archives and announces nothing.
- [ ] A beta's `publish` sets `betaNativeCliVersion` and posts six `sdkrs` rows tagged `latest`.
- [ ] A promote with no version promotes the version State's `latest` points at on `LINUX_X64`.
- [ ] A forward promote assigns `stable` on all six platforms, sets `stableNativeCliVersion`,
      turns the prerelease into the latest release and announces it.
- [ ] A no-op or rollback promote writes both stores and neither changes the GitHub release
      nor announces.
- [ ] A promote never removes `latest` from any row.
- [ ] Only the `publish` job declares `environment: production`.
- [ ] This repository writes State only through the reusable workflow in `sdkman/.github`.
- [ ] `bin/release-state.sh` and `bin/release-binary.sh` exit non-zero on a missing argument,
      a missing variable or an unexpected answer, and never print the password.
- [ ] `bin/release-state.sh` has automated tests against a stub State, run on every pull request.
- [ ] `CLAUDE.md`'s Release Process describes the beta and promote workflows and both writes.
- [ ] The promote kind is computed by a script whose tests run on every pull request, covering
      forward, no-op and rollback, including `0.8.10` against `0.8.9`.
- [ ] `README.md`'s release badge points at `beta.yml`.
