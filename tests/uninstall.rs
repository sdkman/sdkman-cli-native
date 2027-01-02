use predicates::prelude::PredicateBooleanExt;
use serial_test::serial;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use support::{TestCandidate, VirtualEnv};

mod support;

#[test]
#[serial]
fn should_successfully_remove_unused_candidate_version() -> Result<(), Box<dyn std::error::Error>> {
    let env = VirtualEnv {
        cli_version: "0.0.1".to_string(),
        native_version: "0.0.1".to_string(),
        candidates: vec![TestCandidate {
            name: "scala",
            versions: vec!["0.0.1", "0.0.2"],
            current_version: "0.0.2",
        }],
        config: None,
    };

    let sdkman_dir = support::virtual_env(env);
    let dir_string = sdkman_dir.path().to_str().unwrap();

    env::set_var("SDKMAN_DIR", dir_string);
    support::command(assert_cmd::cargo::cargo_bin!("uninstall"))
        .arg("scala")
        .arg("0.0.1")
        .assert()
        .success()
        .stdout("")
        .stderr("✓ Uninstalled scala 0.0.1\n")
        .code(0);

    let exists = sdkman_dir
        .path()
        .join("candidates")
        .join("scala")
        .join("0.0.1")
        .exists();
    assert!(!exists);

    Ok(())
}

#[test]
#[serial]
fn should_successfully_remove_current_candidate_version_when_forced(
) -> Result<(), Box<dyn std::error::Error>> {
    let env = VirtualEnv {
        cli_version: "0.0.1".to_string(),
        native_version: "0.0.1".to_string(),
        candidates: vec![TestCandidate {
            name: "scala",
            versions: vec!["0.0.1", "0.0.2"],
            current_version: "0.0.2",
        }],
        config: None,
    };

    let sdkman_dir = support::virtual_env(env);
    let dir_string = sdkman_dir.path().to_str().unwrap();

    env::set_var("SDKMAN_DIR", dir_string);
    support::command(assert_cmd::cargo::cargo_bin!("uninstall"))
        .arg("scala")
        .arg("0.0.2")
        .arg("--force")
        .assert()
        .success()
        .stdout("")
        .stderr("✓ Uninstalled scala 0.0.2\nwarning: scala has no default version now\n")
        .code(0);

    let exists = sdkman_dir
        .path()
        .join("candidates")
        .join("scala")
        .join("0.0.2")
        .exists();
    assert!(!exists);

    Ok(())
}

#[test]
#[serial]
fn should_fail_if_candidate_version_is_current_when_not_forced(
) -> Result<(), Box<dyn std::error::Error>> {
    let env = VirtualEnv {
        cli_version: "0.0.1".to_string(),
        native_version: "0.0.1".to_string(),
        candidates: vec![TestCandidate {
            name: "scala",
            versions: vec!["0.0.1", "0.0.2"],
            current_version: "0.0.2",
        }],
        config: None,
    };

    let sdkman_dir = support::virtual_env(env);
    let dir_string = sdkman_dir.path().to_str().unwrap();

    env::set_var("SDKMAN_DIR", dir_string);
    support::command(assert_cmd::cargo::cargo_bin!("uninstall"))
        .arg("scala")
        .arg("0.0.2")
        .assert()
        .failure()
        .stdout("")
        .stderr(
            "error: scala 0.0.2 is the default version\n  \
hint: run sdk default scala <version> first\n  \
hint: or run sdk uninstall --force scala 0.0.2\n",
        )
        .code(1);
    Ok(())
}

#[test]
#[serial]
fn should_fail_if_candidate_is_invalid() -> Result<(), Box<dyn std::error::Error>> {
    let env = VirtualEnv {
        cli_version: "0.0.1".to_string(),
        native_version: "0.0.1".to_string(),
        candidates: vec![TestCandidate {
            name: "scala",
            versions: vec!["0.0.1"],
            current_version: "0.0.1",
        }],
        config: None,
    };

    let sdkman_dir = support::virtual_env(env);
    let dir_string = sdkman_dir.path().to_str().unwrap();

    env::set_var("SDKMAN_DIR", dir_string);
    support::command(assert_cmd::cargo::cargo_bin!("uninstall"))
        .arg("zcala")
        .arg("0.0.2")
        .assert()
        .failure()
        .stdout("")
        .stderr("error: unknown SDK zcala\n  hint: did you mean scala?\n")
        .code(1);
    Ok(())
}

#[test]
#[serial]
fn should_fail_if_candidate_version_is_not_found() -> Result<(), Box<dyn std::error::Error>> {
    let env = VirtualEnv {
        cli_version: "0.0.1".to_string(),
        native_version: "0.0.1".to_string(),
        candidates: vec![TestCandidate {
            name: "scala",
            versions: vec!["0.0.1"],
            current_version: "0.0.1",
        }],
        config: None,
    };

    let sdkman_dir = support::virtual_env(env);
    let dir_string = sdkman_dir.path().to_str().unwrap();

    env::set_var("SDKMAN_DIR", dir_string);
    support::command(assert_cmd::cargo::cargo_bin!("uninstall"))
        .arg("scala")
        .arg("0.0.2")
        .assert()
        .failure()
        .stdout("")
        .stderr("error: scala 0.0.2 is not installed\n  hint: run sdk list scala to see installed versions\n")
        .code(1);
    Ok(())
}

#[test]
#[serial]
fn should_reject_a_version_that_is_not_a_single_name() {
    support::assert_rejects_invalid_versions(assert_cmd::cargo::cargo_bin!("uninstall"));
}

#[test]
#[serial]
fn should_reject_current_as_a_version() {
    support::assert_rejects_current(assert_cmd::cargo::cargo_bin!("uninstall"));
}

#[test]
#[serial]
fn should_require_the_exact_spelling() {
    support::assert_requires_exact_spelling(
        assert_cmd::cargo::cargo_bin!("uninstall"),
        "run sdk list scala to see installed versions",
    );
}

#[test]
#[serial]
#[cfg(target_os = "linux")]
fn should_suggest_the_first_spelling_in_byte_order() {
    support::assert_suggests_first_spelling_in_byte_order(assert_cmd::cargo::cargo_bin!(
        "uninstall"
    ));
}

fn tree(root: &Path) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(&dir).expect("cannot read directory") {
            let path = entry.expect("cannot read directory entry").path();
            if fs::symlink_metadata(&path)
                .expect("cannot read metadata")
                .is_dir()
            {
                pending.push(path.clone());
            }
            paths.push(path);
        }
    }
    paths.sort();
    paths
}

#[test]
#[serial]
fn should_remove_nothing_for_a_rejected_version() {
    let holder = support::virtual_env_in_holder(VirtualEnv {
        cli_version: "0.0.1".to_string(),
        native_version: "0.0.1".to_string(),
        candidates: vec![TestCandidate {
            name: "scala",
            versions: vec!["0.0.1", "0.0.2"],
            current_version: "0.0.2",
        }],
        config: None,
    });
    let sdkman_dir = holder.path().join(".sdkman");
    let current_link = sdkman_dir.join("candidates").join("scala").join("current");
    env::set_var("SDKMAN_DIR", &sdkman_dir);

    for version in ["../../../project", "..", "../../.."] {
        for force in [false, true] {
            let tree_before = tree(holder.path());
            let current_before = fs::read_link(&current_link).unwrap();

            let mut command = support::command(assert_cmd::cargo::cargo_bin!("uninstall"));
            command.env("NO_COLOR", "1").arg("scala").arg(version);
            if force {
                command.arg("--force");
            }
            command
                .assert()
                .failure()
                .stdout("")
                .stderr(format!(
                    "error: scala {version} is not a valid version\n  hint: run sdk list scala to see installed versions\n"
                ))
                .code(1);

            assert_eq!(tree(holder.path()), tree_before);
            assert_eq!(fs::read_link(&current_link).unwrap(), current_before);
        }
    }
}

#[test]
#[serial]
fn should_remove_nothing_for_the_version_current() {
    let holder = support::virtual_env_in_holder(VirtualEnv {
        cli_version: "0.0.1".to_string(),
        native_version: "0.0.1".to_string(),
        candidates: vec![TestCandidate {
            name: "scala",
            versions: vec!["0.0.1", "0.0.2"],
            current_version: "0.0.2",
        }],
        config: None,
    });
    let sdkman_dir = holder.path().join(".sdkman");
    let current_link = sdkman_dir.join("candidates").join("scala").join("current");
    env::set_var("SDKMAN_DIR", &sdkman_dir);

    for force in [false, true] {
        let tree_before = tree(holder.path());
        let current_before = fs::read_link(&current_link).unwrap();

        let mut command = support::command(assert_cmd::cargo::cargo_bin!("uninstall"));
        command.env("NO_COLOR", "1").arg("scala").arg("current");
        if force {
            command.arg("--force");
        }
        command
            .assert()
            .failure()
            .stdout("")
            .stderr(
                "error: scala current is not a valid version\n  hint: run sdk current scala to see the default version\n",
            )
            .code(1);

        assert_eq!(tree(holder.path()), tree_before);
        assert_eq!(fs::read_link(&current_link).unwrap(), current_before);
    }
}

#[test]
#[serial]
fn should_remove_nothing_for_a_version_in_another_case() {
    let sdkman_dir = support::virtual_env(VirtualEnv {
        cli_version: "0.0.1".to_string(),
        native_version: "0.0.1".to_string(),
        candidates: vec![TestCandidate {
            name: "scala",
            versions: vec!["0.0.1", "17.0.9-tem"],
            current_version: "17.0.9-tem",
        }],
        config: None,
    });
    let current_link = sdkman_dir
        .path()
        .join("candidates")
        .join("scala")
        .join("current");
    env::set_var("SDKMAN_DIR", sdkman_dir.path());

    for force in [false, true] {
        let tree_before = tree(sdkman_dir.path());
        let current_before = fs::read_link(&current_link).unwrap();

        let mut command = support::command(assert_cmd::cargo::cargo_bin!("uninstall"));
        command.env("NO_COLOR", "1").arg("scala").arg("17.0.9-TEM");
        if force {
            command.arg("--force");
        }
        command
            .assert()
            .failure()
            .stdout("")
            .stderr(predicates::str::starts_with(
                "error: scala 17.0.9-TEM is not installed\n",
            ))
            .code(1);

        assert_eq!(tree(sdkman_dir.path()), tree_before);
        assert_eq!(fs::read_link(&current_link).unwrap(), current_before);
    }
}

fn assert_guards_default(link_target: impl FnOnce(&Path) -> PathBuf) {
    let sdkman_dir = support::virtual_env(VirtualEnv {
        cli_version: "0.0.1".to_string(),
        native_version: "0.0.1".to_string(),
        candidates: vec![TestCandidate {
            name: "scala",
            versions: vec!["0.0.1", "17.0.9-tem"],
            current_version: "17.0.9-tem",
        }],
        config: None,
    });
    let scala_dir = sdkman_dir.path().join("candidates").join("scala");
    let current_link = scala_dir.join("current");
    symlink::remove_symlink_dir(&current_link).unwrap();
    symlink::symlink_dir(link_target(&scala_dir), &current_link).unwrap();
    env::set_var("SDKMAN_DIR", sdkman_dir.path());
    let tree_before = tree(sdkman_dir.path());

    support::command(assert_cmd::cargo::cargo_bin!("uninstall"))
        .arg("scala")
        .arg("17.0.9-tem")
        .assert()
        .failure()
        .stdout("")
        .stderr(
            "error: scala 17.0.9-tem is the default version\n  \
hint: run sdk default scala <version> first\n  \
hint: or run sdk uninstall --force scala 17.0.9-tem\n",
        )
        .code(1);

    assert_eq!(tree(sdkman_dir.path()), tree_before);
}

#[test]
#[serial]
fn should_guard_a_default_linked_through_another_path() {
    assert_guards_default(|_| Path::new("..").join("scala").join("17.0.9-tem"));
}

#[test]
#[serial]
#[cfg(any(target_os = "macos", windows))]
fn should_guard_a_default_linked_in_another_case() {
    assert_guards_default(|scala_dir| scala_dir.join("17.0.9-TEM"));
}

#[test]
#[serial]
fn should_warn_when_current_is_a_copy() {
    let sdkman_dir = support::virtual_env(VirtualEnv {
        cli_version: "0.0.1".to_string(),
        native_version: "0.0.1".to_string(),
        candidates: vec![TestCandidate {
            name: "scala",
            versions: vec!["0.0.1", "0.0.2"],
            current_version: "0.0.2",
        }],
        config: None,
    });
    let scala_dir = sdkman_dir.path().join("candidates").join("scala");
    let current_dir = scala_dir.join("current");
    symlink::remove_symlink_dir(&current_dir).unwrap();
    fs::create_dir(&current_dir).unwrap();
    env::set_var("SDKMAN_DIR", sdkman_dir.path());

    support::command(assert_cmd::cargo::cargo_bin!("uninstall"))
        .arg("scala")
        .arg("0.0.1")
        .assert()
        .success()
        .stdout("")
        .stderr(
            predicates::str::contains(
                "warning: cannot tell which version is the default version of scala",
            )
            .and(predicates::str::contains("✓ Uninstalled scala 0.0.1")),
        )
        .code(0);

    assert!(fs::symlink_metadata(scala_dir.join("0.0.1")).is_err());
}

#[test]
#[serial]
fn should_report_an_unknown_sdk_before_an_invalid_version() {
    support::assert_reports_unknown_sdk_first(assert_cmd::cargo::cargo_bin!("uninstall"));
}

#[test]
#[serial]
#[cfg(not(windows))]
fn should_treat_backslash_and_colon_as_plain_characters() -> Result<(), Box<dyn std::error::Error>>
{
    let env = VirtualEnv {
        cli_version: "0.0.1".to_string(),
        native_version: "0.0.1".to_string(),
        candidates: vec![TestCandidate {
            name: "scala",
            versions: vec!["0.0.1"],
            current_version: "0.0.1",
        }],
        config: None,
    };

    let sdkman_dir = support::virtual_env(env);
    let dir_string = sdkman_dir.path().to_str().unwrap();

    env::set_var("SDKMAN_DIR", dir_string);
    for version in ["a\\b", "a:b", "a.."] {
        support::command(assert_cmd::cargo::cargo_bin!("uninstall"))
            .arg("scala")
            .arg(version)
            .assert()
            .failure()
            .stdout("")
            .stderr(format!(
                "error: scala {version} is not installed\n  hint: run sdk list scala to see installed versions\n"
            ))
            .code(1);
    }
    Ok(())
}

#[test]
#[serial]
fn should_uninstall_a_plus_version() {
    let sdkman_dir = support::virtual_env(VirtualEnv {
        cli_version: "0.0.1".to_string(),
        native_version: "0.0.1".to_string(),
        candidates: vec![TestCandidate {
            name: "scala",
            versions: vec!["0.0.1", "21.0.1+12-open"],
            current_version: "0.0.1",
        }],
        config: None,
    });
    env::set_var("SDKMAN_DIR", sdkman_dir.path().to_str().unwrap());

    support::command(assert_cmd::cargo::cargo_bin!("uninstall"))
        .arg("scala")
        .arg("21.0.1+12-open")
        .assert()
        .success()
        .stdout("")
        .stderr("✓ Uninstalled scala 21.0.1+12-open\n")
        .code(0);

    let exists = sdkman_dir
        .path()
        .join("candidates")
        .join("scala")
        .join("21.0.1+12-open")
        .exists();
    assert!(!exists);
}

#[test]
#[serial]
fn should_uninstall_a_local_version() {
    let holder = support::holder_with_scala_default();
    let sdkman_dir = holder.path().join(".sdkman");
    let local_version = sdkman_dir.join("candidates").join("scala").join("my-jdk");
    symlink::symlink_dir(holder.path().join("project"), &local_version).unwrap();
    env::set_var("SDKMAN_DIR", &sdkman_dir);

    support::command(assert_cmd::cargo::cargo_bin!("uninstall"))
        .arg("scala")
        .arg("my-jdk")
        .assert()
        .success()
        .stdout("")
        .stderr("✓ Uninstalled scala my-jdk\n")
        .code(0);

    assert!(fs::symlink_metadata(&local_version).is_err());
    assert!(holder
        .path()
        .join("project")
        .join("bin")
        .join("tool")
        .exists());
}
