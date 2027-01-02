use predicates::prelude::PredicateBooleanExt;
use predicates::str::contains;
use serial_test::serial;
use std::env;
use support::{TestCandidate, VirtualEnv};

mod support;

#[test]
#[serial]
fn should_successfully_display_current_candidate_home() -> Result<(), Box<dyn std::error::Error>> {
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
    let expected_output = format!("{}/candidates/scala/0.0.1\n", dir_string.replace('\\', "/"));
    support::command(assert_cmd::cargo::cargo_bin!("home"))
        .arg("scala")
        .arg("0.0.1")
        .assert()
        .success()
        .stdout(expected_output)
        .stderr("")
        .code(0);

    Ok(())
}

#[test]
#[serial]
fn should_fail_if_candidate_home_is_not_found() -> Result<(), Box<dyn std::error::Error>> {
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
    support::command(assert_cmd::cargo::cargo_bin!("home"))
        .arg("scala")
        .arg("0.0.2")
        .assert()
        .failure()
        .stderr(contains("error: scala 0.0.2 is not installed"))
        .stderr(contains("hint: run sdk install scala 0.0.2"))
        .code(1);
    Ok(())
}

fn scala_env(config: Option<String>) -> tempfile::TempDir {
    support::virtual_env(VirtualEnv {
        cli_version: "0.0.1".to_string(),
        native_version: "0.0.1".to_string(),
        candidates: vec![TestCandidate {
            name: "scala",
            versions: vec!["0.0.1"],
            current_version: "0.0.1",
        }],
        config,
    })
}

#[test]
#[serial]
fn should_style_error_line_under_clicolor_force() {
    let sdkman_dir = scala_env(None);
    env::set_var("SDKMAN_DIR", sdkman_dir.path().to_str().unwrap());

    support::command(assert_cmd::cargo::cargo_bin!("home"))
        .env("CLICOLOR_FORCE", "1")
        .arg("scala")
        .arg("0.0.2")
        .assert()
        .failure()
        .stderr(contains("\u{1b}["))
        .stderr(contains("is not installed"))
        .code(1);
}

#[test]
#[serial]
fn should_keep_value_plain_under_clicolor_force() {
    let sdkman_dir = scala_env(None);
    let dir_string = sdkman_dir.path().to_str().unwrap();
    env::set_var("SDKMAN_DIR", dir_string);

    let expected_output = format!("{}/candidates/scala/0.0.1\n", dir_string.replace('\\', "/"));
    support::command(assert_cmd::cargo::cargo_bin!("home"))
        .env("CLICOLOR_FORCE", "1")
        .arg("scala")
        .arg("0.0.1")
        .assert()
        .success()
        .stdout(expected_output)
        .stderr("")
        .code(0);
}

#[test]
#[serial]
fn should_keep_output_plain_under_no_color() {
    let sdkman_dir = scala_env(None);
    env::set_var("SDKMAN_DIR", sdkman_dir.path().to_str().unwrap());

    support::command(assert_cmd::cargo::cargo_bin!("home"))
        .env("NO_COLOR", "1")
        .env("CLICOLOR_FORCE", "0")
        .arg("scala")
        .arg("0.0.2")
        .assert()
        .failure()
        .stderr("error: scala 0.0.2 is not installed\n  hint: run sdk install scala 0.0.2\n")
        .stderr(contains("\u{1b}").not())
        .code(1);
}

#[test]
#[serial]
fn should_keep_output_plain_when_config_disables_colour() {
    let sdkman_dir = scala_env(Some("sdkman_colour_enable=false\n".to_string()));
    env::set_var("SDKMAN_DIR", sdkman_dir.path().to_str().unwrap());

    support::command(assert_cmd::cargo::cargo_bin!("home"))
        .arg("scala")
        .arg("0.0.2")
        .assert()
        .failure()
        .stderr("error: scala 0.0.2 is not installed\n  hint: run sdk install scala 0.0.2\n")
        .stderr(contains("\u{1b}").not())
        .code(1);
}

#[test]
#[serial]
fn should_reject_a_version_that_is_not_a_single_name() {
    support::assert_rejects_invalid_versions(assert_cmd::cargo::cargo_bin!("home"));
}

#[test]
#[serial]
fn should_reject_current_as_a_version() {
    support::assert_rejects_current(assert_cmd::cargo::cargo_bin!("home"));
}

#[test]
#[serial]
fn should_require_the_exact_spelling() {
    support::assert_requires_exact_spelling(
        assert_cmd::cargo::cargo_bin!("home"),
        "run sdk install scala CURRENT",
    );
}

#[test]
#[serial]
#[cfg(target_os = "linux")]
fn should_suggest_the_first_spelling_in_byte_order() {
    support::assert_suggests_first_spelling_in_byte_order(assert_cmd::cargo::cargo_bin!("home"));
}

#[test]
#[serial]
fn should_style_the_suggested_spelling() {
    let sdkman_dir = support::virtual_env(VirtualEnv {
        cli_version: "0.0.1".to_string(),
        native_version: "0.0.1".to_string(),
        candidates: vec![TestCandidate {
            name: "scala",
            versions: vec!["17.0.9-tem"],
            current_version: "17.0.9-tem",
        }],
        config: None,
    });
    env::set_var("SDKMAN_DIR", sdkman_dir.path());

    support::command(assert_cmd::cargo::cargo_bin!("home"))
        .env("CLICOLOR_FORCE", "1")
        .arg("scala")
        .arg("17.0.9-TEM")
        .assert()
        .failure()
        .stdout("")
        .stderr(contains("did you mean \u{1b}[1mscala 17.0.9-tem\u{1b}[0m?"))
        .code(1);
}

#[test]
#[serial]
fn should_style_the_invalid_version_error() {
    let holder = support::holder_with_scala_default();
    env::set_var("SDKMAN_DIR", holder.path().join(".sdkman"));

    support::command(assert_cmd::cargo::cargo_bin!("home"))
        .env("CLICOLOR_FORCE", "1")
        .arg("scala")
        .arg("../x")
        .assert()
        .failure()
        .stdout("")
        .stderr(contains(
            "\u{1b}[1mscala ../x\u{1b}[0m is not a valid version",
        ))
        .stderr(contains(
            "\u{1b}[36msdk list scala\u{1b}[0m to see installed versions",
        ))
        .code(1);
}

#[test]
#[serial]
fn should_style_the_current_version_error() {
    let holder = support::holder_with_scala_default();
    env::set_var("SDKMAN_DIR", holder.path().join(".sdkman"));

    support::command(assert_cmd::cargo::cargo_bin!("home"))
        .env("CLICOLOR_FORCE", "1")
        .arg("scala")
        .arg("current")
        .assert()
        .failure()
        .stdout("")
        .stderr(contains(
            "\u{1b}[1mscala current\u{1b}[0m is not a valid version",
        ))
        .stderr(contains(
            "\u{1b}[36msdk current scala\u{1b}[0m to see the default version",
        ))
        .code(1);
}

#[test]
#[serial]
fn should_report_an_unknown_sdk_before_an_invalid_version() {
    support::assert_reports_unknown_sdk_first(assert_cmd::cargo::cargo_bin!("home"));
}

#[test]
#[serial]
#[cfg(not(windows))]
fn should_treat_backslash_and_colon_as_plain_characters() {
    let sdkman_dir = scala_env(None);
    env::set_var("SDKMAN_DIR", sdkman_dir.path().to_str().unwrap());

    for version in ["a\\b", "a:b", "a.."] {
        support::command(assert_cmd::cargo::cargo_bin!("home"))
            .env("NO_COLOR", "1")
            .env("CLICOLOR_FORCE", "0")
            .arg("scala")
            .arg(version)
            .assert()
            .failure()
            .stdout("")
            .stderr(format!(
                "error: scala {version} is not installed\n  hint: run sdk install scala {version}\n"
            ))
            .stderr(contains("\u{1b}").not())
            .code(1);
    }
}

#[test]
#[serial]
fn should_print_the_home_of_a_plus_version() {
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
    let dir_string = sdkman_dir.path().to_str().unwrap();
    env::set_var("SDKMAN_DIR", dir_string);

    let expected_output = format!(
        "{}/candidates/scala/21.0.1+12-open\n",
        dir_string.replace('\\', "/")
    );
    support::command(assert_cmd::cargo::cargo_bin!("home"))
        .arg("scala")
        .arg("21.0.1+12-open")
        .assert()
        .success()
        .stdout(expected_output)
        .stderr("")
        .code(0);
}

#[test]
#[serial]
fn should_print_the_home_of_a_local_version() {
    let holder = support::holder_with_scala_default();
    let sdkman_dir = holder.path().join(".sdkman");
    symlink::symlink_dir(
        holder.path().join("project"),
        sdkman_dir.join("candidates").join("scala").join("my-jdk"),
    )
    .unwrap();
    let dir_string = sdkman_dir.to_str().unwrap();
    env::set_var("SDKMAN_DIR", dir_string);

    let expected_output = format!(
        "{}/candidates/scala/my-jdk\n",
        dir_string.replace('\\', "/")
    );
    support::command(assert_cmd::cargo::cargo_bin!("home"))
        .arg("scala")
        .arg("my-jdk")
        .assert()
        .success()
        .stdout(expected_output)
        .stderr("")
        .code(0);
}
