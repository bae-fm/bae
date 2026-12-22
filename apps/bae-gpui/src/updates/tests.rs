use std::{
    cell::RefCell,
    ffi::OsString,
    fs::{self, File},
    io::{self, Cursor, Read, Write},
    path::{Path, PathBuf},
    rc::Rc,
    sync::atomic::{AtomicBool, Ordering},
};

use ed25519_dalek::{Signer, SigningKey};
use semver::Version;
use sha2::{Digest, Sha256};
use tempfile::TempDir;
use velopack::locator::VelopackLocatorConfig;

use super::{
    installation::{Installation, Location},
    release::{Distribution, GithubAsset, Release, Target, VerifiedFeed},
    stage::{self, Check},
    transport::ReleaseSource,
    ReleaseBuild, Service, UpdateError, UpdateService,
};
use crate::instance::Edition;

const TAG: &str = "linux-v0.10";
const PACKAGE: &str = "bae-0.10.0-linux-x64-full.nupkg";
const INSTALLED: &str = "0.9.0";
const UPDATE: &str = "0.10.0";

fn distribution() -> Distribution {
    Distribution { edition: Edition::Bae, target: Target::LinuxX64 }
}

fn test_key() -> SigningKey {
    SigningKey::from_bytes(&[31; 32])
}

fn signed(bytes: &[u8], channel: &str, tag: &str) -> Vec<u8> {
    let mut message = format!("{tag}\n{channel}\n").into_bytes();
    message.extend_from_slice(bytes);
    test_key().sign(&message).to_bytes().to_vec()
}

fn feed(package_name: &str, package: &[u8]) -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!({
        "Assets": [{
            "PackageId": "bae",
            "Version": "0.10.0",
            "Type": "Full",
            "FileName": package_name,
            "Size": package.len(),
            "SHA256": hex::encode(Sha256::digest(package)),
        }]
    }))
    .unwrap()
}

fn release(tag: &str) -> Release {
    Release { id: 4, tag_name: tag.into(), draft: false, prerelease: false }
}

#[test]
fn updates_require_a_matching_signed_release() {
    let mut draft = release("linux-v0.200");
    draft.draft = true;
    let mut preview = release("linux-v0.300");
    preview.prerelease = true;
    let newest = super::release::newest_release(
        distribution(),
        [
            release("linux-v0.2"),
            release("windows-v0.100"),
            draft,
            preview,
            release(TAG),
            release("linux-v0.9"),
        ],
    )
    .unwrap();
    assert_eq!(newest.tag_name, TAG);
    let bytes = feed(PACKAGE, b"fixture");
    let signature = signed(&bytes, "linux-x64", TAG);
    let key = test_key().verifying_key();
    let version = Version::new(0, 9, 0);
    let verified =
        VerifiedFeed::read(distribution(), &key, TAG, &version, &bytes, &signature).unwrap();
    assert_eq!(verified.asset.FileName, PACKAGE);
    assert!(matches!(
        VerifiedFeed::read(
            Distribution { edition: Edition::Baeium, ..distribution() },
            &key,
            TAG,
            &version,
            &bytes,
            &signature,
        ),
        Err(UpdateError::Signature(_))
    ));
    assert!(matches!(
        VerifiedFeed::read(distribution(), &key, TAG, &version, &bytes, &[0; 64]),
        Err(UpdateError::Signature(_))
    ));
    let other_edition = Distribution { edition: Edition::Baeium, ..distribution() };
    let other_signature = signed(&bytes, other_edition.channel(), TAG);
    assert!(matches!(
        VerifiedFeed::read(other_edition, &key, TAG, &version, &bytes, &other_signature),
        Err(UpdateError::Package(_))
    ));
    assert!(matches!(
        VerifiedFeed::read(distribution(), &key, TAG, &Version::new(0, 11, 0), &bytes, &signature),
        Err(UpdateError::Release(_))
    ));
}

#[test]
fn installer_hooks_reserve_exact_unicode_commands() {
    use super::installer_hook;
    let install = OsString::from("--veloapp-install");
    let version = OsString::from("0.10.0");
    for hook in
        ["--veloapp-install", "--veloapp-updated", "--veloapp-obsolete", "--veloapp-uninstall"]
    {
        assert_eq!(
            installer_hook(true, &[hook.into(), version.clone()]).unwrap().unwrap(),
            [hook, "0.10.0"]
        );
    }
    assert!(installer_hook(false, &[install.clone(), version.clone()]).is_err());
    assert!(installer_hook(true, std::slice::from_ref(&install)).is_err());
    assert!(installer_hook(true, &[install, version, OsString::from("other")]).is_err());
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        let native = OsString::from_vec(vec![0xff]);
        assert!(installer_hook(true, std::slice::from_ref(&native)).unwrap().is_none());
        let request = crate::instance::OpenRequest::from_release(
            "/".into(),
            ["--dev-reset".into(), "fixture".into(), "--".into(), native.clone()],
        );
        assert_eq!(request.arguments, [native]);
    }
}

#[test]
fn development_launch_skips_updates_even_with_release_stamps() {
    assert!(ReleaseBuild::from_launch(false, Edition::Bae, Some("0.9"), Some("fixture")).is_none());
    assert!(ReleaseBuild::from_launch(true, Edition::Bae, Some("0.9"), Some("fixture")).is_some());
}

struct FixtureSource {
    distribution: Distribution,
    package_name: String,
    feed: Vec<u8>,
    signature: Vec<u8>,
    package: Vec<u8>,
    package_size: u64,
    on_package_read: Option<Box<dyn Fn()>>,
}

struct FixtureDownload<'a> {
    bytes: Cursor<&'a [u8]>,
    on_read: Option<&'a dyn Fn()>,
}

impl Read for FixtureDownload<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let count = self.bytes.read(buffer)?;
        if let Some(on_read) = self.on_read.take() {
            on_read();
        }
        Ok(count)
    }
}

impl ReleaseSource for FixtureSource {
    fn releases(&self, _: &AtomicBool) -> Result<Vec<Release>, UpdateError> {
        let prefix = self.distribution.tag_prefix();
        Ok(vec![release(&format!("{prefix}2")), release(&format!("{prefix}10"))])
    }

    fn assets(&self, _: &Release, _: &AtomicBool) -> Result<Vec<GithubAsset>, UpdateError> {
        let feed_name = self.distribution.feed_name();
        Ok(vec![
            GithubAsset { name: format!("{feed_name}.sig"), size: self.signature.len() as u64 },
            GithubAsset { name: feed_name, size: self.feed.len() as u64 },
            GithubAsset { name: self.package_name.clone(), size: self.package_size },
        ])
    }

    fn download(
        &self,
        _: &Release,
        asset: &GithubAsset,
        _: &AtomicBool,
    ) -> Result<impl std::io::Read, UpdateError> {
        let feed_name = self.distribution.feed_name();
        let (bytes, on_read) = if asset.name == self.package_name {
            (&self.package, self.on_package_read.as_deref())
        } else if asset.name == feed_name {
            (&self.feed, None)
        } else {
            assert_eq!(asset.name, format!("{feed_name}.sig"));
            (&self.signature, None)
        };
        Ok(FixtureDownload { bytes: Cursor::new(bytes.as_slice()), on_read })
    }
}

fn manifest(distribution: Distribution, version: &str) -> String {
    let channel = distribution.channel();
    let (os, exe) = match distribution.target {
        Target::LinuxX64 => ("linux", "bae"),
        Target::WindowsX64 | Target::WindowsArm64 => ("win", "bae.exe"),
    };
    format!("<package><metadata><id>bae</id><version>{version}</version><channel>{channel}</channel><machineArchitecture>x64</machineArchitecture><os>{os}</os><mainExe>{exe}</mainExe></metadata></package>")
}

fn package_source(distribution: Distribution, package_manifest: &str) -> FixtureSource {
    let channel = distribution.channel();
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    zip.start_file("bae.nuspec", zip::write::SimpleFileOptions::default()).unwrap();
    zip.write_all(package_manifest.as_bytes()).unwrap();
    let package = zip.finish().unwrap().into_inner();
    let package_name = format!("bae-{UPDATE}-{channel}-full.nupkg");
    let feed = feed(&package_name, &package);
    let tag = format!("{}10", distribution.tag_prefix());
    FixtureSource {
        distribution,
        package_name,
        signature: signed(&feed, channel, &tag),
        feed,
        package_size: package.len() as u64,
        package,
        on_package_read: None,
    }
}

#[expect(clippy::disallowed_methods, reason = "the fixtures contain no music library files")]
fn installation_files(locator: &VelopackLocatorConfig, distribution: Distribution) {
    fs::create_dir_all(&locator.CurrentBinaryDir).unwrap();
    fs::write(&locator.ManifestPath, manifest(distribution, INSTALLED)).unwrap();
    File::create(&locator.UpdateExePath).unwrap();
}

#[cfg(target_os = "linux")]
#[expect(clippy::disallowed_methods, reason = "the fixtures contain no music library files")]
fn fixture() -> (TempDir, Installation, FixtureSource) {
    let root = tempfile::tempdir().unwrap();
    let distribution = distribution();
    let (exe, locator) = appimage(root.path());
    let Location::Automatic(installation) =
        locate_fixture(root.path(), distribution, &exe, locator)
    else {
        panic!("expected automatic updates for the fixture AppImage");
    };
    let source = package_source(distribution, &manifest(distribution, UPDATE));
    (root, installation, source)
}

#[cfg(target_os = "linux")]
#[expect(clippy::disallowed_methods, reason = "the fixtures contain no music library files")]
fn appimage(root: &Path) -> (PathBuf, VelopackLocatorConfig) {
    let image = root.join("bae.AppImage");
    File::create(&image).unwrap();
    let exe = root.join("mount/usr/bin/bae");
    let locator =
        super::installation::linux_locator(&exe, Some(image.as_os_str())).unwrap().unwrap();
    installation_files(&locator, distribution());
    File::create(&exe).unwrap();
    (exe, locator)
}

#[expect(clippy::disallowed_methods, reason = "the fixtures contain no music library files")]
fn locate_fixture(
    root: &Path,
    distribution: Distribution,
    exe: &Path,
    locator: VelopackLocatorConfig,
) -> Location {
    Installation::from_locator(
        distribution,
        Version::parse(INSTALLED).unwrap(),
        test_key().verifying_key(),
        &exe.canonicalize().unwrap(),
        locator,
        |_| {
            let storage = root.join("updates");
            fs::create_dir_all(&storage)?;
            Ok(storage)
        },
    )
    .unwrap()
}

fn update_service(
    installation: Installation,
    staged: Option<stage::StagedUpdate>,
) -> UpdateService {
    UpdateService(Rc::new(RefCell::new(Service {
        installation,
        github: super::transport::Github::new().unwrap(),
        failed_attempt: None,
        staged,
        active: None,
        quitting: false,
        apply_on_exit: false,
    })))
}

#[test]
#[expect(clippy::disallowed_methods, reason = "the fixtures contain no music library files")]
fn windows_installed_copy_stages_and_portable_copy_uses_manual_downloads() {
    use super::installation::windows_root;

    let root = tempfile::tempdir().unwrap();
    let current = root.path().join("current");
    let exe = current.join("bae.exe");
    let installed_root = windows_root(&exe).unwrap().unwrap();
    let locator = VelopackLocatorConfig {
        RootAppDir: installed_root.to_owned(),
        UpdateExePath: installed_root.join("Update.exe"),
        PackagesDir: installed_root.join("packages"),
        ManifestPath: current.join("sq.version"),
        CurrentBinaryDir: current,
        IsPortable: false,
    };
    let distribution = Distribution { edition: Edition::Bae, target: Target::WindowsX64 };
    installation_files(&locator, distribution);
    File::create(&exe).unwrap();
    let Location::Automatic(installation) =
        locate_fixture(root.path(), distribution, &exe, locator.clone())
    else {
        panic!("expected automatic updates for an installed Windows copy");
    };
    let source = package_source(distribution, &manifest(distribution, UPDATE));
    assert!(matches!(
        stage::stage(&installation, &source, None, &AtomicBool::new(false)).unwrap(),
        Check::Ready(_)
    ));

    assert!(matches!(
        locate_fixture(
            root.path(),
            distribution,
            &exe,
            VelopackLocatorConfig { IsPortable: true, ..locator },
        ),
        Location::Manual
    ));
    File::create(root.path().join(".portable")).unwrap();
    assert!(windows_root(&root.path().join("bae.exe")).unwrap().is_none());
}

#[cfg(target_os = "linux")]
#[test]
#[expect(clippy::disallowed_methods, reason = "the fixtures contain no music library files")]
fn appimage_stages_in_private_storage_when_replaceable() {
    use std::os::unix::fs::PermissionsExt;

    let root = tempfile::tempdir().unwrap();
    let (exe, locator) = appimage(root.path());
    let distribution = distribution();
    let Location::Automatic(installation) =
        locate_fixture(root.path(), distribution, &exe, locator.clone())
    else {
        panic!("expected automatic updates for a user-writable AppImage");
    };
    assert_eq!(installation.locator.PackagesDir, root.path().join("updates"));
    let source = package_source(distribution, &manifest(distribution, UPDATE));
    assert!(matches!(
        stage::stage(&installation, &source, None, &AtomicBool::new(false)).unwrap(),
        Check::Ready(_)
    ));

    fs::set_permissions(&locator.RootAppDir, fs::Permissions::from_mode(0o500)).unwrap();
    assert!(matches!(locate_fixture(root.path(), distribution, &exe, locator), Location::Manual));
}

#[cfg(target_os = "linux")]
#[test]
#[expect(clippy::disallowed_methods, reason = "the fixtures contain no music library files")]
fn appimage_location_requires_the_image_and_packaged_layout() {
    use super::installation::linux_locator;

    let root = tempfile::tempdir().unwrap();
    let (exe, locator) = appimage(root.path());
    assert!(linux_locator(&exe, None).unwrap().is_none());
    assert!(matches!(
        linux_locator(&exe, Some(std::ffi::OsStr::new("relative.AppImage"))),
        Err(UpdateError::Configuration(_))
    ));
    assert!(matches!(
        linux_locator(&root.path().join("bae"), Some(locator.RootAppDir.as_os_str())),
        Err(UpdateError::Configuration(_))
    ));
    for required in [&locator.ManifestPath, &locator.UpdateExePath] {
        let disabled = required.with_extension("missing");
        fs::rename(required, &disabled).unwrap();
        assert!(Installation::from_locator(
            distribution(),
            Version::parse(INSTALLED).unwrap(),
            test_key().verifying_key(),
            &exe,
            locator.clone(),
            |_| panic!("invalid layout cannot stage packages"),
        )
        .is_err());
        fs::rename(disabled, required).unwrap();
    }
}

#[test]
#[expect(clippy::disallowed_methods, reason = "the fixtures contain no music library files")]
fn update_helper_starts_after_successful_close() {
    let (_root, mut installation, source) = fixture();
    let cancelled = AtomicBool::new(false);
    let Check::Ready(update) = stage::stage(&installation, &source, None, &cancelled).unwrap()
    else {
        panic!("expected a staged package");
    };
    let service = update_service(installation.clone(), Some(update));
    assert_eq!(service.ready_version().as_deref(), Some("0.10.0"));
    let refuse_spawn = |_, _: &Installation| panic!("quit has not completed");
    service.begin_quit();
    service.apply_pending(refuse_spawn).unwrap();
    service.cancel_quit();
    service.apply_pending(refuse_spawn).unwrap();
    assert_eq!(service.ready_version().as_deref(), Some(UPDATE));
    service.begin_quit();
    service.finish_quit();
    let mut spawns = 0;
    service
        .apply_pending(|update, installation| {
            update.apply_with(installation, |asset| {
                spawns += 1;
                assert_eq!(asset.FileName, PACKAGE);
                let failure = stage::previous_attempt(installation).unwrap().unwrap();
                assert_eq!(failure.version(), &Version::new(0, 10, 0));
                Ok(())
            })
        })
        .unwrap();
    service.apply_pending(refuse_spawn).unwrap();
    assert_eq!(spawns, 1);
    let mut failure = stage::previous_attempt(&installation).unwrap().unwrap();
    assert!(failure.visible());
    failure.dismiss().unwrap();
    assert!(!stage::previous_attempt(&installation).unwrap().unwrap().visible());
    assert!(matches!(
        stage::stage(&installation, &source, Some(failure.version()), &cancelled).unwrap(),
        Check::Suppressed(_)
    ));
    installation.version = Version::new(0, 10, 0);
    assert!(stage::previous_attempt(&installation).unwrap().is_none());
    stage::clean_obsolete(&installation).unwrap();
    assert_eq!(fs::read_dir(&installation.storage).unwrap().count(), 0);
}

#[test]
#[expect(clippy::disallowed_methods, reason = "the fixtures contain no music library files")]
fn stage_rejects_tampered_or_truncated_packages_without_retaining_files() {
    let (_root, installation, mut source) = fixture();
    source.package[0] ^= 1;
    assert!(matches!(
        stage::stage(&installation, &source, None, &AtomicBool::new(false)),
        Err(UpdateError::Package(_))
    ));
    source.package[0] ^= 1;
    source.package.pop().unwrap();
    assert!(matches!(
        stage::stage(&installation, &source, None, &AtomicBool::new(false)),
        Err(UpdateError::Package(_))
    ));
    assert_eq!(fs::read_dir(&installation.storage).unwrap().count(), 0);
}

#[test]
fn stage_refuses_a_package_for_the_wrong_cpu() {
    let (_root, installation, _) = fixture();
    let wrong_cpu = manifest(distribution(), UPDATE)
        .replace("<machineArchitecture>x64", "<machineArchitecture>arm64");
    let source = package_source(distribution(), &wrong_cpu);
    assert!(matches!(
        stage::stage(&installation, &source, None, &AtomicBool::new(false)),
        Err(UpdateError::Package(message)) if message.contains("manifest differs")
    ));
}

#[test]
#[expect(clippy::disallowed_methods, reason = "the fixtures contain no music library files")]
fn repeated_update_requests_share_the_active_check_and_quit_cancels_the_download() {
    let (_root, installation, mut source) = fixture();
    let service = update_service(installation.clone(), None);
    let token = service.begin_check().unwrap();
    assert!(service.begin_check().is_none());
    source.on_package_read = Some(Box::new({
        let service = service.clone();
        move || service.begin_quit()
    }));
    assert!(matches!(
        stage::stage(&installation, &source, None, &token),
        Err(UpdateError::Cancelled)
    ));
    assert!(token.load(Ordering::Relaxed));
    assert!(service.begin_check().is_none());
    assert!(!service.finish(&token, None));
    assert!(service.ready_version().is_none());
    assert_eq!(fs::read_dir(&installation.storage).unwrap().count(), 0);
}

#[test]
fn a_verified_package_that_finishes_after_quit_began_cannot_be_applied() {
    let (_root, installation, source) = fixture();
    let service = update_service(installation.clone(), None);
    let token = service.begin_check().unwrap();
    let Check::Ready(update) = stage::stage(&installation, &source, None, &token).unwrap() else {
        panic!("expected a staged package");
    };
    service.begin_quit();
    assert!(!service.finish(&token, Some(update)));
    assert!(service.ready_version().is_none());
    service.finish_quit();
    service.apply_pending(|_, _| panic!("quit discarded the late result")).unwrap();
}

#[test]
#[expect(clippy::disallowed_methods, reason = "the fixtures contain no music library files")]
fn an_update_that_changes_after_staging_never_spawns_the_helper() {
    let (_root, installation, source) = fixture();
    let Check::Ready(update) =
        stage::stage(&installation, &source, None, &AtomicBool::new(false)).unwrap()
    else {
        panic!("expected a staged package");
    };
    let packages = fs::read_dir(&installation.storage).unwrap().next().unwrap().unwrap();
    let mut tampered = source.package;
    tampered[0] ^= 1;
    fs::write(packages.path().join(PACKAGE), tampered).unwrap();
    assert!(matches!(
        update.apply_with(&installation, |_| panic!("the package has changed")),
        Err(UpdateError::Package(_))
    ));
    assert!(stage::previous_attempt(&installation).unwrap().is_none());
}

#[test]
#[expect(clippy::disallowed_methods, reason = "the fixtures contain no music library files")]
fn stage_ignores_a_package_left_by_an_earlier_attempt() {
    let (_root, installation, source) = fixture();
    let stale = installation.storage.join("package-0.10.0-stale");
    fs::create_dir(&stale).unwrap();
    fs::write(stale.join(PACKAGE), b"stale").unwrap();

    let Check::Ready(update) =
        stage::stage(&installation, &source, None, &AtomicBool::new(false)).unwrap()
    else {
        panic!("expected a staged package");
    };
    update.apply_with(&installation, |_| Ok(())).unwrap();
    assert_eq!(fs::read(stale.join(PACKAGE)).unwrap(), b"stale");
}

#[test]
fn update_spawn_failure_is_available_at_the_next_launch() {
    let (_root, installation, source) = fixture();
    let Check::Ready(update) =
        stage::stage(&installation, &source, None, &AtomicBool::new(false)).unwrap()
    else {
        panic!("expected a staged package");
    };
    let error = update
        .apply_with(&installation, |_| Err(std::io::Error::other("fixture spawn failed").into()))
        .unwrap_err();
    assert!(
        matches!(error, UpdateError::Files(ref error) if error.to_string() == "fixture spawn failed")
    );
    let failure = stage::previous_attempt(&installation).unwrap().unwrap();
    assert!(failure.visible());
    assert_eq!(failure.version(), &Version::new(0, 10, 0));
}
