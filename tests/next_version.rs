#![cfg(unix)]

use std::path::PathBuf;
use std::process::{Command, Output};

use tempfile::TempDir;

const DATE: &str = "2026-01-01T00:00:00Z";

struct Repo {
    dir: TempDir,
}

impl Repo {
    fn new() -> Self {
        let repo = Repo {
            dir: TempDir::new().expect("create a temporary directory"),
        };
        repo.git(&["init", "-q"], DATE);
        repo
    }

    fn tag(&self, name: &str, date: &str) {
        self.tag_one_commit(&[name], date);
    }

    fn tag_one_commit(&self, names: &[&str], date: &str) {
        let message = format!("commit for {}", names.join(" and "));
        self.git(&["commit", "-q", "--allow-empty", "-m", &message], date);
        for name in names {
            self.git(&["tag", "-a", name, "-m", name], date);
        }
    }

    fn git(&self, args: &[&str], date: &str) {
        let output = self
            .command("git", date)
            .args(args)
            .output()
            .expect("run git");
        assert!(
            output.status.success(),
            "git {args:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn next_version(&self, args: &[&str]) -> Output {
        self.command("bash", DATE)
            .arg(script())
            .args(args)
            .output()
            .expect("run bin/next-version.sh")
    }

    fn command(&self, program: &str, date: &str) -> Command {
        let mut command = Command::new(program);
        command
            .current_dir(self.dir.path())
            .env("GIT_AUTHOR_NAME", "Test Author")
            .env("GIT_AUTHOR_EMAIL", "author@example.com")
            .env("GIT_COMMITTER_NAME", "Test Committer")
            .env("GIT_COMMITTER_EMAIL", "committer@example.com")
            .env("GIT_COMMITTER_DATE", date)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null");
        command
    }
}

fn script() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("bin/next-version.sh")
}

fn assert_prints(output: &Output, version: &str) {
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!("{version}\n")
    );
    assert_eq!(output.status.code(), Some(0));
}

fn assert_fails_saying(output: &Output, fragment: &str) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains(fragment),
        "stderr should contain {fragment:?}, got {stderr:?}"
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn should_bump_the_patch_of_the_newest_tag() {
    let repo = Repo::new();
    repo.tag("v0.8.0", DATE);

    assert_prints(&repo.next_version(&["patch"]), "0.8.1");
}

#[test]
fn should_bump_the_minor_of_the_newest_tag() {
    let repo = Repo::new();
    repo.tag("v0.8.3", DATE);

    assert_prints(&repo.next_version(&["minor"]), "0.9.0");
}

#[test]
fn should_bump_the_major_of_the_newest_tag() {
    let repo = Repo::new();
    repo.tag("v0.8.3", DATE);

    assert_prints(&repo.next_version(&["major"]), "1.0.0");
}

#[test]
fn should_fail_when_the_next_tag_already_exists() {
    let repo = Repo::new();
    repo.tag("v0.8.1", "2025-12-01T00:00:00Z");
    repo.tag("v0.8.0", DATE);

    assert_fails_saying(&repo.next_version(&["patch"]), "v0.8.1");
}

#[test]
fn should_ignore_a_tag_without_the_v_prefix() {
    let repo = Repo::new();
    repo.tag("v0.8.0", DATE);
    repo.tag("0.9.0", "2026-02-01T00:00:00Z");

    assert_prints(&repo.next_version(&["patch"]), "0.8.1");
}

#[test]
fn should_take_the_newest_tag_by_date_and_not_by_version() {
    let repo = Repo::new();
    repo.tag("v1.5.0", "2022-01-01T00:00:00Z");
    repo.tag("v0.8.0", DATE);

    assert_prints(&repo.next_version(&["patch"]), "0.8.1");
}

#[test]
fn should_take_the_higher_version_when_two_tags_share_a_date() {
    let repo = Repo::new();
    repo.tag_one_commit(&["v0.8.9", "v0.8.10"], DATE);

    assert_prints(&repo.next_version(&["patch"]), "0.8.11");
}

#[test]
fn should_take_the_newest_tag_by_tag_date_and_not_by_commit_date() {
    let repo = Repo::new();
    repo.git(
        &["commit", "-q", "--allow-empty", "-m", "older commit"],
        DATE,
    );
    repo.tag("v0.8.1", "2026-02-01T00:00:00Z");
    repo.git(
        &["tag", "-a", "v0.9.0", "-m", "v0.9.0", "HEAD~1"],
        "2026-03-01T00:00:00Z",
    );

    assert_prints(&repo.next_version(&["patch"]), "0.9.1");
}

#[test]
fn should_ignore_tags_that_only_start_like_a_v_prefixed_version() {
    let repo = Repo::new();
    repo.tag("v0.8.0", DATE);
    repo.tag_one_commit(
        &["v0.9.0-rc1", "v0.9.0.1", "v0.09.0", "contrib-v1.0.0"],
        "2026-02-01T00:00:00Z",
    );

    assert_prints(&repo.next_version(&["patch"]), "0.8.1");
}

#[test]
fn should_fail_when_no_tag_is_a_v_prefixed_version() {
    let repo = Repo::new();
    repo.tag("0.8.0", DATE);
    repo.tag("latest", DATE);

    assert_fails_saying(&repo.next_version(&["patch"]), "vX.Y.Z");
}

#[test]
fn should_fail_for_an_unknown_level() {
    let repo = Repo::new();
    repo.tag("v0.8.0", DATE);

    assert_fails_saying(&repo.next_version(&["huge"]), "patch|minor|major");
}

#[test]
fn should_fail_when_no_level_is_given() {
    let repo = Repo::new();
    repo.tag("v0.8.0", DATE);

    assert_fails_saying(&repo.next_version(&[]), "patch|minor|major");
}
