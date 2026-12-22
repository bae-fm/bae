use std::{
    ffi::OsString,
    fs::{self, File},
    io::{Cursor, Write},
    sync::atomic::AtomicBool,
};

use ed25519_dalek::{Signer, SigningKey};
use semver::Version;
use sha2::{Digest, Sha256};
use tempfile::TempDir;
use velopack::locator::VelopackLocatorConfig;

use super::{
    installation::Installation,
    release::{Distribution, GithubAsset, Release, Target, VerifiedFeed},
    stage::{self, Check},
    transport::ReleaseSource,
    UpdateError,
};
use crate::instance::Edition;

const TAG: &str = "linux-v0.10";
const PACKAGE: &str = "bae-0.10.0-linux-x64-full.nupkg";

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

fn feed(package: &[u8]) -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!({
        "Assets": [{
            "PackageId": "bae",
            "Version": "0.10.0",
            "Type": "Full",
            "FileName": PACKAGE,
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
    let bytes = feed(b"fixture");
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
    assert!(installer_hook(true, &[install.clone(), version.clone()]).unwrap().is_some());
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

struct FixtureSource {
    feed: Vec<u8>,
    signature: Vec<u8>,
    package: Vec<u8>,
}

impl ReleaseSource for FixtureSource {
    fn releases(&self, _: &AtomicBool) -> Result<Vec<Release>, UpdateError> {
        Ok(vec![release("linux-v0.2"), release(TAG)])
    }

    fn assets(&self, _: &Release, _: &AtomicBool) -> Result<Vec<GithubAsset>, UpdateError> {
        Ok([
            ("releases.linux-x64.json", self.feed.len()),
            ("releases.linux-x64.json.sig", self.signature.len()),
            (PACKAGE, self.package.len()),
        ]
        .into_iter()
        .map(|(name, size)| GithubAsset { name: name.into(), size: size as u64 })
        .collect())
    }

    fn download(
        &self,
        _: &Release,
        asset: &GithubAsset,
        _: &AtomicBool,
    ) -> Result<impl std::io::Read, UpdateError> {
        let bytes = match asset.name.as_str() {
            "releases.linux-x64.json" => &self.feed,
            "releases.linux-x64.json.sig" => &self.signature,
            PACKAGE => &self.package,
            _ => panic!("unexpected asset"),
        };
        Ok(Cursor::new(bytes))
    }
}

fn manifest(version: &str) -> String {
    format!("<package><metadata><id>bae</id><version>{version}</version><channel>linux-x64</channel><machineArchitecture>x64</machineArchitecture><os>linux</os><mainExe>bae</mainExe></metadata></package>")
}

#[expect(clippy::disallowed_methods, reason = "the fixtures contain no music library files")]
fn fixture() -> (TempDir, Installation, FixtureSource) {
    let root = tempfile::tempdir().unwrap();
    let storage = root.path().join("updates");
    fs::create_dir(&storage).unwrap();
    let manifest_path = root.path().join("sq.version");
    let helper = root.path().join("UpdateNix");
    fs::write(&manifest_path, manifest("0.9.0")).unwrap();
    File::create(&helper).unwrap();
    let installation = Installation {
        distribution: distribution(),
        version: Version::new(0, 9, 0),
        key: test_key().verifying_key(),
        locator: VelopackLocatorConfig {
            RootAppDir: root.path().to_owned(),
            UpdateExePath: helper,
            PackagesDir: storage.clone(),
            ManifestPath: manifest_path,
            CurrentBinaryDir: root.path().to_owned(),
            IsPortable: false,
        },
        storage,
        #[cfg(windows)]
        application_id: "velopack.bae".into(),
    };
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    zip.start_file("bae.nuspec", zip::write::SimpleFileOptions::default()).unwrap();
    zip.write_all(manifest("0.10.0").as_bytes()).unwrap();
    let package = zip.finish().unwrap().into_inner();
    let feed = feed(&package);
    let source = FixtureSource { signature: signed(&feed, "linux-x64", TAG), feed, package };
    (root, installation, source)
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
    let service = super::UpdateService(std::rc::Rc::new(std::cell::RefCell::new(super::Service {
        installation: installation.clone(),
        github: super::transport::Github::new().unwrap(),
        failed_attempt: None,
        staged: Some(update),
        active: None,
        quitting: false,
        apply_on_exit: false,
    })));
    assert_eq!(service.ready_version().as_deref(), Some("0.10.0"));
    let refuse_spawn = |_, _: &Installation| panic!("quit has not completed");
    service.begin_quit();
    service.apply_pending(refuse_spawn).unwrap();
    service.cancel_quit();
    service.apply_pending(refuse_spawn).unwrap();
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
fn stage_rejects_tampered_packages_and_cancels_without_retaining_files() {
    let (_root, installation, mut source) = fixture();
    source.package[0] ^= 1;
    assert!(matches!(
        stage::stage(&installation, &source, None, &AtomicBool::new(false)),
        Err(UpdateError::Package(_))
    ));
    assert!(matches!(
        stage::stage(&installation, &source, None, &AtomicBool::new(true)),
        Err(UpdateError::Cancelled)
    ));
    assert_eq!(fs::read_dir(&installation.storage).unwrap().count(), 0);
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
