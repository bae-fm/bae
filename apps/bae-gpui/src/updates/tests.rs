use std::{
    cell::RefCell,
    ffi::OsString,
    fs::{self, File},
    io::{self, Cursor, Read, Write},
    path::{Path, PathBuf},
    rc::Rc,
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc, Arc,
    },
};

use bae_gpui_bae_kit::strings::{LocalePreferences, MessageBugs, Strings};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_services::{app_error_alert::AppErrorAlert, web_links::OpenPage};
use bae_gpui_work_budgets::{retry_update_check, update_failure_details, update_later, WorkBudget};
use gpui::{
    div, AppContext, Context, Entity, IntoElement, Modifiers, QuitMode, Render, Task,
    TestAppContext, VisualTestContext, Window, WindowHandle,
};

use ed25519_dalek::{Signer, SigningKey};
use semver::Version;
use sha2::{Digest, Sha256};
use tempfile::TempDir;
use velopack::locator::VelopackLocatorConfig;

use super::{
    app_updates::{AppUpdates, RunningCopy, UpdateStatus},
    installation::{Installation, Location},
    release::{Distribution, GithubAsset, Release, Target, VerifiedFeed},
    stage::{self, Check},
    transport::ReleaseSource,
    LocatedCopy, NoticeLook, ReleaseBuild, ReleaseCopy, UpdateError, UpdateService, UpdateSupport,
};
use crate::{
    diagnostics::{self, BugEvent, CrashCapture},
    instance::{Edition, OpenRequest},
    tests::install_test_appearance,
};

mod attempts;

/// Sends the operation of each bug reported to it.
struct Reports(mpsc::Sender<String>);

impl CrashCapture for Reports {
    fn capture(&mut self, event: BugEvent<'_>) {
        self.0.send(event.operation.to_owned()).unwrap();
    }

    fn close(self: Box<Self>) -> io::Result<()> {
        Ok(())
    }
}

/// A reporter for a check that reports no bug.
fn no_reports() -> diagnostics::Reporter {
    diagnostics::Reporter::new(None)
}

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

fn feed(edition: Edition, version: &str, package_name: &str, package: &[u8]) -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!({
        "Assets": [{
            "PackageId": edition.name(),
            "Version": version,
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
    let bytes = feed(Edition::Bae, UPDATE, PACKAGE, b"fixture");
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
        let request = crate::instance::OpenRequest::from_launch(
            "/".into(),
            ["--dev-reset".into(), "fixture".into(), "--".into(), native.clone()],
        );
        assert_eq!(request.arguments, [native]);
    }
}

#[test]
fn a_reopened_bae_gets_absolute_paths() {
    use super::reopen_arguments;
    let mut arguments = vec![
        OsString::from("relative"),
        OsString::from("/absolute/folder"),
        OsString::from("https://example.com/music"),
    ];
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        arguments.push(OsString::from_vec(vec![0xff]));
    }
    let request = OpenRequest { directory: "/launched/from".into(), arguments };
    assert_eq!(
        reopen_arguments(&request),
        ["/launched/from/relative", "/absolute/folder", "https://example.com/music"]
    );
}

#[test]
fn dev_build() {
    assert!(ReleaseBuild::from_launch(false, Edition::Bae, Some("0.9"), Some("fixture")).is_none());
    assert!(ReleaseBuild::from_launch(true, Edition::Bae, Some("0.9"), Some("fixture")).is_some());
}

struct FixtureSource {
    distribution: Distribution,
    /// The minor version of the newest release.
    newest: u64,
    package_name: String,
    feed: Vec<u8>,
    signature: Vec<u8>,
    package: Vec<u8>,
    package_size: u64,
    on_package_read: Option<Box<dyn Fn() + Send + Sync>>,
    /// How many checks asked for the releases.
    checks: Arc<AtomicUsize>,
    /// Why GitHub does not answer the next check, for a check that fails.
    offline: bool,
}

struct FixtureDownload<'a> {
    bytes: Cursor<&'a [u8]>,
    on_read: Option<&'a (dyn Fn() + Send + Sync)>,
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
        self.checks.fetch_add(1, Ordering::SeqCst);
        if self.offline {
            return Err(UpdateError::NetworkBody(io::Error::other("connection reset")));
        }
        let prefix = self.distribution.tag_prefix();
        Ok(vec![release(&format!("{prefix}2")), release(&format!("{prefix}{}", self.newest))])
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
    ) -> Result<Box<dyn std::io::Read + '_>, UpdateError> {
        let feed_name = self.distribution.feed_name();
        let (bytes, on_read) = if asset.name == self.package_name {
            (&self.package, self.on_package_read.as_deref())
        } else if asset.name == feed_name {
            (&self.feed, None)
        } else {
            assert_eq!(asset.name, format!("{feed_name}.sig"));
            (&self.signature, None)
        };
        Ok(Box::new(FixtureDownload { bytes: Cursor::new(bytes.as_slice()), on_read }))
    }
}

/// The manifest as vpk writes it: the program's path is from the root of the folder it packed,
/// which for an AppImage is the image's root.
fn manifest(distribution: Distribution, version: &str) -> String {
    let id = distribution.edition.name();
    let channel = distribution.channel();
    let (os, cpu, exe) = match distribution.target {
        Target::LinuxX64 => ("linux", "x64", format!("usr/bin/{id}")),
        Target::LinuxArm64 => ("linux", "arm64", format!("usr/bin/{id}")),
        Target::WindowsX64 => ("win", "x64", format!("{id}.exe")),
        Target::WindowsArm64 => ("win", "arm64", format!("{id}.exe")),
    };
    format!("<package><metadata><id>{id}</id><version>{version}</version><channel>{channel}</channel><machineArchitecture>{cpu}</machineArchitecture><os>{os}</os><mainExe>{exe}</mainExe></metadata></package>")
}

fn package_source(distribution: Distribution, package_manifest: &str) -> FixtureSource {
    package_source_of(distribution, 10, package_manifest)
}

/// A source whose newest release is version 0.`newest`.
fn package_source_of(
    distribution: Distribution,
    newest: u64,
    package_manifest: &str,
) -> FixtureSource {
    let id = distribution.edition.name();
    let channel = distribution.channel();
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    zip.start_file(format!("{id}.nuspec"), zip::write::SimpleFileOptions::default()).unwrap();
    zip.write_all(package_manifest.as_bytes()).unwrap();
    let package = zip.finish().unwrap().into_inner();
    let version = format!("0.{newest}.0");
    let package_name = format!("{id}-{version}-{channel}-full.nupkg");
    let feed = feed(distribution.edition, &version, &package_name, &package);
    let tag = format!("{}{newest}", distribution.tag_prefix());
    FixtureSource {
        distribution,
        newest,
        package_name,
        signature: signed(&feed, channel, &tag),
        feed,
        package_size: package.len() as u64,
        package,
        on_package_read: None,
        checks: Arc::default(),
        offline: false,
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
    let (exe, locator) = appimage(root.path(), distribution);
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
fn appimage(root: &Path, distribution: Distribution) -> (PathBuf, VelopackLocatorConfig) {
    let name = distribution.edition.name();
    let image = root.join(format!("{name}.AppImage"));
    File::create(&image).unwrap();
    let exe = root.join("mount/usr/bin").join(name);
    let locator =
        super::installation::linux_locator(&exe, Some(image.as_os_str())).unwrap().unwrap();
    installation_files(&locator, distribution);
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
    let github = super::transport::Github::new().unwrap();
    let service = UpdateService::new(installation, Arc::new(github));
    service.0.borrow_mut().staged = staged;
    service
}

const EDITIONS: [Edition; 2] = [Edition::Bae, Edition::Baeium];

#[test]
#[expect(clippy::disallowed_methods, reason = "the fixtures contain no music library files")]
fn windows_installed_copy_stages_and_portable_copy_uses_manual_downloads() {
    use super::installation::windows_root;

    for edition in EDITIONS {
        for target in [Target::WindowsX64, Target::WindowsArm64] {
            let distribution = Distribution { edition, target };
            let root = tempfile::tempdir().unwrap();
            let current = root.path().join("current");
            let exe = current.join(format!("{}.exe", edition.name()));
            let installed_root = windows_root(&exe).unwrap().unwrap();
            let locator = VelopackLocatorConfig {
                RootAppDir: installed_root.to_owned(),
                UpdateExePath: installed_root.join("Update.exe"),
                PackagesDir: installed_root.join("packages"),
                ManifestPath: current.join("sq.version"),
                CurrentBinaryDir: current,
                IsPortable: false,
            };
            installation_files(&locator, distribution);
            File::create(&exe).unwrap();
            let Location::Automatic(installation) =
                locate_fixture(root.path(), distribution, &exe, locator.clone())
            else {
                panic!("expected automatic updates for an installed Windows copy");
            };
            let source = package_source(distribution, &manifest(distribution, UPDATE));
            assert!(matches!(
                stage::stage(
                    &installation,
                    &source,
                    None,
                    &AtomicBool::new(false),
                    &no_reports(),
                    |_| {}
                )
                .unwrap(),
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
    }
}

#[cfg(target_os = "linux")]
#[test]
#[expect(clippy::disallowed_methods, reason = "the fixtures contain no music library files")]
fn appimage_stages_in_private_storage_when_replaceable() {
    use std::os::unix::fs::PermissionsExt;

    for edition in EDITIONS {
        for target in [Target::LinuxX64, Target::LinuxArm64] {
            let distribution = Distribution { edition, target };
            let root = tempfile::tempdir().unwrap();
            let (exe, locator) = appimage(root.path(), distribution);
            let Location::Automatic(installation) =
                locate_fixture(root.path(), distribution, &exe, locator.clone())
            else {
                panic!("expected automatic updates for a user-writable AppImage");
            };
            assert_eq!(installation.locator.PackagesDir, root.path().join("updates"));
            let source = package_source(distribution, &manifest(distribution, UPDATE));
            assert!(matches!(
                stage::stage(
                    &installation,
                    &source,
                    None,
                    &AtomicBool::new(false),
                    &no_reports(),
                    |_| {}
                )
                .unwrap(),
                Check::Ready(_)
            ));

            fs::set_permissions(&locator.RootAppDir, fs::Permissions::from_mode(0o500)).unwrap();
            assert!(matches!(
                locate_fixture(root.path(), distribution, &exe, locator),
                Location::Manual
            ));
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
#[expect(clippy::disallowed_methods, reason = "the fixtures contain no music library files")]
fn appimage_location_requires_the_image_and_packaged_layout() {
    use super::installation::linux_locator;

    let root = tempfile::tempdir().unwrap();
    let (exe, locator) = appimage(root.path(), distribution());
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
fn stage_rejects_tampered_or_truncated_packages_without_retaining_files() {
    let (_root, installation, mut source) = fixture();
    source.package[0] ^= 1;
    assert!(matches!(
        stage::stage(&installation, &source, None, &AtomicBool::new(false), &no_reports(), |_| {}),
        Err(UpdateError::Package(_))
    ));
    source.package[0] ^= 1;
    source.package.pop().unwrap();
    assert!(matches!(
        stage::stage(&installation, &source, None, &AtomicBool::new(false), &no_reports(), |_| {}),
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
        stage::stage(&installation, &source, None, &AtomicBool::new(false), &no_reports(), |_| {}),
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
        let token = token.clone();
        move || token.store(true, Ordering::Relaxed)
    }));
    assert!(matches!(
        stage::stage(&installation, &source, None, &token, &no_reports(), |_| {}),
        Err(UpdateError::Cancelled)
    ));
    service.cancel_quit();
    assert!(service.begin_check().is_none(), "the cancelled check still runs");
    service.begin_quit();
    assert!(service.begin_check().is_none());
    assert!(!service.finish(&token, None));
    assert!(service.staged_version().is_none());
    assert_eq!(fs::read_dir(&installation.storage).unwrap().count(), 0);
}

#[test]
fn a_verified_package_that_finishes_after_quit_began_cannot_be_applied() {
    let (_root, installation, source) = fixture();
    let service = update_service(installation.clone(), None);
    let token = service.begin_check().unwrap();
    let Check::Ready(update) =
        stage::stage(&installation, &source, None, &token, &no_reports(), |_| {}).unwrap()
    else {
        panic!("expected a staged package");
    };
    service.begin_quit();
    assert!(token.load(Ordering::Relaxed));
    assert!(!service.finish(&token, Some(update)));
    assert!(service.staged_version().is_none());
    service.finish_quit();
    service.apply_pending(|_, _, _| panic!("quit discarded the late result")).unwrap();
}

#[test]
#[expect(clippy::disallowed_methods, reason = "the fixtures contain no music library files")]
fn an_update_that_changes_after_staging_never_spawns_the_helper() {
    let (_root, installation, source) = fixture();
    let Check::Ready(update) =
        stage::stage(&installation, &source, None, &AtomicBool::new(false), &no_reports(), |_| {})
            .unwrap()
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
    assert!(stage::previous_attempt(&installation, &no_reports()).unwrap().is_none());
}

#[test]
#[expect(clippy::disallowed_methods, reason = "the fixtures contain no music library files")]
fn stage_ignores_a_package_left_by_an_earlier_attempt() {
    let (_root, installation, source) = fixture();
    let stale = installation.storage.join("package-0.10.0-stale");
    fs::create_dir(&stale).unwrap();
    fs::write(stale.join(PACKAGE), b"stale").unwrap();

    let Check::Ready(update) =
        stage::stage(&installation, &source, None, &AtomicBool::new(false), &no_reports(), |_| {})
            .unwrap()
    else {
        panic!("expected a staged package");
    };
    update.apply_with(&installation, |_| Ok(())).unwrap();
    assert_eq!(fs::read(stale.join(PACKAGE)).unwrap(), b"stale");
}

struct Blank;

impl Render for Blank {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter::render(window, cx);
        div()
    }
}

/// An app with the update check of `copy`, and a window whose controls ask for it.
struct Asking {
    updates: Entity<AppUpdates>,
    look: NoticeLook,
    window: WindowHandle<Blank>,
    /// The addresses that the check asked a browser to open.
    opened: Rc<RefCell<Vec<String>>>,
    counter: ViewWorkCounter,
    _appearance: TempDir,
}

/// The installed release that `service` updates, as the check has it before anything runs.
fn installed_copy(service: UpdateService) -> impl FnOnce(OpenPage) -> RunningCopy {
    |_| RunningCopy::installed(service, diagnostics::Reporter::new(None))
}

fn asking(copy: impl FnOnce(OpenPage) -> RunningCopy, cx: &mut TestAppContext) -> Asking {
    let appearance = install_test_appearance(cx);
    let opened = Rc::new(RefCell::new(Vec::new()));
    let open_page: OpenPage = Rc::new({
        let opened = opened.clone();
        move |url: reqwest::Url, _: &mut Window, _: &mut gpui::App| {
            opened.borrow_mut().push(url.to_string());
            Task::ready(Ok(()))
        }
    });
    let copy = copy(open_page);
    let counter = cx.update(ViewWorkCounter::install);
    let (updates, look, window) = cx.update(|cx| {
        cx.set_quit_mode(QuitMode::Explicit);
        cx.set_reduce_motion(true);
        let updates = cx.new(|_| AppUpdates::new(copy));
        let locales = LocalePreferences::default().resolve();
        let bugs = MessageBugs::new(|detail| panic!("{detail}"));
        let strings = Strings::new(locales, bugs).into_entity(cx);
        let alert = cx.new(AppErrorAlert::new);
        let look = NoticeLook { strings, bundled_fonts: false, alert };
        let window = cx.open_window(Default::default(), |_, cx| cx.new(|_| Blank));
        (updates, look, window)
    });
    cx.run_until_parked();
    let window = cx.foreground_executor().block_on(window).unwrap();
    Asking { updates, look, window, opened, counter, _appearance: appearance }
}

impl Asking {
    /// What a press of one of the three controls runs.
    fn request(&self, cx: &mut TestAppContext) {
        let (updates, look) = (self.updates.clone(), self.look.clone());
        self.window
            .update(cx, |_, window, cx| {
                updates.update(cx, |updates, cx| updates.request(look, window, cx))
            })
            .unwrap();
    }

    fn status(&self, cx: &mut TestAppContext) -> Option<UpdateStatus> {
        cx.read(|cx| self.updates.read(cx).status().cloned())
    }

    /// The windows beside the one that asks.
    fn notices(&self, cx: &mut TestAppContext) -> Vec<VisualTestContext> {
        let asking = self.window.window_id();
        let windows = cx.update(|cx| cx.windows());
        windows
            .into_iter()
            .filter(|window| window.window_id() != asking)
            .map(|window| VisualTestContext::from_window(window, cx))
            .collect()
    }

    fn notice(&self, cx: &mut TestAppContext) -> VisualTestContext {
        let mut notices = self.notices(cx);
        assert_eq!(notices.len(), 1, "one notice shows");
        notices.remove(0)
    }
}

/// The role, name and description of the notice's alert, as a screen reader has them.
fn heard(notice: &mut VisualTestContext) -> (String, Option<String>) {
    notice.simulate_accessibility_activation();
    notice.run_until_parked();
    let tree = notice.update(|window, _| window.debug_a11y_tree_json().unwrap());
    let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
    let alert = tree["nodes"]
        .as_object()
        .unwrap()
        .values()
        .find(|node| node["aria"]["role"] == "AlertDialog")
        .expect("the notice is an alert");
    let text = |key: &str| alert["aria"][key].as_str().map(str::to_owned);
    (text("label").unwrap(), text("description"))
}

impl Asking {
    /// Press the notice's `control`, within `budget`.
    fn press(&self, notice: &mut VisualTestContext, control: &'static str, budget: WorkBudget) {
        let position = notice.debug_bounds(control).expect("the button shows").center();
        self.counter.take();
        notice.simulate_click(position, Modifiers::none());
        notice.run_until_parked();
        budget.check(&self.counter.take()).unwrap_or_else(|error| panic!("{error}"));
    }
}

/// An installed copy whose next check reads `source`, and how many checks asked for releases.
fn installed(
    installation: Installation,
    source: FixtureSource,
) -> (UpdateService, Arc<AtomicUsize>) {
    let checks = source.checks.clone();
    (UpdateService::new(installation, Arc::new(source)), checks)
}

#[gpui::test]
fn release_build(cx: &mut TestAppContext) {
    let (_root, installation, source) = fixture();
    let (service, checks) = installed(installation, source);
    let app = asking(installed_copy(service.clone()), cx);
    // What the launch runs once the app's window has opened.
    app.updates.update(cx, AppUpdates::check_at_launch);
    cx.run_until_parked();

    assert_eq!(checks.load(Ordering::SeqCst), 1);
    assert_eq!(service.staged_version(), Some(Version::new(0, 10, 0)));
    assert!(app.notices(cx).is_empty(), "the launch's check asks the person nothing");
}

#[gpui::test]
fn update_commands_share_one_check(cx: &mut TestAppContext) {
    let (_root, installation, source) = fixture();
    let (service, checks) = installed(installation, source);
    let app = asking(installed_copy(service.clone()), cx);
    app.updates.update(cx, AppUpdates::check_at_launch);
    app.request(cx);
    app.request(cx);
    cx.run_until_parked();
    assert_eq!(checks.load(Ordering::SeqCst), 1);
    assert!(matches!(app.status(cx), Some(UpdateStatus::Ready(_))));
    assert_eq!(app.notices(cx).len(), 1);

    // A request with an update staged shows it and starts no check.
    app.request(cx);
    cx.run_until_parked();
    assert_eq!(checks.load(Ordering::SeqCst), 1);
    assert_eq!(service.staged_version(), Some(Version::new(0, 10, 0)));
}

#[test]
fn restart_waits_for_the_quit_to_end() {
    let (_root, installation, source) = fixture();
    let Check::Ready(update) =
        stage::stage(&installation, &source, None, &AtomicBool::new(false), &no_reports(), |_| {})
            .unwrap()
    else {
        panic!("expected a staged package");
    };
    let service = update_service(installation, Some(update));
    service.request_restart();
    service.begin_quit();
    service.apply_pending(|_, _, _| panic!("quit has not completed")).unwrap();
    service.finish_quit();
    let mut restarts = Vec::new();
    for _ in 0..2 {
        service
            .apply_pending(|_, _, restart| {
                restarts.push(restart);
                Ok(())
            })
            .unwrap();
    }
    assert_eq!(restarts, [true]);
}

#[test]
fn a_cancelled_quit_clears_the_restart() {
    let (_root, installation, source) = fixture();
    let Check::Ready(update) =
        stage::stage(&installation, &source, None, &AtomicBool::new(false), &no_reports(), |_| {})
            .unwrap()
    else {
        panic!("expected a staged package");
    };
    let service = update_service(installation, Some(update));
    service.request_restart();
    service.begin_quit();
    service.cancel_quit();
    service.begin_quit();
    service.finish_quit();
    let mut restarts = Vec::new();
    service
        .apply_pending(|_, _, restart| {
            restarts.push(restart);
            Ok(())
        })
        .unwrap();
    assert_eq!(restarts, [false]);
}

#[gpui::test]
fn a_failed_check_offers_retry_for_a_network_failure(cx: &mut TestAppContext) {
    let (_root, installation, mut source) = fixture();
    source.offline = true;
    let (service, checks) = installed(installation, source);
    let app = asking(installed_copy(service), cx);
    app.request(cx);
    cx.run_until_parked();
    let mut notice = app.notice(cx);
    assert_eq!(
        heard(&mut notice),
        (
            "Could not check for updates".to_owned(),
            Some("bae could not download from GitHub. Check the internet connection.".to_owned()),
        )
    );
    app.press(&mut notice, "update-retry", retry_update_check());
    assert_eq!(checks.load(Ordering::SeqCst), 2);
}

#[gpui::test]
fn a_bad_signature_offers_no_retry(cx: &mut TestAppContext) {
    let (_root, installation, mut source) = fixture();
    source.signature = vec![0; 64];
    let (service, _) = installed(installation, source);
    let app = asking(installed_copy(service), cx);
    app.request(cx);
    cx.run_until_parked();
    let mut notice = app.notice(cx);
    assert_eq!(
        heard(&mut notice).1.as_deref(),
        Some("Something is wrong with the update. Try again later.")
    );
    assert!(notice.debug_bounds("update-retry").is_none());
    assert!(notice.debug_bounds("update-details").is_some());
    app.press(&mut notice, "update-details", update_failure_details());
    assert!(notice.debug_bounds("update-details").is_none(), "the causes show");
}

#[gpui::test]
fn a_second_request_shows_the_same_notice_and_later_keeps_the_update(cx: &mut TestAppContext) {
    let (_root, installation, source) = fixture();
    let (service, _) = installed(installation, source);
    let app = asking(installed_copy(service.clone()), cx);
    app.request(cx);
    cx.run_until_parked();
    app.request(cx);
    cx.run_until_parked();
    let mut notice = app.notice(cx);
    assert_eq!(
        heard(&mut notice),
        (
            "bae 0.10 is ready to install".to_owned(),
            Some("bae installs it when you quit.".to_owned()),
        )
    );
    app.press(&mut notice, "update-later", update_later());
    assert!(app.notices(cx).is_empty());
    assert_eq!(service.staged_version(), Some(Version::new(0, 10, 0)));
}

#[gpui::test]
fn a_copy_bae_cannot_replace_opens_its_release_page_and_names_the_download(
    cx: &mut TestAppContext,
) {
    let copy = ReleaseCopy { edition: Edition::Baeium, os: "linux", cpu: "aarch64" };
    let app = asking(move |open_page| RunningCopy::release_page(copy, None, open_page), cx);
    app.request(cx);
    cx.run_until_parked();
    assert_eq!(*app.opened.borrow(), ["https://github.com/bae-fm/bae/releases?q=linux-v"]);
    assert_eq!(
        heard(&mut app.notice(cx)),
        (
            "Download the new version".to_owned(),
            Some("Choose the baeium download for Linux, arm64.".to_owned()),
        )
    );
}

#[test]
fn a_release_bae_cannot_replace_opens_the_release_page() {
    let build = ReleaseBuild { edition: Edition::Bae, version: Some("0.9"), public_key: None };
    assert!(matches!(
        detected(LocatedCopy::locate_on(Some(build), "linux", "x86_64")),
        UpdateSupport::ReleasePage { check_failure: None, .. }
    ));
    let keyed = ReleaseBuild { public_key: Some("fixture"), ..build };
    assert!(matches!(
        detected(LocatedCopy::locate_on(Some(keyed), "linux", "riscv64")),
        UpdateSupport::ReleasePage { check_failure: None, .. }
    ));
    let copy = ReleaseCopy { edition: Edition::Bae, os: "windows", cpu: "x86_64" };
    assert!(matches!(
        UpdateSupport::installed_at(copy, Ok(Location::Manual), &no_reports()),
        UpdateSupport::ReleasePage { check_failure: None, .. }
    ));
    assert!(matches!(
        detected(LocatedCopy::locate_on(None, "linux", "x86_64")),
        UpdateSupport::Off
    ));
}

/// The kind of a copy that reports no bug.
fn detected(located: LocatedCopy) -> UpdateSupport {
    UpdateSupport::detect(located, &no_reports())
}

#[test]
fn a_failed_installation_check_reports_a_bug_unless_the_update_folder_does_not_open() {
    let (sender, reported) = mpsc::channel();
    let reporter = diagnostics::Reporter::new(Some(Box::new(Reports(sender))));
    let copy = ReleaseCopy { edition: Edition::Bae, os: "linux", cpu: "x86_64" };
    let unusable = UpdateError::Folder(io::ErrorKind::PermissionDenied.into());
    UpdateSupport::installed_at(copy, Err(unusable), &reporter);
    assert_eq!(reported.try_iter().count(), 0);
    let broken = UpdateError::Configuration("The release version is missing".into());
    UpdateSupport::installed_at(copy, Err(broken), &reporter);
    assert_eq!(reported.try_iter().collect::<Vec<_>>(), ["Configure release updates"]);
}

#[test]
#[expect(clippy::disallowed_methods, reason = "the fixtures contain no music library files")]
fn an_installation_with_no_update_helper_is_reported() {
    let root = tempfile::tempdir().unwrap();
    let (exe, locator) = appimage(root.path(), distribution());
    fs::remove_file(&locator.UpdateExePath).unwrap();
    let located = Installation::from_locator(
        distribution(),
        Version::parse(INSTALLED).unwrap(),
        test_key().verifying_key(),
        &exe.canonicalize().unwrap(),
        locator,
        |_| panic!("an installation with no helper has no folder for updates"),
    );
    let (sender, reported) = mpsc::channel();
    let reporter = diagnostics::Reporter::new(Some(Box::new(Reports(sender))));
    let copy = ReleaseCopy { edition: Edition::Bae, os: "linux", cpu: "x86_64" };
    UpdateSupport::installed_at(copy, located, &reporter);
    assert_eq!(reported.try_iter().collect::<Vec<_>>(), ["Configure release updates"]);
}

#[gpui::test]
fn a_release_page_notice_says_why_bae_cannot_update_the_copy(cx: &mut TestAppContext) {
    let copy = ReleaseCopy { edition: Edition::Bae, os: "linux", cpu: "x86_64" };
    let failed = UpdateError::Folder(io::ErrorKind::PermissionDenied.into());
    let UpdateSupport::ReleasePage { copy, check_failure } =
        UpdateSupport::installed_at(copy, Err(failed), &no_reports())
    else {
        panic!("a copy that fails its checks is one that bae cannot replace");
    };
    let app =
        asking(move |open_page| RunningCopy::release_page(copy, check_failure, open_page), cx);
    app.request(cx);
    cx.run_until_parked();
    let mut notice = app.notice(cx);
    assert_eq!(
        heard(&mut notice).1.as_deref(),
        Some("Choose the bae download for Linux, x64.\nSomething went wrong.")
    );
    app.press(&mut notice, "update-details", update_failure_details());
    assert!(notice.debug_bounds("update-details").is_none(), "the causes show");
}

#[test]
fn each_system_release_page_has_its_own_tag() {
    let linux = ReleaseCopy { edition: Edition::Bae, os: "linux", cpu: "x86_64" };
    let windows = ReleaseCopy { os: "windows", ..linux };
    assert_eq!(
        windows.release_page().as_str(),
        "https://github.com/bae-fm/bae/releases?q=windows-v"
    );
    assert_eq!(linux.release_page().as_str(), "https://github.com/bae-fm/bae/releases?q=linux-v");
}
