#[cfg(test)]
use assert_cmd::Command;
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
    Command::new(assert_cmd::cargo::cargo_bin!("uninstall"))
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
    Command::new(assert_cmd::cargo::cargo_bin!("uninstall"))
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
    Command::new(assert_cmd::cargo::cargo_bin!("uninstall"))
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
    Command::new(assert_cmd::cargo::cargo_bin!("uninstall"))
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
    Command::new(assert_cmd::cargo::cargo_bin!("uninstall"))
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
    let holder = support::virtual_env_in_holder(VirtualEnv {
        cli_version: "0.0.1".to_string(),
        native_version: "0.0.1".to_string(),
        candidates: vec![TestCandidate {
            name: "scala",
            versions: vec!["0.0.1"],
            current_version: "0.0.1",
        }],
        config: None,
    });
    env::set_var("SDKMAN_DIR", holder.path().join(".sdkman"));

    let absolute_project = holder.path().join("project");
    let versions = [
        "../../../project",
        absolute_project.to_str().unwrap(),
        ".",
        "..",
        "a/",
        "",
    ];
    for version in versions {
        Command::new(assert_cmd::cargo::cargo_bin!("uninstall"))
            .env("NO_COLOR", "1")
            .arg("scala")
            .arg(version)
            .assert()
            .failure()
            .stdout("")
            .stderr(format!(
                "error: scala {version} is not a valid version\n  hint: run sdk list scala to see installed versions\n"
            ))
            .code(1);
    }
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

            let mut command = Command::new(assert_cmd::cargo::cargo_bin!("uninstall"));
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
fn should_report_an_unknown_sdk_before_an_invalid_version() {
    let holder = support::virtual_env_in_holder(VirtualEnv {
        cli_version: "0.0.1".to_string(),
        native_version: "0.0.1".to_string(),
        candidates: vec![TestCandidate {
            name: "scala",
            versions: vec!["0.0.1"],
            current_version: "0.0.1",
        }],
        config: None,
    });
    env::set_var("SDKMAN_DIR", holder.path().join(".sdkman"));

    Command::new(assert_cmd::cargo::cargo_bin!("uninstall"))
        .env("NO_COLOR", "1")
        .arg("zcala")
        .arg("../../x")
        .assert()
        .failure()
        .stdout("")
        .stderr("error: unknown SDK zcala\n  hint: did you mean scala?\n")
        .code(1);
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
        Command::new(assert_cmd::cargo::cargo_bin!("uninstall"))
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

    Command::new(assert_cmd::cargo::cargo_bin!("uninstall"))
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
    let holder = support::virtual_env_in_holder(VirtualEnv {
        cli_version: "0.0.1".to_string(),
        native_version: "0.0.1".to_string(),
        candidates: vec![TestCandidate {
            name: "scala",
            versions: vec!["0.0.1"],
            current_version: "0.0.1",
        }],
        config: None,
    });
    let sdkman_dir = holder.path().join(".sdkman");
    let local_version = sdkman_dir.join("candidates").join("scala").join("my-jdk");
    symlink::symlink_dir(holder.path().join("project"), &local_version).unwrap();
    env::set_var("SDKMAN_DIR", &sdkman_dir);

    Command::new(assert_cmd::cargo::cargo_bin!("uninstall"))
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
