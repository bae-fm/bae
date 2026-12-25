//! The Windows installer of an update. bae starts it as bae quits and names it in the attempt's
//! record. While it runs, a launch hands over to the package folder's updater, which opens bae once
//! the installer has ended.

#[cfg(test)]
mod tests;

use std::{
    ffi::OsString,
    fs, io,
    os::windows::io::{AsHandle, AsRawHandle, BorrowedHandle, FromRawHandle, OwnedHandle},
    path::{Path, PathBuf},
};

use bae_gpui_bae_kit::device_preferences::{read_json_file, replace_json_file};
use serde::{Deserialize, Serialize};
use velopack::process::{kill_process, run_process, SafeProcessHandle};
use windows_sys::Win32::{
    Foundation::{
        ERROR_ACCESS_DENIED, ERROR_INVALID_PARAMETER, FILETIME, WAIT_OBJECT_0, WAIT_TIMEOUT,
    },
    System::Threading::{
        GetProcessTimes, OpenProcess, WaitForSingleObject, PROCESS_QUERY_LIMITED_INFORMATION,
        PROCESS_SYNCHRONIZE,
    },
};

use super::{
    installation::Installation,
    reopen_arguments,
    stage::{Attempt, ATTEMPT},
    UpdateError,
};
use crate::{diagnostics, instance::OpenRequest};

/// The updater's file in a package folder.
pub(super) const UPDATER: &str = "Update.exe";

/// The installer that bae started, as the attempt's record names it.
#[derive(Clone, Deserialize, Serialize)]
pub(super) struct Installer {
    process_id: u32,
    /// When Windows started the process, which tells it from a later process with the same id.
    started: u64,
    /// The package folder that the installer installs from, whose updater opens bae afterwards.
    packages: PathBuf,
}

impl Installer {
    fn of(process_id: u32, process: BorrowedHandle<'_>, packages: PathBuf) -> io::Result<Self> {
        Ok(Self { process_id, started: start_time(process)?, packages })
    }

    /// Whether the process that the record names still runs.
    fn runs(&self) -> io::Result<bool> {
        let access = PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE;
        let process = unsafe { OpenProcess(access, 0, self.process_id) };
        if process.is_null() {
            let error = io::Error::last_os_error();
            // No process has the id, or a process of another account has it now.
            return match error.raw_os_error().map(|code| code as u32) {
                Some(ERROR_INVALID_PARAMETER | ERROR_ACCESS_DENIED) => Ok(false),
                _ => Err(error),
            };
        }
        let process = unsafe { OwnedHandle::from_raw_handle(process) };
        if start_time(process.as_handle())? != self.started {
            return Ok(false);
        }
        // An ended process opens while another program has a handle to it, so ask whether it ended.
        match unsafe { WaitForSingleObject(process.as_raw_handle(), 0) } {
            WAIT_TIMEOUT => Ok(true),
            WAIT_OBJECT_0 => Ok(false),
            _ => Err(io::Error::last_os_error()),
        }
    }
}

/// When Windows started `process`, in its 100 ns intervals.
fn start_time(process: BorrowedHandle<'_>) -> io::Result<u64> {
    let unset = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    let (mut created, mut exited, mut kernel, mut user) = (unset, unset, unset, unset);
    let read = unsafe {
        GetProcessTimes(process.as_raw_handle(), &mut created, &mut exited, &mut kernel, &mut user)
    };
    if read == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(u64::from(created.dwHighDateTime) << 32 | u64::from(created.dwLowDateTime))
}

/// Start the installed updater on the package `package` of the folder `packages`, and name it in
/// the attempt's record. The installer waits for bae's exit, so the record names it before the
/// install.
pub(super) fn start(
    installation: &Installation,
    packages: &Path,
    package: &str,
    restart: bool,
) -> Result<(), UpdateError> {
    // The arguments of Velopack's `unsafe_apply_updates`, which starts this installer and drops
    // its process id.
    let locator = &installation.locator;
    let mut arguments: Vec<OsString> = vec![
        "apply".into(),
        "--package".into(),
        packages.join(package).into(),
        "--waitPid".into(),
        std::process::id().to_string().into(),
        "--silent".into(),
    ];
    if !restart {
        arguments.push("--norestart".into());
    }
    arguments.extend([
        "--root".into(),
        locator.RootAppDir.clone().into(),
        "--packageDir".into(),
        packages.into(),
    ]);
    let updater = &locator.UpdateExePath;
    let process = run_process(updater, arguments, updater.parent(), false, None)
        .map_err(|error| UpdateError::Spawn(error.into()))?;
    record_installer(&installation.storage.join(ATTEMPT), &process, packages.to_owned())
}

/// Name the installer that bae started in the attempt's record at `path`. End the installer when
/// bae can't, so that no install runs that a later launch would not know of.
fn record_installer(
    path: &Path,
    process: &SafeProcessHandle,
    packages: PathBuf,
) -> Result<(), UpdateError> {
    write_installer(path, process, packages).inspect_err(|_| {
        if let Err(error) = kill_process(process) {
            diagnostics::log_failure("End the update installer", &error);
        }
    })
}

fn write_installer(
    path: &Path,
    process: &SafeProcessHandle,
    packages: PathBuf,
) -> Result<(), UpdateError> {
    let mut attempt: Attempt = read_json_file("the attempted update", path)?.ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, "The attempted update has no record")
    })?;
    // The handle stays open for as long as `process` does.
    let handle = unsafe { BorrowedHandle::borrow_raw(process.handle().0) };
    attempt.installer = Some(Installer::of(process.pid(), handle, packages)?);
    Ok(replace_json_file(path, &attempt)?)
}

/// Hand a launch that the person makes while an install runs to the package folder's updater, which
/// opens bae with what the launch named once the installer has ended. Says whether the updater
/// started, after which this launch ends.
pub(super) fn hand_over(
    installation: &Installation,
    restarted: bool,
    request: &OpenRequest,
    start: impl FnOnce(&Path, Vec<OsString>) -> io::Result<()>,
) -> bool {
    // The installer opened this bae as its last step.
    if restarted {
        return false;
    }
    let Some(installer) = running(&installation.storage.join(ATTEMPT)) else { return false };
    let mut arguments: Vec<OsString> = vec![
        "start".into(),
        "--waitPid".into(),
        installer.process_id.to_string().into(),
        "--silent".into(),
        "--root".into(),
        installation.locator.RootAppDir.clone().into(),
        "--packageDir".into(),
        installer.packages.clone().into(),
    ];
    let named = reopen_arguments(request);
    if !named.is_empty() {
        arguments.push("--".into());
        arguments.extend(named);
    }
    match start(&installer.packages.join(UPDATER), arguments) {
        Ok(()) => {
            tracing::info!("An update installs, so bae opens once it has ended");
            true
        }
        Err(error) => {
            diagnostics::log_failure("Start the updater that opens bae", &error);
            false
        }
    }
}

/// The installer that the attempt's record names, while it runs.
fn running(record: &Path) -> Option<Installer> {
    let installer = match read_json_file::<Attempt>("the attempted update", record) {
        Ok(record) => record?.installer?,
        // The launch's update check reports and deletes a record that does not parse.
        Err(error) => {
            diagnostics::log_failure("Read the attempted update", &error);
            return None;
        }
    };
    match installer.runs() {
        Ok(runs) => runs.then_some(installer),
        Err(error) => {
            diagnostics::log_failure("Find the update installer", &error);
            None
        }
    }
}

/// Start the updater with its window shown, which gives it the right to come to the front. It runs
/// from its own folder, since a program that works in the app's folder blocks the install.
pub(super) fn start_updater(updater: &Path, arguments: Vec<OsString>) -> io::Result<()> {
    run_process(updater, arguments, updater.parent(), true, None).map(drop)
}

/// Delete the updater of a package folder, and say whether the folder is free to delete. Windows
/// refuses while the updater runs, as the one that opens bae after an install still does then.
#[expect(clippy::disallowed_methods, reason = "update packages are outside the music library")]
pub(super) fn delete_updater(packages: &Path) -> io::Result<bool> {
    match fs::remove_file(packages.join(UPDATER)) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => Ok(false),
        Err(error) => Err(error),
    }
}
