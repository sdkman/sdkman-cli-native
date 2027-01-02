use std::env;
use std::fs;
use std::io;
use std::path::Path;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use fs_extra::copy_items;
use fs_extra::dir::CopyOptions;
use symlink::{remove_symlink_dir, symlink_dir};

use sdkman_cli_native::cli;
use sdkman_cli_native::constants::{CANDIDATES_DIR, CURRENT_DIR, TMP_DIR};
use sdkman_cli_native::helpers::{
    infer_sdkman_dir, install_hint, known_candidates, os_reason, require_candidate,
    require_valid_version, require_version_path,
};
use sdkman_cli_native::ui::{self, CliError};

fn main() -> ExitCode {
    let matches = match cli::default().try_get_matches() {
        Ok(matches) => matches,
        Err(error) => return cli::report_parse_error("default", error),
    };
    let (Some(candidate), Some(version)) = (
        matches.get_one::<String>("candidate"),
        matches.get_one::<String>("version"),
    ) else {
        return ExitCode::from(1);
    };
    match run(candidate, version) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            error.report();
            ExitCode::from(1)
        }
    }
}

fn run(candidate: &str, version: &str) -> Result<(), CliError> {
    let sdkman_dir = infer_sdkman_dir()?;
    ui::init(&sdkman_dir);

    let all_candidates = known_candidates(sdkman_dir.clone())?;
    let candidate = require_candidate(&all_candidates, candidate)?;
    require_valid_version(&candidate, version)?;
    let version_path = require_version_path(
        sdkman_dir.clone(),
        &candidate,
        version,
        install_hint(&candidate, version),
    )?;

    let tmp_dir = sdkman_dir.join(TMP_DIR);
    let current_link_path = sdkman_dir
        .join(CANDIDATES_DIR)
        .join(&candidate)
        .join(CURRENT_DIR);

    let stage_dir = tmp_dir.join(stage_dir_name());
    fs::create_dir_all(&stage_dir).map_err(|error| CliError {
        message: format!(
            "cannot create {}: {}",
            ui::path(&stage_dir),
            os_reason(&error)
        ),
        hints: vec![],
    })?;

    let replaced = replace_current(&version_path, &current_link_path, &stage_dir, version);
    let _ = fs::remove_dir_all(&stage_dir);
    let copied = replaced?;

    ui::success(format!(
        "Set {} as the default version",
        ui::sdk_version(&candidate, version)
    ));
    if copied {
        ui::warning(format!(
            "cannot create a symlink here, so SDKMAN! copied {} instead",
            ui::sdk_version(&candidate, version)
        ));
    }
    Ok(())
}

fn stage_dir_name() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    format!("default-{}-{}", std::process::id(), nanos)
}

fn replace_current(
    version_path: &Path,
    current_link_path: &Path,
    stage_dir: &Path,
    version: &str,
) -> Result<bool, CliError> {
    let staged_path = stage_dir.join(version);
    let copied = injected_fault("link")
        .and_then(|()| symlink_dir(version_path, &staged_path))
        .is_err();
    if copied {
        injected_fault("copy")
            .map_err(|error| os_reason(&error))
            .and_then(|()| {
                copy_items(&[version_path], stage_dir, &CopyOptions::new())
                    .map(|_| ())
                    .map_err(|error| copy_reason(&error))
            })
            .map_err(|reason| CliError {
                message: format!(
                    "cannot copy {} to {}: {}",
                    ui::path(version_path),
                    ui::path(stage_dir),
                    reason
                ),
                hints: vec![],
            })?;
    }

    let aside_path = stage_dir.join(CURRENT_DIR);
    let has_current = fs::symlink_metadata(current_link_path).is_ok();
    if has_current {
        injected_fault("aside")
            .and_then(|()| move_entry(current_link_path, &aside_path))
            .map_err(|error| cannot_move(current_link_path, &aside_path, &error))?;
    }

    if let Err(error) =
        injected_fault("place").and_then(|()| move_entry(&staged_path, current_link_path))
    {
        if has_current {
            let _ = move_entry(&aside_path, current_link_path);
        }
        return Err(cannot_move(&staged_path, current_link_path, &error));
    }
    Ok(copied)
}

fn move_entry(source: &Path, target: &Path) -> io::Result<()> {
    let crossing_error = match injected_fault("device")
        .map_err(|error| io::Error::new(io::ErrorKind::CrossesDevices, error))
        .and_then(|()| fs::rename(source, target))
    {
        Err(error) if error.kind() == io::ErrorKind::CrossesDevices => error,
        renamed => return renamed,
    };
    // Only a link is recreated across file systems; a directory keeps the rename error.
    let link_target = fs::read_link(source).map_err(|_| crossing_error)?;
    symlink_dir(&link_target, target)?;
    remove_symlink_dir(source).or_else(|_| fs::remove_file(source))
}

fn cannot_move(source: &Path, target: &Path, error: &io::Error) -> CliError {
    CliError {
        message: format!(
            "cannot move {} to {}: {}",
            ui::path(source),
            ui::path(target),
            os_reason(error)
        ),
        hints: vec![],
    }
}

fn injected_fault(step: &str) -> io::Result<()> {
    let injected = cfg!(debug_assertions)
        && env::var("SDKMAN_DEFAULT_FAULT")
            .is_ok_and(|faults| faults.split(',').any(|faulty_step| faulty_step == step));
    if injected {
        Err(io::Error::other("injected fault"))
    } else {
        Ok(())
    }
}

fn copy_reason(error: &fs_extra::error::Error) -> String {
    match &error.kind {
        fs_extra::error::ErrorKind::Io(io_error) => os_reason(io_error),
        _ => os_reason(&io::Error::other(error.to_string())),
    }
}
