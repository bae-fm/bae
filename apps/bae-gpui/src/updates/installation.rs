use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

use ed25519_dalek::VerifyingKey;
use semver::Version;
use sha2::{Digest, Sha256};
use velopack::{
    bundle::Manifest,
    locator::{VelopackLocator, VelopackLocatorConfig},
};

use super::{
    release::{Distribution, Target},
    ReleaseBuild, UpdateError,
};

#[derive(Clone)]
pub(super) struct Installation {
    pub distribution: Distribution,
    pub version: Version,
    pub key: VerifyingKey,
    pub locator: VelopackLocatorConfig,
    pub storage: PathBuf,
    #[cfg(windows)]
    pub application_id: String,
}

pub(super) enum Location {
    Automatic(Installation),
    Manual,
}

impl Installation {
    #[expect(clippy::disallowed_methods, reason = "the executable is outside the music library")]
    pub(super) fn locate(
        build: ReleaseBuild,
        os: &str,
        cpu: &str,
    ) -> Result<Location, UpdateError> {
        // A release with no update key, and one for a system or CPU with no update feed, is one that
        // bae does not replace.
        let (Some(key), Some(target)) = (build.public_key, compiled_target(os, cpu)) else {
            return Ok(Location::Manual);
        };
        let distribution = Distribution { edition: build.edition, target };
        let stamp = build.version.ok_or_else(|| config("The release version is missing"))?;
        let minor =
            stamp.strip_prefix("0.").ok_or_else(|| config("The release version must use 0.N"))?;
        let version = distribution.version(&format!("{}{minor}", distribution.tag_prefix()))?;
        let mut raw = [0; 32];
        hex::decode_to_slice(key, &mut raw)
            .map_err(|error| config(format!("Invalid release update key. {error}")))?;
        let key = VerifyingKey::from_bytes(&raw)
            .map_err(|error| config(format!("Invalid release update key. {error}")))?;
        if key.is_weak() {
            return Err(config("The release update key is weak"));
        }

        let executable = env::current_exe()?.canonicalize()?;
        #[cfg(windows)]
        let locator =
            windows_root(&executable)?.map(velopack::locator::create_config_from_root_dir);
        #[cfg(target_os = "linux")]
        let locator = linux_locator(&executable, env::var_os("APPIMAGE").as_deref())?;
        let Some(locator) = locator else { return Ok(Location::Manual) };
        Self::from_locator(distribution, version, key, &executable, locator, |root| {
            storage(root, distribution)
        })
    }

    #[expect(clippy::disallowed_methods, reason = "the installation is outside the music library")]
    pub(super) fn from_locator(
        distribution: Distribution,
        version: Version,
        key: VerifyingKey,
        executable: &Path,
        mut locator: VelopackLocatorConfig,
        private_storage: impl FnOnce(&Path) -> Result<PathBuf, UpdateError>,
    ) -> Result<Location, UpdateError> {
        let manifest = locator.load_manifest()?;
        check_manifest(distribution, &version, &manifest)?;
        require_file(&locator.UpdateExePath)?;
        let declared = locator.CurrentBinaryDir.join(distribution.program()).canonicalize()?;
        if executable != declared {
            return Err(config(
                "The running executable differs from the installed update manifest",
            ));
        }
        if !replaceable(distribution.target, &locator)? {
            return Ok(Location::Manual);
        }
        let storage = private_storage(&locator.RootAppDir.canonicalize()?)?;
        locator.PackagesDir = storage.clone();
        let installed = VelopackLocator::new(&locator)?;
        if installed.get_packages_dir() != storage
            || installed.get_update_path() != locator.UpdateExePath
        {
            return Err(config(
                "Velopack changed the private package location or installed helper",
            ));
        }
        #[cfg(windows)]
        let application_id = {
            let id = installed.get_app_user_model_id();
            if id.contains('\0') {
                return Err(config("The installed application ID contains a NUL"));
            }
            id
        };
        Ok(Location::Automatic(Self {
            distribution,
            version,
            key,
            locator,
            storage,
            #[cfg(windows)]
            application_id,
        }))
    }
}

pub(super) fn check_manifest(
    distribution: Distribution,
    version: &Version,
    manifest: &Manifest,
) -> Result<(), UpdateError> {
    let (os, cpu) = match distribution.target {
        Target::WindowsX64 => ("win", "x64"),
        Target::WindowsArm64 => ("win", "arm64"),
        Target::LinuxX64 => ("linux", "x64"),
        Target::LinuxArm64 => ("linux", "arm64"),
    };
    // vpk writes the program's path from the root of the folder it packs. Windows packs the
    // program's folder, and Linux an AppDir, whose usr/bin/ has the program.
    let executable = match distribution.target {
        Target::WindowsX64 | Target::WindowsArm64 => distribution.program(),
        Target::LinuxX64 | Target::LinuxArm64 => format!("usr/bin/{}", distribution.program()),
    };
    if manifest.id != distribution.edition.name()
        || manifest.version != *version
        || manifest.channel != distribution.channel()
        || manifest.os != os
        || !manifest.machine_architecture.eq_ignore_ascii_case(cpu)
        || manifest.main_exe != executable
    {
        return Err(UpdateError::Package(format!(
            "The manifest differs from {} {} {version}",
            distribution.edition.name(),
            distribution.channel()
        )));
    }
    Ok(())
}

fn compiled_target(os: &str, cpu: &str) -> Option<Target> {
    match (os, cpu) {
        ("windows", "x86_64") => Some(Target::WindowsX64),
        ("windows", "aarch64") => Some(Target::WindowsArm64),
        ("linux", "x86_64") => Some(Target::LinuxX64),
        ("linux", "aarch64") => Some(Target::LinuxArm64),
        _ => None,
    }
}

#[cfg(any(windows, test))]
#[expect(clippy::disallowed_methods, reason = "the installation is outside the music library")]
pub(super) fn windows_root(executable: &Path) -> Result<Option<&Path>, UpdateError> {
    let bin =
        executable.parent().ok_or_else(|| config("The executable lacks a parent directory"))?;
    let root = if bin.file_name().is_some_and(|name| name.eq_ignore_ascii_case("current")) {
        bin.parent().ok_or_else(|| config("The installed executable lacks a root directory"))?
    } else if bin.join(".portable").try_exists()? {
        return Ok(None);
    } else {
        return Err(config("The release does not have a Velopack installation or portable marker"));
    };
    Ok(Some(root))
}

#[cfg(target_os = "linux")]
pub(super) fn linux_locator(
    executable: &Path,
    appimage: Option<&std::ffi::OsStr>,
) -> Result<Option<VelopackLocatorConfig>, UpdateError> {
    let Some(image) = appimage else { return Ok(None) };
    let path = PathBuf::from(image);
    if !path.is_absolute() {
        return Err(config("APPIMAGE does not name an absolute path"));
    }
    require_file(&path)?;
    let bin =
        executable.parent().ok_or_else(|| config("The executable lacks a parent directory"))?;
    if !bin.ends_with("usr/bin") {
        return Err(config("The AppImage executable is outside usr/bin"));
    }
    Ok(Some(VelopackLocatorConfig {
        RootAppDir: path,
        UpdateExePath: bin.join("UpdateNix"),
        PackagesDir: PathBuf::new(),
        ManifestPath: bin.join("sq.version"),
        CurrentBinaryDir: bin.to_owned(),
        IsPortable: true,
    }))
}

fn replaceable(target: Target, locator: &VelopackLocatorConfig) -> Result<bool, UpdateError> {
    match target {
        Target::WindowsX64 | Target::WindowsArm64 => Ok(!locator.IsPortable),
        #[cfg(target_os = "linux")]
        Target::LinuxX64 | Target::LinuxArm64 => linux_replaceable(&locator.RootAppDir),
        #[cfg(windows)]
        Target::LinuxX64 | Target::LinuxArm64 => {
            Err(config("This platform cannot replace an AppImage"))
        }
    }
}

#[cfg(target_os = "linux")]
#[expect(clippy::disallowed_methods, reason = "the AppImage is outside the music library")]
fn linux_replaceable(image: &Path) -> Result<bool, UpdateError> {
    use std::{
        ffi::CString,
        os::unix::{ffi::OsStrExt, fs::MetadataExt},
    };
    let parent = image.parent().ok_or_else(|| config("The AppImage lacks a parent directory"))?;
    let metadata = fs::symlink_metadata(image)?;
    let uid = crate::private_directory::effective_uid();
    if !metadata.is_file() || metadata.uid() != uid || metadata.mode() & 0o200 == 0 {
        return Ok(false);
    }
    let path =
        CString::new(parent.as_os_str().as_bytes()).map_err(|error| config(error.to_string()))?;
    // faccessat checks the effective user and whether the filesystem permits writes.
    if unsafe {
        libc::faccessat(libc::AT_FDCWD, path.as_ptr(), libc::W_OK | libc::X_OK, libc::AT_EACCESS)
    } == 0
    {
        return Ok(true);
    }
    match io::Error::last_os_error() {
        error if matches!(error.raw_os_error(), Some(libc::EACCES | libc::EPERM | libc::EROFS)) => {
            Ok(false)
        }
        error => Err(error.into()),
    }
}

fn storage(root: &Path, distribution: Distribution) -> Result<PathBuf, UpdateError> {
    let base = crate::instance::update_account_home()?;
    let parent = base.join(format!(".{}-updates", distribution.edition.name()));
    private_dir(&parent)?;
    let path = parent.join(hex::encode(Sha256::digest(root.as_os_str().as_encoded_bytes())));
    private_dir(&path)?;
    Ok(path)
}

#[cfg(target_os = "linux")]
fn private_dir(path: &Path) -> io::Result<()> {
    crate::private_directory::open(path).map(drop)
}

#[cfg(windows)]
fn private_dir(path: &Path) -> io::Result<()> {
    crate::instance::open_private_update_dir(path).map(drop)
}

#[expect(clippy::disallowed_methods, reason = "the updater files are outside the music library")]
fn require_file(path: &Path) -> Result<(), UpdateError> {
    if !fs::symlink_metadata(path)?.is_file() {
        return Err(config(format!("Expected an installed file at {}", path.display())));
    }
    Ok(())
}

fn config(message: impl Into<String>) -> UpdateError {
    UpdateError::Configuration(message.into())
}
