#![cfg(unix)]

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

use tempfile::TempDir;

const MANIFEST: &str = "[package]
name = \"sdkman-cli-native\"
version = \"0.0.0\"
edition = \"2021\"

[dependencies]
clap = { version = \"0.0.0\" }

[dependencies.strsim]
version = \"0.0.0\"
";

const LOCK: &str = "version = 4

[[package]]
name = \"clap\"
version = \"0.0.0\"

[[package]]
name = \"sdkman-cli-native\"
version = \"0.0.0\"
dependencies = [
 \"clap\",
]

[[package]]
name = \"strsim\"
version = \"0.0.0\"
";

struct Checkout {
    dir: TempDir,
}

impl Checkout {
    fn new(manifest: &str, lock: &str) -> Self {
        let checkout = Checkout {
            dir: TempDir::new().expect("create a temporary directory"),
        };
        fs::create_dir(checkout.path("bin")).expect("create bin");
        fs::copy(script(), checkout.path("bin/set-version.sh")).expect("copy the script");
        fs::write(checkout.path("Cargo.toml"), manifest).expect("write Cargo.toml");
        fs::write(checkout.path("Cargo.lock"), lock).expect("write Cargo.lock");
        checkout
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.dir.path().join(relative)
    }

    fn read(&self, relative: &str) -> String {
        fs::read_to_string(self.path(relative)).expect("read a file")
    }

    fn set_version(&self, args: &[&str]) -> Output {
        Command::new("bash")
            .arg(self.path("bin/set-version.sh"))
            .args(args)
            .current_dir(self.dir.path())
            .output()
            .expect("run bin/set-version.sh")
    }

    fn leftovers(&self) -> Vec<String> {
        fs::read_dir(self.dir.path())
            .expect("list the checkout")
            .map(|entry| entry.expect("read an entry").file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .filter(|name| name.ends_with(".tmp"))
            .collect()
    }
}

fn script() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("bin/set-version.sh")
}

fn assert_succeeds(output: &Output) {
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    assert_eq!(output.status.code(), Some(0));
}

fn assert_fails_saying(output: &Output, fragment: &str) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains(fragment),
        "stderr should contain {fragment:?}, got {stderr:?}"
    );
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn should_write_the_version_into_the_package_and_its_lock_entry_only() {
    let checkout = Checkout::new(MANIFEST, LOCK);

    assert_succeeds(&checkout.set_version(&["9.9.9"]));

    assert_eq!(
        checkout.read("Cargo.toml"),
        MANIFEST.replacen("version = \"0.0.0\"", "version = \"9.9.9\"", 1)
    );
    assert_eq!(
        checkout.read("Cargo.lock"),
        LOCK.replace(
            "name = \"sdkman-cli-native\"\nversion = \"0.0.0\"",
            "name = \"sdkman-cli-native\"\nversion = \"9.9.9\""
        )
    );
    assert_eq!(checkout.leftovers(), Vec::<String>::new());
}

#[test]
fn should_restore_both_files_byte_for_byte_when_the_old_version_is_set_again() {
    let checkout = Checkout::new(MANIFEST, LOCK);

    assert_succeeds(&checkout.set_version(&["9.9.9"]));
    assert_succeeds(&checkout.set_version(&["0.0.0"]));

    assert_eq!(checkout.read("Cargo.toml"), MANIFEST);
    assert_eq!(checkout.read("Cargo.lock"), LOCK);
}

#[test]
fn should_keep_the_carriage_returns_of_a_windows_checkout() {
    let manifest = MANIFEST.replace('\n', "\r\n");
    let lock = LOCK.replace('\n', "\r\n");
    let checkout = Checkout::new(&manifest, &lock);

    assert_succeeds(&checkout.set_version(&["1.2.3"]));

    assert_eq!(
        checkout.read("Cargo.toml"),
        manifest.replacen("version = \"0.0.0\"", "version = \"1.2.3\"", 1)
    );
    assert_eq!(
        checkout.read("Cargo.lock"),
        lock.replace(
            "name = \"sdkman-cli-native\"\r\nversion = \"0.0.0\"",
            "name = \"sdkman-cli-native\"\r\nversion = \"1.2.3\""
        )
    );
}

#[test]
fn should_refuse_anything_but_one_bare_version() {
    let rejected: [&[&str]; 9] = [
        &[],
        &[""],
        &["1.2"],
        &["v1.2.3"],
        &["1.2.3-rc1"],
        &["01.2.3"],
        &["1.2.3.4"],
        &["1.2.3", "1.2.4"],
        &["1.2.3\n"],
    ];

    for args in rejected {
        let checkout = Checkout::new(MANIFEST, LOCK);

        assert_fails_saying(&checkout.set_version(args), "usage: set-version.sh X.Y.Z");

        assert_eq!(checkout.read("Cargo.toml"), MANIFEST, "args {args:?}");
        assert_eq!(checkout.read("Cargo.lock"), LOCK, "args {args:?}");
    }
}

#[test]
fn should_leave_both_files_untouched_when_the_lock_has_no_entry() {
    let lock = LOCK.replace("sdkman-cli-native", "another-package");
    let checkout = Checkout::new(MANIFEST, &lock);

    assert_fails_saying(
        &checkout.set_version(&["9.9.9"]),
        "no sdkman-cli-native version in Cargo.lock",
    );

    assert_eq!(checkout.read("Cargo.toml"), MANIFEST);
    assert_eq!(checkout.read("Cargo.lock"), lock);
    assert_eq!(checkout.leftovers(), Vec::<String>::new());
}

#[test]
fn should_fail_when_the_manifest_has_no_package_version() {
    let manifest = MANIFEST.replacen("version = \"0.0.0\"\n", "", 1);
    let checkout = Checkout::new(&manifest, LOCK);

    assert_fails_saying(
        &checkout.set_version(&["9.9.9"]),
        "no [package] version in Cargo.toml",
    );

    assert_eq!(checkout.read("Cargo.lock"), LOCK);
}
