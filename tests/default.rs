#[cfg(test)]
use assert_cmd::Command;
use serial_test::serial;
use std::{env, fs};
use support::{TestCandidate, VirtualEnv};

mod support;

#[test]
#[serial]
fn should_set_an_installed_version_as_default() -> Result<(), Box<dyn std::error::Error>> {
    let env = VirtualEnv {
        cli_version: "0.0.1".to_string(),
        native_version: "0.0.1".to_string(),
        candidates: vec![TestCandidate {
            name: "scala",
            versions: vec!["0.0.1", "0.0.2"],
            current_version: "0.0.1",
        }],
        config: None,
    };

    let sdkman_dir = support::virtual_env(env);
    let dir_string = sdkman_dir.path().to_str().unwrap();

    env::set_var("SDKMAN_DIR", dir_string);
    Command::new(assert_cmd::cargo::cargo_bin!("default"))
        .arg("scala")
        .arg("0.0.2")
        .assert()
        .success()
        .stdout("")
        .stderr("✓ Set scala 0.0.2 as the default version\n")
        .code(0);

    let file = sdkman_dir
        .path()
        .join("candidates")
        .join("scala")
        .join("current")
        .join("bin")
        .join("scala");
    let content = fs::read_to_string(file).unwrap();
    assert!(content.contains("Running scala 0.0.2"));

    Ok(())
}

#[test]
#[serial]
fn should_reset_the_current_default_version_as_default() -> Result<(), Box<dyn std::error::Error>> {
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
    Command::new(assert_cmd::cargo::cargo_bin!("default"))
        .arg("scala")
        .arg("0.0.1")
        .assert()
        .success()
        .stdout("")
        .stderr("✓ Set scala 0.0.1 as the default version\n")
        .code(0);

    let file = sdkman_dir
        .path()
        .join("candidates")
        .join("scala")
        .join("current")
        .join("bin")
        .join("scala");
    let content = fs::read_to_string(file).unwrap();
    assert!(content.contains("Running scala 0.0.1"));

    Ok(())
}

#[test]
#[serial]
fn should_not_set_an_uninstalled_version_as_default() -> Result<(), Box<dyn std::error::Error>> {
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
    Command::new(assert_cmd::cargo::cargo_bin!("default"))
        .arg("scala")
        .arg("0.0.2")
        .assert()
        .failure()
        .stdout("")
        .stderr("error: scala 0.0.2 is not installed\n  hint: run sdk install scala 0.0.2\n")
        .code(1);
    Ok(())
}

#[test]
#[serial]
fn should_reject_missing_arguments() -> Result<(), Box<dyn std::error::Error>> {
    Command::new(assert_cmd::cargo::cargo_bin!("default"))
        .assert()
        .failure()
        .stdout("")
        .stderr("error: missing arguments <SDK> <VERSION>\n  hint: run sdk default --help\n")
        .code(2);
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
        Command::new(assert_cmd::cargo::cargo_bin!("default"))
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

fn holder_with_scala_default() -> tempfile::TempDir {
    support::virtual_env_in_holder(VirtualEnv {
        cli_version: "0.0.1".to_string(),
        native_version: "0.0.1".to_string(),
        candidates: vec![TestCandidate {
            name: "scala",
            versions: vec!["0.0.1"],
            current_version: "0.0.1",
        }],
        config: None,
    })
}

#[test]
#[serial]
fn should_keep_the_default_link_for_a_rejected_version() {
    let holder = holder_with_scala_default();
    let sdkman_dir = holder.path().join(".sdkman");
    let current_link = sdkman_dir.join("candidates").join("scala").join("current");
    let recorded_target = fs::read_link(&current_link).unwrap();
    let tmp_dir = sdkman_dir.join("tmp");
    fs::create_dir_all(&tmp_dir).unwrap();

    env::set_var("SDKMAN_DIR", &sdkman_dir);
    Command::new(assert_cmd::cargo::cargo_bin!("default"))
        .arg("scala")
        .arg("../../../project")
        .assert()
        .failure()
        .code(1);

    assert_eq!(fs::read_link(&current_link).unwrap(), recorded_target);
    assert_eq!(fs::read_dir(&tmp_dir).unwrap().count(), 0);
}

#[test]
#[serial]
fn should_keep_the_default_link_absent_for_a_rejected_version() {
    let holder = holder_with_scala_default();
    let sdkman_dir = holder.path().join(".sdkman");
    let current_link = sdkman_dir.join("candidates").join("scala").join("current");
    symlink::remove_symlink_dir(&current_link).unwrap();
    let tmp_dir = sdkman_dir.join("tmp");
    fs::create_dir_all(&tmp_dir).unwrap();

    env::set_var("SDKMAN_DIR", &sdkman_dir);
    Command::new(assert_cmd::cargo::cargo_bin!("default"))
        .arg("scala")
        .arg("../../../project")
        .assert()
        .failure()
        .code(1);

    assert!(fs::symlink_metadata(&current_link).is_err());
    assert_eq!(fs::read_dir(&tmp_dir).unwrap().count(), 0);
}

#[test]
#[serial]
fn should_replace_a_dangling_default_link() -> Result<(), Box<dyn std::error::Error>> {
    let env = VirtualEnv {
        cli_version: "0.0.1".to_string(),
        native_version: "0.0.1".to_string(),
        candidates: vec![TestCandidate {
            name: "scala",
            versions: vec!["0.0.1", "0.0.2"],
            current_version: "0.0.1",
        }],
        config: None,
    };

    let sdkman_dir = support::virtual_env(env);
    let tmp_dir = sdkman_dir.path().join("tmp");
    fs::create_dir_all(&tmp_dir)?;
    let scala_dir = sdkman_dir.path().join("candidates").join("scala");
    fs::remove_dir_all(scala_dir.join("0.0.1"))?;

    env::set_var("SDKMAN_DIR", sdkman_dir.path());
    Command::new(assert_cmd::cargo::cargo_bin!("default"))
        .arg("scala")
        .arg("0.0.2")
        .assert()
        .success()
        .stdout("")
        .stderr("✓ Set scala 0.0.2 as the default version\n")
        .code(0);

    let content = fs::read_to_string(scala_dir.join("current").join("bin").join("scala"))?;
    assert!(content.contains("Running scala 0.0.2"));
    assert_eq!(fs::read_dir(&tmp_dir)?.count(), 0);

    Ok(())
}

#[test]
#[serial]
fn should_replace_a_dangling_file_link() -> Result<(), Box<dyn std::error::Error>> {
    let env = VirtualEnv {
        cli_version: "0.0.1".to_string(),
        native_version: "0.0.1".to_string(),
        candidates: vec![TestCandidate {
            name: "scala",
            versions: vec!["0.0.1", "0.0.2"],
            current_version: "0.0.1",
        }],
        config: None,
    };

    let sdkman_dir = support::virtual_env(env);
    let tmp_dir = sdkman_dir.path().join("tmp");
    fs::create_dir_all(&tmp_dir)?;
    let scala_dir = sdkman_dir.path().join("candidates").join("scala");
    let current_link = scala_dir.join("current");
    symlink::remove_symlink_dir(&current_link)?;
    symlink::symlink_file("gone", &current_link)?;

    env::set_var("SDKMAN_DIR", sdkman_dir.path());
    Command::new(assert_cmd::cargo::cargo_bin!("default"))
        .arg("scala")
        .arg("0.0.2")
        .assert()
        .success()
        .stdout("")
        .stderr("✓ Set scala 0.0.2 as the default version\n")
        .code(0);

    let content = fs::read_to_string(current_link.join("bin").join("scala"))?;
    assert!(content.contains("Running scala 0.0.2"));
    assert_eq!(fs::read_dir(&tmp_dir)?.count(), 0);

    Ok(())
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

    Command::new(assert_cmd::cargo::cargo_bin!("default"))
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
        Command::new(assert_cmd::cargo::cargo_bin!("default"))
            .arg("scala")
            .arg(version)
            .assert()
            .failure()
            .stdout("")
            .stderr(format!(
                "error: scala {version} is not installed\n  hint: run sdk install scala {version}\n"
            ))
            .code(1);
    }
    Ok(())
}

#[test]
#[serial]
fn should_set_a_plus_version_as_default() {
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

    Command::new(assert_cmd::cargo::cargo_bin!("default"))
        .arg("scala")
        .arg("21.0.1+12-open")
        .assert()
        .success()
        .stdout("")
        .stderr("✓ Set scala 21.0.1+12-open as the default version\n")
        .code(0);

    let file = sdkman_dir
        .path()
        .join("candidates")
        .join("scala")
        .join("current")
        .join("bin")
        .join("scala");
    let content = fs::read_to_string(file).unwrap();
    assert!(content.contains("Running scala 21.0.1+12-open"));
}

#[test]
#[serial]
fn should_set_a_local_version_as_default() {
    let holder = holder_with_scala_default();
    let sdkman_dir = holder.path().join(".sdkman");
    let candidate_dir = sdkman_dir.join("candidates").join("scala");
    symlink::symlink_dir(holder.path().join("project"), candidate_dir.join("my-jdk")).unwrap();
    env::set_var("SDKMAN_DIR", &sdkman_dir);

    Command::new(assert_cmd::cargo::cargo_bin!("default"))
        .arg("scala")
        .arg("my-jdk")
        .assert()
        .success()
        .stdout("")
        .stderr("✓ Set scala my-jdk as the default version\n")
        .code(0);

    assert!(candidate_dir
        .join("current")
        .join("bin")
        .join("tool")
        .exists());
}

#[test]
#[serial]
fn should_set_a_default_when_none_exists() -> Result<(), Box<dyn std::error::Error>> {
    let env = VirtualEnv {
        cli_version: "0.0.1".to_string(),
        native_version: "0.0.1".to_string(),
        candidates: vec![TestCandidate {
            name: "scala",
            versions: vec!["0.0.1", "0.0.2"],
            current_version: "0.0.1",
        }],
        config: None,
    };

    let sdkman_dir = support::virtual_env(env);
    let dir_string = sdkman_dir.path().to_str().unwrap();
    let current_link = sdkman_dir
        .path()
        .join("candidates")
        .join("scala")
        .join("current");
    symlink::remove_symlink_dir(&current_link)?;

    env::set_var("SDKMAN_DIR", dir_string);
    Command::new(assert_cmd::cargo::cargo_bin!("default"))
        .arg("scala")
        .arg("0.0.2")
        .assert()
        .success()
        .stdout("")
        .stderr("✓ Set scala 0.0.2 as the default version\n")
        .code(0);

    let content = fs::read_to_string(current_link.join("bin").join("scala"))?;
    assert!(content.contains("Running scala 0.0.2"));

    Ok(())
}

#[test]
#[serial]
fn should_set_a_default_over_a_directory() -> Result<(), Box<dyn std::error::Error>> {
    let env = VirtualEnv {
        cli_version: "0.0.1".to_string(),
        native_version: "0.0.1".to_string(),
        candidates: vec![TestCandidate {
            name: "scala",
            versions: vec!["0.0.1", "0.0.2"],
            current_version: "0.0.1",
        }],
        config: None,
    };

    let sdkman_dir = support::virtual_env(env);
    let dir_string = sdkman_dir.path().to_str().unwrap();
    let current_dir = sdkman_dir
        .path()
        .join("candidates")
        .join("scala")
        .join("current");
    symlink::remove_symlink_dir(&current_dir)?;
    fs::create_dir_all(current_dir.join("old"))?;

    env::set_var("SDKMAN_DIR", dir_string);
    Command::new(assert_cmd::cargo::cargo_bin!("default"))
        .arg("scala")
        .arg("0.0.2")
        .assert()
        .success()
        .stdout("")
        .stderr("✓ Set scala 0.0.2 as the default version\n")
        .code(0);

    let content = fs::read_to_string(current_dir.join("bin").join("scala"))?;
    assert!(content.contains("Running scala 0.0.2"));

    Ok(())
}
