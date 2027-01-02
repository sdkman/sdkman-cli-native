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
    support::command(assert_cmd::cargo::cargo_bin!("default"))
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
fn should_keep_the_previous_default_version_installed() -> Result<(), Box<dyn std::error::Error>> {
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
    fs::create_dir(&tmp_dir)?;
    let scala_dir = sdkman_dir.path().join("candidates").join("scala");

    env::set_var("SDKMAN_DIR", sdkman_dir.path());
    support::command(assert_cmd::cargo::cargo_bin!("default"))
        .arg("scala")
        .arg("0.0.2")
        .assert()
        .success()
        .stdout("")
        .stderr("✓ Set scala 0.0.2 as the default version\n")
        .code(0);

    let previous_file = scala_dir.join("0.0.1").join("bin").join("scala");
    assert!(fs::read_to_string(previous_file)?.contains("Running scala 0.0.1"));
    assert!(fs::read_link(scala_dir.join("current"))?.ends_with("0.0.2"));
    assert_eq!(fs::read_dir(&tmp_dir)?.count(), 0);

    Ok(())
}

#[test]
#[serial]
fn should_create_tmp_when_it_is_missing() -> Result<(), Box<dyn std::error::Error>> {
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
    assert!(!tmp_dir.exists());

    env::set_var("SDKMAN_DIR", sdkman_dir.path());
    support::command(assert_cmd::cargo::cargo_bin!("default"))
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
    assert!(fs::read_to_string(file)?.contains("Running scala 0.0.2"));
    assert!(tmp_dir.is_dir());
    assert_eq!(fs::read_dir(&tmp_dir)?.count(), 0);

    Ok(())
}

#[test]
#[serial]
fn should_fail_when_tmp_is_a_file() -> Result<(), Box<dyn std::error::Error>> {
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
    let tmp_path = sdkman_dir.path().join("tmp");
    fs::write(&tmp_path, "")?;
    let current_link_path = sdkman_dir
        .path()
        .join("candidates")
        .join("scala")
        .join("current");
    let target_before = fs::read_link(&current_link_path)?;

    env::set_var("SDKMAN_DIR", sdkman_dir.path());
    let output = support::command(assert_cmd::cargo::cargo_bin!("default"))
        .arg("scala")
        .arg("0.0.2")
        .assert()
        .failure()
        .code(1)
        .stdout("")
        .get_output()
        .clone();

    let stderr = String::from_utf8(output.stderr)?;
    let stage_prefix = format!(
        "error: cannot create {}/default-",
        sdkman_cli_native::ui::path(&tmp_path)
    );
    assert!(stderr.starts_with(&stage_prefix), "{stderr}");
    assert!(!stderr.contains("hint:"), "{stderr}");
    assert_eq!(fs::read_link(&current_link_path)?, target_before);
    assert!(tmp_path.is_file());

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
    support::command(assert_cmd::cargo::cargo_bin!("default"))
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
    support::command(assert_cmd::cargo::cargo_bin!("default"))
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
    support::command(assert_cmd::cargo::cargo_bin!("default"))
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
    support::assert_rejects_invalid_versions(assert_cmd::cargo::cargo_bin!("default"));
}

#[test]
#[serial]
fn should_reject_current_as_a_version() {
    support::assert_rejects_current(assert_cmd::cargo::cargo_bin!("default"));
}

#[test]
#[serial]
fn should_require_the_exact_spelling() {
    support::assert_requires_exact_spelling(
        assert_cmd::cargo::cargo_bin!("default"),
        "run sdk install scala CURRENT",
    );
}

#[test]
#[serial]
#[cfg(target_os = "linux")]
fn should_suggest_the_first_spelling_in_byte_order() {
    support::assert_suggests_first_spelling_in_byte_order(assert_cmd::cargo::cargo_bin!("default"));
}

#[test]
#[serial]
fn should_keep_the_default_link_for_a_rejected_version() {
    let holder = support::holder_with_scala_default();
    let sdkman_dir = holder.path().join(".sdkman");
    let current_link = sdkman_dir.join("candidates").join("scala").join("current");
    let recorded_target = fs::read_link(&current_link).unwrap();
    let tmp_dir = sdkman_dir.join("tmp");
    fs::create_dir_all(&tmp_dir).unwrap();

    env::set_var("SDKMAN_DIR", &sdkman_dir);
    support::command(assert_cmd::cargo::cargo_bin!("default"))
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
fn should_write_nothing_for_the_version_current() {
    let holder = support::holder_with_scala_default();
    let sdkman_dir = holder.path().join(".sdkman");
    let current_link = sdkman_dir.join("candidates").join("scala").join("current");
    let recorded_target = fs::read_link(&current_link).unwrap();
    let tmp_dir = sdkman_dir.join("tmp");
    fs::create_dir_all(&tmp_dir).unwrap();

    env::set_var("SDKMAN_DIR", &sdkman_dir);
    support::command(assert_cmd::cargo::cargo_bin!("default"))
        .arg("scala")
        .arg("current")
        .assert()
        .failure()
        .code(1);

    assert_eq!(fs::read_link(&current_link).unwrap(), recorded_target);
    assert_eq!(fs::read_dir(&tmp_dir).unwrap().count(), 0);
}

#[test]
#[serial]
fn should_keep_the_default_link_absent_for_a_rejected_version() {
    let holder = support::holder_with_scala_default();
    let sdkman_dir = holder.path().join(".sdkman");
    let current_link = sdkman_dir.join("candidates").join("scala").join("current");
    symlink::remove_symlink_dir(&current_link).unwrap();
    let tmp_dir = sdkman_dir.join("tmp");
    fs::create_dir_all(&tmp_dir).unwrap();

    env::set_var("SDKMAN_DIR", &sdkman_dir);
    support::command(assert_cmd::cargo::cargo_bin!("default"))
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
    support::command(assert_cmd::cargo::cargo_bin!("default"))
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
    support::command(assert_cmd::cargo::cargo_bin!("default"))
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
    support::assert_reports_unknown_sdk_first(assert_cmd::cargo::cargo_bin!("default"));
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
        support::command(assert_cmd::cargo::cargo_bin!("default"))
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

    support::command(assert_cmd::cargo::cargo_bin!("default"))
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
    let holder = support::holder_with_scala_default();
    let sdkman_dir = holder.path().join(".sdkman");
    let candidate_dir = sdkman_dir.join("candidates").join("scala");
    symlink::symlink_dir(holder.path().join("project"), candidate_dir.join("my-jdk")).unwrap();
    env::set_var("SDKMAN_DIR", &sdkman_dir);

    support::command(assert_cmd::cargo::cargo_bin!("default"))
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
    support::command(assert_cmd::cargo::cargo_bin!("default"))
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
    support::command(assert_cmd::cargo::cargo_bin!("default"))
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

#[cfg(debug_assertions)]
mod faults {
    use sdkman_cli_native::ui;
    use serial_test::serial;
    use std::path::{Path, PathBuf};
    use std::{env, fs};
    use tempfile::TempDir;

    use super::support::{self, TestCandidate, VirtualEnv};

    fn entry_names(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    fn prepare_current(scala_dir: &Path, kind: &str) {
        let current_path = scala_dir.join("current");
        match kind {
            "link" => {}
            "dangling" => fs::remove_dir_all(scala_dir.join("0.0.1")).unwrap(),
            "copy" => {
                symlink::remove_symlink_dir(&current_path).unwrap();
                fs::create_dir(&current_path).unwrap();
                fs::write(current_path.join("marker"), "old").unwrap();
            }
            "none" => symlink::remove_symlink_dir(&current_path).unwrap(),
            other => panic!("unknown kind of current: {other}"),
        }
    }

    fn current_state(current_path: &Path) -> (bool, Option<PathBuf>, Option<String>) {
        (
            fs::symlink_metadata(current_path).is_ok(),
            fs::read_link(current_path).ok(),
            fs::read_to_string(current_path.join("marker")).ok(),
        )
    }

    fn fault_env(kind: &str) -> TempDir {
        let sdkman_dir = support::virtual_env(VirtualEnv {
            cli_version: "0.0.1".to_string(),
            native_version: "0.0.1".to_string(),
            candidates: vec![TestCandidate {
                name: "scala",
                versions: vec!["0.0.1", "0.0.2"],
                current_version: "0.0.1",
            }],
            config: None,
        });
        fs::create_dir_all(sdkman_dir.path().join("tmp")).unwrap();
        prepare_current(&sdkman_dir.path().join("candidates").join("scala"), kind);
        sdkman_dir
    }

    fn assert_failed_default_keeps_current(
        kind: &str,
        faults: &str,
        message: &str,
    ) -> (String, PathBuf) {
        let sdkman_dir = fault_env(kind);
        let tmp_dir = sdkman_dir.path().join("tmp");
        let scala_dir = sdkman_dir.path().join("candidates").join("scala");
        let current_path = scala_dir.join("current");
        let state_before = current_state(&current_path);
        let names_before = entry_names(&scala_dir);

        env::set_var("SDKMAN_DIR", sdkman_dir.path());
        let output = support::command(assert_cmd::cargo::cargo_bin!("default"))
            .env("SDKMAN_DEFAULT_FAULT", faults)
            .arg("scala")
            .arg("0.0.2")
            .assert()
            .failure()
            .code(1)
            .stdout("")
            .get_output()
            .clone();

        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(stderr.starts_with(message), "{kind}: {stderr}");
        assert_eq!(current_state(&current_path), state_before, "{kind}");
        assert_eq!(entry_names(&scala_dir), names_before, "{kind}");
        assert!(entry_names(&tmp_dir).is_empty(), "{kind}");
        (stderr, sdkman_dir.path().to_path_buf())
    }

    fn assert_names_stage_dir(stderr: &str, sdkman_dir: &Path, before: &str, after: &str) {
        let scala_path = ui::path(&sdkman_dir.join("candidates").join("scala")).to_string();
        let before = before.replace("{scala}", &scala_path);
        let after = after.replace("{scala}", &scala_path);
        let stage_prefix = format!("{before}{}/default-", ui::path(&sdkman_dir.join("tmp")));
        let stage_suffix = format!("{after}\n");
        let stage_id = stderr
            .strip_prefix(&stage_prefix)
            .and_then(|rest| rest.strip_suffix(&stage_suffix))
            .unwrap_or_else(|| panic!("expected {stage_prefix}<pid>-<nanos>{after}, got {stderr}"));
        let is_number =
            |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
        assert!(
            stage_id
                .split_once('-')
                .is_some_and(|(pid, nanos)| is_number(pid) && is_number(nanos)),
            "expected <pid>-<nanos>, got {stage_id} in {stderr}"
        );
    }

    #[test]
    #[serial]
    fn should_keep_current_when_link_and_copy_fail() {
        for kind in ["link", "dangling", "copy", "none"] {
            let (stderr, sdkman_dir) =
                assert_failed_default_keeps_current(kind, "link,copy", "error: cannot copy ");
            assert_names_stage_dir(
                &stderr,
                &sdkman_dir,
                "error: cannot copy {scala}/0.0.2 to ",
                ": injected fault",
            );
        }
    }

    fn assert_keeps_current_when_not_placed(faults: &str) {
        for kind in ["link", "dangling", "copy", "none"] {
            let (stderr, sdkman_dir) =
                assert_failed_default_keeps_current(kind, faults, "error: cannot move ");
            assert_names_stage_dir(
                &stderr,
                &sdkman_dir,
                "error: cannot move ",
                "/0.0.2 to {scala}/current: injected fault",
            );
        }
    }

    #[test]
    #[serial]
    fn should_keep_current_when_the_copy_cannot_be_moved_into_place() {
        assert_keeps_current_when_not_placed("link,place");
    }

    #[test]
    #[serial]
    fn should_keep_current_when_the_link_cannot_be_moved_into_place() {
        assert_keeps_current_when_not_placed("place");
    }

    #[test]
    #[serial]
    fn should_keep_current_when_it_cannot_be_moved_aside() {
        for kind in ["link", "dangling", "copy"] {
            let (stderr, sdkman_dir) =
                assert_failed_default_keeps_current(kind, "aside", "error: cannot move ");
            assert_names_stage_dir(
                &stderr,
                &sdkman_dir,
                "error: cannot move {scala}/current to ",
                "/current: injected fault",
            );
        }
    }

    #[test]
    #[serial]
    fn should_move_a_link_across_file_systems() {
        for kind in ["link", "dangling", "none"] {
            let sdkman_dir = fault_env(kind);
            let tmp_dir = sdkman_dir.path().join("tmp");
            let current_path = sdkman_dir
                .path()
                .join("candidates")
                .join("scala")
                .join("current");

            env::set_var("SDKMAN_DIR", sdkman_dir.path());
            let output = support::command(assert_cmd::cargo::cargo_bin!("default"))
                .env("SDKMAN_DEFAULT_FAULT", "device")
                .arg("scala")
                .arg("0.0.2")
                .assert()
                .success()
                .code(0)
                .stdout("")
                .get_output()
                .clone();

            let stderr = String::from_utf8(output.stderr).unwrap();
            assert_eq!(
                stderr, "✓ Set scala 0.0.2 as the default version\n",
                "{kind}"
            );
            let link_target = fs::read_link(&current_path).unwrap();
            assert!(link_target.ends_with("0.0.2"), "{kind}: {link_target:?}");
            assert!(entry_names(&tmp_dir).is_empty(), "{kind}");
        }
    }

    #[test]
    #[serial]
    fn should_keep_current_when_a_link_cannot_be_placed_across_file_systems() {
        for kind in ["link", "dangling", "none"] {
            assert_failed_default_keeps_current(kind, "device,place", "error: cannot move ");
        }
    }

    #[test]
    #[serial]
    fn should_keep_a_copied_current_across_file_systems() {
        assert_failed_default_keeps_current("copy", "device", "error: cannot move ");
    }

    #[test]
    #[serial]
    fn should_copy_when_the_link_fails() -> Result<(), Box<dyn std::error::Error>> {
        let sdkman_dir = support::virtual_env(VirtualEnv {
            cli_version: "0.0.1".to_string(),
            native_version: "0.0.1".to_string(),
            candidates: vec![TestCandidate {
                name: "scala",
                versions: vec!["0.0.1", "0.0.2"],
                current_version: "0.0.1",
            }],
            config: None,
        });
        let tmp_dir = sdkman_dir.path().join("tmp");
        support::write_file(
            sdkman_dir.path(),
            Path::new("tmp/0.0.2/bin"),
            "scala",
            "stale".to_string(),
        );
        let scala_dir = sdkman_dir.path().join("candidates").join("scala");
        let current_path = scala_dir.join("current");

        env::set_var("SDKMAN_DIR", sdkman_dir.path());
        support::command(assert_cmd::cargo::cargo_bin!("default"))
            .env("SDKMAN_DEFAULT_FAULT", "link")
            .arg("scala")
            .arg("0.0.2")
            .assert()
            .success()
            .code(0)
            .stdout("")
            .stderr(
                "✓ Set scala 0.0.2 as the default version\n\
                 warning: cannot create a symlink here, so SDKMAN! copied scala 0.0.2 instead\n",
            );

        assert!(fs::symlink_metadata(&current_path)?.is_dir());
        let content = fs::read_to_string(current_path.join("bin").join("scala"))?;
        assert!(content.contains("Running scala 0.0.2"), "{content}");
        assert_eq!(entry_names(&tmp_dir), ["0.0.2"]);
        assert_eq!(entry_names(&scala_dir), ["0.0.1", "0.0.2", "current"]);

        Ok(())
    }
}
