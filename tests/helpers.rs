#[cfg(test)]
use crate::support::TestCandidate;
use sdkman_cli_native::helpers::{
    closest_candidate, install_hint, installed_versions, is_single_name, is_windows_single_name,
    known_candidates, require_candidate, require_valid_version, require_version_path,
};
use serial_test::serial;
use std::fs;
use support::{prepare_sdkman_dir, VirtualEnv};
use symlink::symlink_dir;

mod support;

#[test]
#[serial]
fn should_fail_if_candidate_is_unknown() -> Result<(), Box<dyn std::error::Error>> {
    let env = VirtualEnv {
        cli_version: "0.0.1".to_string(),
        native_version: "0.0.1".to_string(),
        candidates: vec![
            TestCandidate {
                name: "java",
                versions: vec!["0.0.1"],
                current_version: "0.0.1",
            },
            TestCandidate {
                name: "scala",
                versions: vec!["0.0.1"],
                current_version: "0.0.1",
            },
        ],
        config: None,
    };

    let sdkman_dir = support::virtual_env(env);
    let candidates = known_candidates(sdkman_dir.path().to_path_buf())
        .expect("the candidates file should be readable");

    let error = require_candidate(&candidates, "jav").expect_err("jav is not a known SDK");
    assert!(
        error.message.contains("unknown SDK"),
        "message was: {}",
        error.message
    );
    assert_eq!(error.hints.len(), 1, "hints were: {:?}", error.hints);
    assert!(
        error.hints[0].contains("did you mean") && error.hints[0].contains("java"),
        "hint was: {}",
        error.hints[0]
    );

    Ok(())
}

#[test]
#[serial]
fn should_fail_if_candidate_file_is_missing() {
    let sdkman_dir = prepare_sdkman_dir();
    let error = known_candidates(sdkman_dir.path().to_path_buf())
        .expect_err("a missing file must be an error");
    assert!(
        error.message.contains("cannot read"),
        "message was: {}",
        error.message
    );
    assert!(error.message.contains("var/candidates"));
}

#[test]
fn should_suggest_java_for_jav() {
    let all_candidates = vec![
        "java".to_string(),
        "kotlin".to_string(),
        "scala".to_string(),
    ];
    assert_eq!(
        closest_candidate(&all_candidates, "jav"),
        Some("java".to_string())
    );
}

#[test]
fn should_point_to_sdk_list_for_xyz() {
    let all_candidates = vec![
        "java".to_string(),
        "kotlin".to_string(),
        "scala".to_string(),
    ];
    assert_eq!(closest_candidate(&all_candidates, "xyz"), None);
}

const INVALID_SINGLE_NAMES: [&str; 10] = [
    "",
    ".",
    "..",
    "/",
    "a/",
    "/a",
    "a/b",
    "../x",
    "../../../project",
    "/etc",
];

const VALID_SINGLE_NAMES: [&str; 6] = [
    "17.0.9-tem",
    "21.0.1+12-open",
    "my-jdk",
    "my jdk",
    "a.b",
    "..a",
];

#[test]
fn should_accept_only_single_names() {
    for name in INVALID_SINGLE_NAMES {
        assert!(!is_single_name(name), "{name:?} must be rejected");
    }
    for name in VALID_SINGLE_NAMES {
        assert!(is_single_name(name), "{name:?} must be accepted");
    }
}

#[test]
fn should_accept_backslash_and_colon_in_single_names() {
    for name in ["a\\b", "a:b", "a.."] {
        assert!(is_single_name(name), "{name:?} must be accepted");
    }
}

#[test]
fn should_reject_windows_path_forms() {
    let invalid = [
        "a\\b",
        "..\\x",
        "C:\\x",
        "C:x",
        "\\\\server\\share",
        "a:b",
        "x.",
        "x ",
        ".. ",
        "...",
        "a..",
    ];
    for name in invalid {
        assert!(!is_windows_single_name(name), "{name:?} must be rejected");
    }
}

#[test]
fn should_build_the_invalid_version_error() {
    let error =
        require_valid_version("java", "../../x").expect_err("../../x is not a valid version");
    assert!(
        error.message.contains("java ../../x"),
        "message was: {}",
        error.message
    );
    assert!(
        error.message.contains(" is not a valid version"),
        "message was: {}",
        error.message
    );
    assert_eq!(error.hints.len(), 1, "hints were: {:?}", error.hints);
    assert!(
        error.hints[0].contains("sdk list java"),
        "hint was: {}",
        error.hints[0]
    );
    assert!(require_valid_version("java", "17.0.9-tem").is_ok());
}

#[test]
fn should_reject_current_as_a_version() {
    let error =
        require_valid_version("java", "current").expect_err("current is not a valid version");
    assert!(
        error.message.contains("java current"),
        "message was: {}",
        error.message
    );
    assert!(
        error.message.contains(" is not a valid version"),
        "message was: {}",
        error.message
    );
    assert_eq!(error.hints.len(), 1, "hints were: {:?}", error.hints);
    assert!(
        error.hints[0].contains("sdk current java"),
        "hint was: {}",
        error.hints[0]
    );
    assert!(
        error.hints[0].contains(" to see the default version"),
        "hint was: {}",
        error.hints[0]
    );
    assert!(require_valid_version("java", "Current").is_ok());
    assert!(require_valid_version("java", "CURRENT").is_ok());
}

#[test]
fn should_list_installed_versions_in_byte_order() {
    let sdkman_dir = support::virtual_env(VirtualEnv {
        cli_version: "0.0.1".to_string(),
        native_version: "0.0.1".to_string(),
        candidates: vec![TestCandidate {
            name: "scala",
            versions: vec!["0.0.2", "0.0.1"],
            current_version: "0.0.1",
        }],
        config: None,
    });
    let scala_dir = sdkman_dir.path().join("candidates").join("scala");
    fs::write(scala_dir.join("notes.txt"), "").unwrap();
    symlink_dir(scala_dir.join("0.0.1"), scala_dir.join("my-jdk")).unwrap();
    fs::create_dir(scala_dir.join("Zulu")).unwrap();

    assert_eq!(
        installed_versions(&scala_dir),
        vec![
            "0.0.1".to_string(),
            "0.0.2".to_string(),
            "Zulu".to_string(),
            "my-jdk".to_string()
        ]
    );
}

#[test]
fn should_report_no_version_for_an_sdk_without_a_folder() {
    let sdkman_dir = prepare_sdkman_dir();
    let scala_dir = sdkman_dir.path().join("candidates").join("scala");
    assert!(!scala_dir.exists());

    assert!(installed_versions(&scala_dir).is_empty());

    let usual_hint = install_hint("scala", "0.0.1");
    let error = require_version_path(
        sdkman_dir.path().to_path_buf(),
        "scala",
        "0.0.1",
        usual_hint.clone(),
    )
    .expect_err("0.0.1 is not installed");
    assert!(
        error.message.contains("scala 0.0.1"),
        "message was: {}",
        error.message
    );
    assert!(
        error.message.contains(" is not installed"),
        "message was: {}",
        error.message
    );
    assert_eq!(error.hints, vec![usual_hint]);
}

#[test]
fn should_suggest_the_spelling_in_another_case() {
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
    let base_dir = sdkman_dir.path().to_path_buf();

    let error = require_version_path(
        base_dir.clone(),
        "scala",
        "17.0.9-TEM",
        install_hint("scala", "17.0.9-TEM"),
    )
    .expect_err("17.0.9-TEM is not installed");
    assert_eq!(error.hints.len(), 1, "hints were: {:?}", error.hints);
    assert!(
        error.hints[0].contains("did you mean") && error.hints[0].contains("scala 17.0.9-tem"),
        "hint was: {}",
        error.hints[0]
    );

    let usual_hint = install_hint("scala", "0.0.9");
    let error = require_version_path(base_dir, "scala", "0.0.9", usual_hint.clone())
        .expect_err("0.0.9 is not installed");
    assert_eq!(error.hints, vec![usual_hint]);
}

#[test]
fn should_keep_the_core_rule_on_windows() {
    for name in INVALID_SINGLE_NAMES {
        assert!(!is_windows_single_name(name), "{name:?} must be rejected");
    }
    for name in VALID_SINGLE_NAMES {
        assert!(is_windows_single_name(name), "{name:?} must be accepted");
    }
}

#[test]
fn should_place_the_project_beside_the_sdkman_directory() {
    let holder = support::holder_with_scala_default();

    let project_bin = holder
        .path()
        .join(".sdkman/candidates/scala/../../../project/bin");
    assert!(project_bin.is_dir(), "{project_bin:?} must be a directory");
}
