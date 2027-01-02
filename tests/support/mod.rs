use predicates::str::ends_with;
use std::env;
use std::fs::{self, create_dir_all, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use symlink::symlink_dir;

use tempfile::{Builder, TempDir};

/// The colour variables that a shell may export. They change how the native
/// commands style their output, so no test may inherit them.
const COLOUR_VARIABLES: [&str; 3] = ["CLICOLOR_FORCE", "NO_COLOR", "CLICOLOR"];

/// Prepares a run of a native command with none of the shell's colour
/// variables. A test that checks colour sets the ones it needs on the result.
#[allow(dead_code)]
pub fn command(binary: &Path) -> assert_cmd::Command {
    let mut command = assert_cmd::Command::new(binary);
    for variable in COLOUR_VARIABLES {
        command.env_remove(variable);
    }
    command
}

pub struct TestCandidate {
    pub name: &'static str,
    pub versions: Vec<&'static str>,
    pub current_version: &'static str,
}

#[derive(Default)]
pub struct VirtualEnv {
    pub cli_version: String,
    pub native_version: String,
    pub candidates: Vec<TestCandidate>,
    pub config: Option<String>,
}

pub fn virtual_env(virtual_env: VirtualEnv) -> TempDir {
    let sdkman_dir = prepare_sdkman_dir();
    populate(sdkman_dir.path(), virtual_env);
    sdkman_dir
}

#[allow(dead_code)]
pub fn virtual_env_in_holder(virtual_env: VirtualEnv) -> TempDir {
    let holder = Builder::new()
        .prefix("sdkman-holder-")
        .tempdir()
        .expect("could not prepare the holder directory");
    populate(&holder.path().join(".sdkman"), virtual_env);
    write_file(
        holder.path(),
        Path::new("project/bin"),
        "tool",
        "#!/bin/bash\necho Running tool\n".to_string(),
    );
    holder
}

#[allow(dead_code)]
pub fn holder_with_scala_default() -> TempDir {
    virtual_env_in_holder(VirtualEnv {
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

#[allow(dead_code)]
pub fn assert_rejects_invalid_versions(binary: &Path) {
    let holder = holder_with_scala_default();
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
        command(binary)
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

#[allow(dead_code)]
pub fn assert_rejects_current(binary: &Path) {
    let holder = holder_with_scala_default();
    let sdkman_dir = holder.path().join(".sdkman");
    env::set_var("SDKMAN_DIR", &sdkman_dir);
    let current_link = sdkman_dir.join("candidates").join("scala").join("current");
    let recorded_target = fs::read_link(&current_link).unwrap();

    command(binary)
        .env("NO_COLOR", "1")
        .arg("scala")
        .arg("current")
        .assert()
        .failure()
        .stdout("")
        .stderr(
            "error: scala current is not a valid version\n  hint: run sdk current scala to see the default version\n",
        )
        .code(1);

    assert_eq!(fs::read_link(&current_link).unwrap(), recorded_target);
}

#[allow(dead_code)]
pub fn assert_requires_exact_spelling(binary: &Path, usual_hint: &str) {
    let sdkman_dir = virtual_env(VirtualEnv {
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

    command(binary)
        .env("NO_COLOR", "1")
        .arg("scala")
        .arg("17.0.9-TEM")
        .assert()
        .failure()
        .stdout("")
        .stderr(
            "error: scala 17.0.9-TEM is not installed\n  hint: did you mean scala 17.0.9-tem?\n",
        )
        .code(1);

    command(binary)
        .env("NO_COLOR", "1")
        .arg("scala")
        .arg("CURRENT")
        .assert()
        .failure()
        .stdout("")
        .stderr(format!(
            "error: scala CURRENT is not installed\n  hint: {usual_hint}\n"
        ))
        .code(1);
}

#[allow(dead_code)]
pub fn assert_suggests_first_spelling_in_byte_order(binary: &Path) {
    let sdkman_dir = virtual_env(VirtualEnv {
        cli_version: "0.0.1".to_string(),
        native_version: "0.0.1".to_string(),
        candidates: vec![TestCandidate {
            name: "scala",
            versions: vec!["17.0.9-tem", "17.0.9-Tem"],
            current_version: "17.0.9-tem",
        }],
        config: None,
    });
    env::set_var("SDKMAN_DIR", sdkman_dir.path());

    command(binary)
        .env("NO_COLOR", "1")
        .arg("scala")
        .arg("17.0.9-TEM")
        .assert()
        .failure()
        .stdout("")
        .stderr(ends_with("  hint: did you mean scala 17.0.9-Tem?\n"))
        .code(1);
}

#[allow(dead_code)]
pub fn assert_reports_unknown_sdk_first(binary: &Path) {
    let holder = holder_with_scala_default();
    env::set_var("SDKMAN_DIR", holder.path().join(".sdkman"));

    for version in ["../../x", "current"] {
        command(binary)
            .env("NO_COLOR", "1")
            .arg("zcala")
            .arg(version)
            .assert()
            .failure()
            .stdout("")
            .stderr("error: unknown SDK zcala\n  hint: did you mean scala?\n")
            .code(1);
    }
}

fn populate(sdkman_dir: &Path, virtual_env: VirtualEnv) {
    let var_path = Path::new("var");

    // script version file
    write_file(sdkman_dir, var_path, "version", virtual_env.cli_version);

    // native version file
    write_file(
        sdkman_dir,
        var_path,
        "version_native",
        virtual_env.native_version,
    );

    // Write candidates to the candidates file
    let candidates_str = virtual_env
        .candidates
        .iter()
        .map(|c| c.name)
        .collect::<Vec<&str>>()
        .join(",");

    write_file(sdkman_dir, Path::new("var"), "candidates", candidates_str);

    // Optional etc/config
    if let Some(config) = virtual_env.config {
        write_file(sdkman_dir, Path::new("etc"), "config", config);
    }

    // Process each candidate
    for candidate in &virtual_env.candidates {
        for version in &candidate.versions {
            let location = format!("candidates/{}/{}/bin/", candidate.name, version);
            let content = format!(
                "\
#!/bin/bash
echo Running {} {}
",
                candidate.name, version
            );
            write_file(sdkman_dir, Path::new(&location), candidate.name, content);
        }

        let version_location = PathBuf::from(format!(
            "candidates/{}/{}",
            candidate.name, candidate.current_version
        ));
        let current_link_location = PathBuf::from(format!("candidates/{}/current", candidate.name));
        let absolute_version = sdkman_dir.join(version_location.as_path());
        let absolute_current_link = sdkman_dir.join(current_link_location.as_path());
        symlink_dir(absolute_version, absolute_current_link)
            .expect("cannot create current symlink");
    }
}

pub fn prepare_sdkman_dir() -> TempDir {
    Builder::new()
        .prefix(".sdkman-")
        .tempdir()
        .expect("could not prepare SDKMAN_DIR")
}

pub fn write_file(
    temp_dir: &Path,
    relative_path: &Path,
    file_name: &str,
    content: String,
) -> PathBuf {
    let absolute_path = temp_dir.join(relative_path);
    create_dir_all(&absolute_path).expect("could not create nested dirs");

    let file_path = absolute_path.join(file_name);
    let mut file = File::create(&file_path).expect("could not create file");
    write!(file, "{content}").expect("could not write to file");

    file_path
}
