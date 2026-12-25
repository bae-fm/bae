#[cfg(target_os = "linux")]
use std::ffi::OsString;
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

use bae_gpui_bae_kit::{
    device_preferences::{read_json_file, replace_json_file},
    diagnostics::report_bug,
    CauseChain,
};
use semver::Version;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tempfile::TempDir;
use velopack::{bundle, sources::FileSource, UpdateCheck, UpdateManager, UpdateOptions};

#[cfg(windows)]
use super::installer;
use super::{
    installation::{check_manifest, Installation},
    installer_lock::lock_package,
    release::{
        asset_named, assets_by_name, newest_release, VerifiedFeed, MAX_FEED_BYTES,
        MAX_PACKAGE_BYTES, SIGNATURE_BYTES,
    },
    transport::{check_cancelled, download_chunk, read_asset, ReleaseSource},
    UpdateError,
};
use crate::diagnostics;

pub(super) const ATTEMPT: &str = "attempt.json";

#[derive(Clone, Deserialize, Serialize)]
pub(super) struct Attempt {
    pub(super) tag: String,
    pub(super) feed: String,
    pub(super) signature: String,
    /// Whether bae started an install of this version before the one that wrote this record.
    pub(super) tried_before: bool,
    pub(super) dismissed: bool,
    /// The AppImage that the install replaces, as it was when bae started the installer.
    #[cfg(target_os = "linux")]
    replaced: AppImageStamp,
    /// The installer that bae started; none before it has started.
    #[cfg(windows)]
    pub(super) installer: Option<installer::Installer>,
}

/// What differs between an AppImage's file and the file that an installer replaces it with.
#[cfg(target_os = "linux")]
#[derive(Clone, Copy, Deserialize, PartialEq, Serialize)]
struct AppImageStamp {
    modified: std::time::SystemTime,
    length: u64,
}

#[cfg(target_os = "linux")]
impl AppImageStamp {
    #[expect(clippy::disallowed_methods, reason = "the AppImage is outside the music library")]
    fn read(image: &Path) -> io::Result<Self> {
        let metadata = fs::metadata(image)?;
        Ok(Self { modified: metadata.modified()?, length: metadata.len() })
    }
}

/// What the launch finds of an install of a newer version than the one that runs.
pub(super) enum PreviousAttempt {
    /// An installer has this version's package, or has replaced the AppImage that this launch
    /// runs from. The launch leaves that install alone.
    Installing(Version),
    /// The first install of this version, which the next quit tries again.
    Retry(Version),
    /// A later install, which the person hears of.
    Failed(FailedAttempt),
}

pub(super) struct FailedAttempt {
    version: Version,
    record: Attempt,
    path: PathBuf,
}

impl FailedAttempt {
    pub(super) fn version(&self) -> &Version {
        &self.version
    }

    pub(super) fn visible(&self) -> bool {
        !self.record.dismissed
    }

    pub(super) fn dismiss(&mut self) -> Result<(), UpdateError> {
        if !self.record.dismissed {
            let mut dismissed = Attempt { dismissed: true, ..self.record.clone() };
            replace_json_file(&self.path, &dismissed)?;
            std::mem::swap(&mut self.record, &mut dismissed);
        }
        Ok(())
    }
}

/// The record of the last install that bae started. bae alone writes the file, so one that does
/// not parse is a bug: bae reports it, deletes the file and has no record.
#[expect(clippy::disallowed_methods, reason = "update records are outside the music library")]
fn read_attempt(path: &Path, reporter: &diagnostics::Reporter) -> io::Result<Option<Attempt>> {
    match read_json_file("the attempted update", path) {
        Err(error) if error.kind() == io::ErrorKind::InvalidData => {
            report_bug(
                reporter,
                "Read the attempted update",
                CauseChain(&error),
                "The record of the attempted update could not be parsed",
            );
            fs::remove_file(path)?;
            Ok(None)
        }
        record => record,
    }
}

/// Find how the last install that bae started stands, if it left a newer version than the one
/// that runs. For one that did not happen, delete its package, so that a check which downloads
/// that version again leaves one copy of it.
#[expect(clippy::disallowed_methods, reason = "update packages are outside the music library")]
pub(super) fn previous_attempt(
    installation: &Installation,
    reporter: &diagnostics::Reporter,
) -> Result<Option<PreviousAttempt>, UpdateError> {
    let path = installation.storage.join(ATTEMPT);
    let Some(record) = read_attempt(&path, reporter)? else { return Ok(None) };
    let version = installation.distribution.version(&record.tag)?;
    if version <= installation.version {
        fs::remove_file(path)?;
        return Ok(None);
    }
    let mut signature = [0; SIGNATURE_BYTES as usize];
    hex::decode_to_slice(&record.signature, &mut signature).map_err(|error| {
        UpdateError::Package(format!("Invalid attempted update signature. {error}"))
    })?;
    VerifiedFeed::read(
        installation.distribution,
        &installation.key,
        &record.tag,
        &installation.version,
        record.feed.as_bytes(),
        &signature,
    )?;
    // Take the locks before reading the AppImage. In the other order, an installer that finishes
    // between the two steps counts as failed.
    let packages = lock_packages(&installation.storage, |staged| *staged == version)?;
    if packages.installing {
        return Ok(Some(PreviousAttempt::Installing(version)));
    }
    #[cfg(target_os = "linux")]
    if AppImageStamp::read(&installation.locator.RootAppDir)? != record.replaced {
        fs::remove_file(path)?;
        delete_packages(packages.free)?;
        return Ok(Some(PreviousAttempt::Installing(version)));
    }
    delete_packages(packages.free)?;
    Ok(Some(if record.tried_before {
        PreviousAttempt::Failed(FailedAttempt { version, record, path })
    } else {
        PreviousAttempt::Retry(version)
    }))
}

/// Delete the packages of the installed version and older ones, apart from a package that an
/// installer still has.
pub(super) fn clean_obsolete(installation: &Installation) -> Result<(), UpdateError> {
    let packages = lock_packages(&installation.storage, |staged| *staged <= installation.version)?;
    delete_packages(packages.free)
}

/// A package folder with the installer's lock of it, which bae has while it deletes the folder.
struct LockedPackage {
    folder: PathBuf,
    _lock: File,
}

struct Packages {
    free: Vec<LockedPackage>,
    /// Whether an installer has the lock of a further package.
    installing: bool,
}

/// Lock the package folder of each version that `picks` picks.
#[expect(clippy::disallowed_methods, reason = "update packages are outside the music library")]
fn lock_packages(
    storage: &Path,
    picks: impl Fn(&Version) -> bool,
) -> Result<Packages, UpdateError> {
    let mut packages = Packages { free: Vec::new(), installing: false };
    for entry in fs::read_dir(storage)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let name = entry.file_name();
        let Some((version, _)) = name
            .to_str()
            .and_then(|name| name.strip_prefix("package-"))
            .and_then(|name| name.split_once('-'))
        else {
            continue;
        };
        if Version::parse(version).is_ok_and(|version| picks(&version)) {
            let folder = entry.path();
            match lock_package(&folder)? {
                Some(lock) => packages.free.push(LockedPackage { folder, _lock: lock }),
                None => {
                    tracing::warn!(
                        folder = %folder.display(),
                        "An installer has the lock of a package folder, so bae leaves the folder"
                    );
                    packages.installing = true;
                }
            }
        }
    }
    Ok(packages)
}

#[expect(clippy::disallowed_methods, reason = "update packages are outside the music library")]
fn delete_packages(packages: Vec<LockedPackage>) -> Result<(), UpdateError> {
    for package in packages {
        #[cfg(windows)]
        if !installer::delete_updater(&package.folder)? {
            tracing::info!(
                folder = %package.folder.display(),
                "The updater of a package folder runs, so bae leaves the folder"
            );
            continue;
        }
        fs::remove_dir_all(&package.folder)?;
    }
    Ok(())
}

pub(super) enum Check {
    Current,
    Suppressed(Version),
    Ready(StagedUpdate),
}

#[expect(clippy::disallowed_methods, reason = "update packages are outside the music library")]
pub(super) fn stage(
    installation: &Installation,
    source: &dyn ReleaseSource,
    blocked: Option<&Version>,
    cancelled: &AtomicBool,
    reporter: &diagnostics::Reporter,
    downloading: impl FnOnce(&Version),
) -> Result<Check, UpdateError> {
    let distribution = installation.distribution;
    let release = newest_release(distribution, source.releases(cancelled)?)?;
    let version = distribution.version(&release.tag_name)?;
    if version == installation.version {
        return Ok(Check::Current);
    }
    if version < installation.version {
        return Err(UpdateError::Release(format!(
            "Version {version} is older than the installed version {}",
            installation.version
        )));
    }
    if blocked == Some(&version) {
        return Ok(Check::Suppressed(version));
    }
    // The check reads this, not the install at quit, which runs after the crash reporter closed
    // and can tell the person nothing.
    let tried_before = read_attempt(&installation.storage.join(ATTEMPT), reporter)?
        .is_some_and(|earlier| earlier.tag == release.tag_name);
    let assets = source.assets(&release, cancelled)?;
    assets_by_name(&assets)?;
    let feed_name = distribution.feed_name();
    let feed_asset = asset_named(&assets, &feed_name, MAX_FEED_BYTES)?;
    let signature_asset = asset_named(&assets, &format!("{feed_name}.sig"), SIGNATURE_BYTES)?;
    let feed = read_asset(source.download(&release, feed_asset, cancelled)?, feed_asset)?;
    let signature =
        read_asset(source.download(&release, signature_asset, cancelled)?, signature_asset)?;
    let verified = VerifiedFeed::read(
        distribution,
        &installation.key,
        &release.tag_name,
        &installation.version,
        &feed,
        &signature,
    )?;
    let asset = asset_named(&assets, &verified.asset.FileName, MAX_PACKAGE_BYTES)?;
    if asset.size != verified.asset.Size {
        return Err(UpdateError::Package(
            "GitHub and the signed feed disagree on package size".into(),
        ));
    }

    downloading(&version);
    let source_dir = tempfile::tempdir_in(&installation.storage)?;
    let source_file = source_dir.path().join(&asset.name);
    let mut reader = source.download(&release, asset, cancelled)?.take(asset.size + 1);
    let mut writer = File::create_new(&source_file)?;
    verify_bytes(
        |buffer| download_chunk(&mut reader, buffer),
        |bytes| writer.write_all(bytes),
        &verified,
        cancelled,
    )?;
    drop(reader);
    writer.sync_all()?;
    drop(writer);
    let mut bundle = bundle::load_bundle_from_file(&source_file)?;
    let manifest = bundle.read_manifest()?;
    check_manifest(distribution, &version, &manifest)?;
    drop(bundle);
    fs::write(source_dir.path().join(&feed_name), &feed)?;

    let packages = tempfile::Builder::new()
        .prefix(&format!("package-{version}-"))
        .tempdir_in(&installation.storage)?;
    let mut locator = installation.locator.clone();
    locator.PackagesDir = packages.path().to_owned();
    #[cfg(windows)]
    {
        // Velopack extracts a new helper while staging. Keep that write off the installation.
        let helper = packages.path().join(installer::UPDATER);
        fs::copy(&locator.UpdateExePath, &helper)?;
        locator.UpdateExePath = helper;
    }
    let manager = UpdateManager::new(
        FileSource::new(source_dir.path()),
        Some(UpdateOptions {
            AllowVersionDowngrade: false,
            ExplicitChannel: Some(distribution.channel().into()),
            MaximumDeltasBeforeFallback: -1,
        }),
        Some(locator),
    )?;
    let UpdateCheck::UpdateAvailable(update) = manager.check_for_updates()? else {
        return Err(UpdateError::Package("Velopack did not select the verified update".into()));
    };
    let selected = &update.TargetFullRelease;
    if selected.FileName != verified.asset.FileName
        || selected.PackageId != verified.asset.PackageId
        || selected.Type != verified.asset.Type
        || selected.Version != verified.asset.Version
        || selected.SHA256 != verified.asset.SHA256
        || selected.Size != verified.asset.Size
    {
        return Err(UpdateError::Package(
            "Velopack selected a different package from the signed release".into(),
        ));
    }
    check_cancelled(cancelled)?;
    manager.download_updates(&update, None)?;
    check_cancelled(cancelled)?;
    let feed = String::from_utf8(feed).map_err(|error| UpdateError::Package(error.to_string()))?;
    Ok(Check::Ready(StagedUpdate {
        packages,
        version,
        tag: release.tag_name,
        feed,
        signature,
        tried_before,
    }))
}

pub(super) struct StagedUpdate {
    packages: TempDir,
    version: Version,
    tag: String,
    feed: String,
    signature: Vec<u8>,
    /// Whether bae started an install of this version before.
    tried_before: bool,
}

impl StagedUpdate {
    /// Version 0.10 with no package, for a test that stops before the installer.
    #[cfg(all(debug_assertions, feature = "test-utils"))]
    #[expect(clippy::disallowed_methods, reason = "update packages are outside the music library")]
    pub(super) fn unverified_for_test() -> Self {
        Self {
            packages: tempfile::tempdir().expect("the test has a temporary folder"),
            version: Version::new(0, 10, 0),
            tag: String::new(),
            feed: String::new(),
            signature: Vec::new(),
            tried_before: false,
        }
    }

    pub(super) fn version(&self) -> &Version {
        &self.version
    }

    /// Start the installer, which opens bae again once it has installed when `restart` says so.
    #[cfg(target_os = "linux")]
    pub(super) fn apply(
        self,
        installation: &Installation,
        restart: bool,
    ) -> Result<(), UpdateError> {
        let mut locator = installation.locator.clone();
        locator.PackagesDir = self.packages.path().to_owned();
        let manager = UpdateManager::new(velopack::sources::NoneSource {}, None, Some(locator))?;
        self.apply_with(installation, |asset| {
            manager
                .wait_exit_then_apply_updates(asset, true, restart, std::iter::empty::<OsString>())
                .map_err(UpdateError::Spawn)
        })
    }

    /// Start the installer, which opens bae again once it has installed when `restart` says so.
    #[cfg(windows)]
    pub(super) fn apply(
        self,
        installation: &Installation,
        restart: bool,
    ) -> Result<(), UpdateError> {
        let packages = self.packages.path().to_owned();
        self.apply_with(installation, |asset| {
            installer::start(installation, &packages, &asset.FileName, restart)
        })
    }

    #[expect(clippy::disallowed_methods, reason = "update packages are outside the music library")]
    pub(super) fn apply_with(
        self,
        installation: &Installation,
        spawn: impl FnOnce(&velopack::VelopackAsset) -> Result<(), UpdateError>,
    ) -> Result<(), UpdateError> {
        let verified = VerifiedFeed::read(
            installation.distribution,
            &installation.key,
            &self.tag,
            &installation.version,
            self.feed.as_bytes(),
            &self.signature,
        )?;
        let mut file = File::open(self.packages.path().join(&verified.asset.FileName))?
            .take(verified.asset.Size + 1);
        verify_bytes(
            |buffer| file.read(buffer).map_err(UpdateError::Files),
            |_| Ok(()),
            &verified,
            &AtomicBool::new(false),
        )?;

        let record = Attempt {
            tag: self.tag,
            feed: self.feed,
            signature: hex::encode(self.signature),
            tried_before: self.tried_before,
            dismissed: false,
            #[cfg(target_os = "linux")]
            replaced: AppImageStamp::read(&installation.locator.RootAppDir)?,
            #[cfg(windows)]
            installer: None,
        };
        replace_json_file(&installation.storage.join(ATTEMPT), &record)?;
        spawn(&verified.asset)?;
        drop(self.packages.keep());
        Ok(())
    }
}

pub(super) fn verify_bytes(
    mut read: impl FnMut(&mut [u8]) -> Result<usize, UpdateError>,
    mut write: impl FnMut(&[u8]) -> io::Result<()>,
    verified: &VerifiedFeed,
    cancelled: &AtomicBool,
) -> Result<(), UpdateError> {
    let mut hash = Sha256::new();
    let mut count = 0;
    let mut buffer = [0; 32 * 1024];
    loop {
        check_cancelled(cancelled)?;
        let bytes = read(&mut buffer)?;
        if bytes == 0 {
            break;
        }
        count += bytes as u64;
        if count > verified.asset.Size {
            return Err(UpdateError::Package("The package exceeds the signed byte count".into()));
        }
        hash.update(&buffer[..bytes]);
        write(&buffer[..bytes])?;
    }
    if count != verified.asset.Size || hash.finalize()[..] != verified.hash {
        return Err(UpdateError::Package(
            "The package differs from its signed size or SHA-256".into(),
        ));
    }
    Ok(())
}
