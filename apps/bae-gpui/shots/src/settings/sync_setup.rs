//! The cloud home setup sheet over the Library pane, on each screen of each provider's setup.

use bae_gpui_app_test_support::WindowStep;
use bae_gpui_bae_kit::{BridgeCloudProvider, BridgeStorageFailure, BridgeStorageSetupStep};
use bae_gpui_fake_core::{FakeBridgeHost, FakeSetupReport};
use bae_gpui_fixtures::settings::sync_setup as fixture;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};

use super::{window, Draw};
use crate::shot;

/// Opens the sheet on its list of providers.
const OPEN: [WindowStep; 2] =
    [WindowStep::Click("Library"), WindowStep::Click("Set up a cloud home…")];

const CONTINUE: WindowStep = WindowStep::ClickAndLeave("Continue");

/// Fills S3's form, from the endpoint, which has the keys as the form shows.
const FILL_S3: [WindowStep; 9] = [
    WindowStep::Type("https://s3.home.lan"),
    WindowStep::Key("tab"),
    WindowStep::Type("us-east-1"),
    WindowStep::Key("tab"),
    WindowStep::Type("my-bucket"),
    WindowStep::Key("tab"),
    WindowStep::Type("a1b2c3d4e5f6"),
    WindowStep::Key("tab"),
    WindowStep::Type("abcdefghijkl"),
];

/// The sheet over `host`'s library, after it opens and `steps`.
fn sheet(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    host: FakeBridgeHost,
    steps: &[WindowStep],
) -> gpui::Result<CapturedShot> {
    let steps: Vec<_> = OPEN.iter().chain(steps).copied().collect();
    window(renderer, name, board, host, &steps)
}

/// The steps that choose `provider` in the list.
fn choose(provider: BridgeCloudProvider) -> Vec<WindowStep> {
    match provider {
        BridgeCloudProvider::Dropbox => vec![],
        BridgeCloudProvider::OneDrive => {
            vec![WindowStep::ClickAndLeave("OneDrive A folder in your OneDrive.")]
        }
        BridgeCloudProvider::S3 => {
            vec![WindowStep::ClickAndLeave("S3-compatible S3 storage you manage.")]
        }
        BridgeCloudProvider::CloudKit => unreachable!("these desktops offer no iCloud"),
    }
}

/// The sheet on `provider`'s screen over `host`'s library, after `steps`.
fn on_provider(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    host: FakeBridgeHost,
    provider: BridgeCloudProvider,
    steps: &[WindowStep],
) -> gpui::Result<CapturedShot> {
    let mut all = choose(provider.clone());
    all.push(CONTINUE);
    // OneDrive lists its root, whose Music folder the boards are in. The Library pane behind
    // the sheet has the first Open folder.
    if provider == BridgeCloudProvider::OneDrive {
        all.push(WindowStep::ClickNth("Open folder", 1));
    }
    all.extend_from_slice(steps);
    sheet(renderer, name, board, host, &all)
}

/// Chooses the folder of the fixtures' lists that the boards choose. The pane behind the sheet
/// has the first Albums, of its ratings.
fn chosen_folder(provider: &BridgeCloudProvider) -> WindowStep {
    match provider {
        BridgeCloudProvider::OneDrive => WindowStep::ClickNth("Albums", 1),
        _ => WindowStep::ClickAndLeave("Music"),
    }
}

fn choose_cloud(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    sheet(renderer, name, board, fixture::folders(), &[])
}

fn choose_home(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    provider: BridgeCloudProvider,
) -> gpui::Result<CapturedShot> {
    sheet(renderer, name, board, fixture::folders(), &choose(provider))
}

fn signing_in(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    provider: BridgeCloudProvider,
) -> gpui::Result<CapturedShot> {
    let host = fixture::folders();
    host.line.hold("sign_in");
    let mut steps = choose(provider);
    steps.push(CONTINUE);
    sheet(renderer, name, board, host, &steps)
}

fn reading_folders(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    provider: BridgeCloudProvider,
) -> gpui::Result<CapturedShot> {
    let host = fixture::folders();
    host.line.hold(match provider {
        BridgeCloudProvider::OneDrive => "onedrive_root",
        _ => "dropbox_shared_folders",
    });
    let mut steps = choose(provider);
    steps.push(CONTINUE);
    sheet(renderer, name, board, host, &steps)
}

fn choose_folder(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    provider: BridgeCloudProvider,
) -> gpui::Result<CapturedShot> {
    let steps = [chosen_folder(&provider)];
    on_provider(renderer, name, board, fixture::folders(), provider, &steps)
}

fn naming_folder(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    provider: BridgeCloudProvider,
) -> gpui::Result<CapturedShot> {
    let steps = [
        WindowStep::ClickAndLeave("New folder…"),
        WindowStep::Type("bae"),
        WindowStep::Key("ctrl-a"),
    ];
    on_provider(renderer, name, board, fixture::folders(), provider, &steps)
}

fn no_folders(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    provider: BridgeCloudProvider,
) -> gpui::Result<CapturedShot> {
    let host = fixture::over(|replies| {
        replies.dropbox_folders.set((), vec![Ok(Vec::new())]);
        let music = fixture::one_drive_folder("Music").location;
        replies.onedrive_folders.set(music, vec![Ok(Vec::new())]);
    });
    on_provider(renderer, name, board, host, provider, &[])
}

/// Names a new folder and asks for it.
const MAKE_FOLDER: [WindowStep; 3] =
    [WindowStep::ClickAndLeave("New folder…"), WindowStep::Type("bae"), WindowStep::Key("enter")];

/// A library whose providers make the folder that [`MAKE_FOLDER`] names.
fn making() -> FakeBridgeHost {
    fixture::over(|replies| {
        let shared = fixture::dropbox_folder("bae");
        replies.make_dropbox_folder.set("bae".into(), vec![Ok(shared)]);
        let music = fixture::one_drive_folder("Music").location;
        let made = fixture::one_drive_folder("bae");
        replies.make_onedrive_folder.set((music, "bae".into()), vec![Ok(made)]);
    })
}

fn making_folder(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    provider: BridgeCloudProvider,
) -> gpui::Result<CapturedShot> {
    let host = making();
    host.line.hold(match provider {
        BridgeCloudProvider::OneDrive => "create_onedrive_folder",
        _ => "create_dropbox_shared_folder",
    });
    on_provider(renderer, name, board, host, provider, &MAKE_FOLDER)
}

fn folder_made(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    provider: BridgeCloudProvider,
) -> gpui::Result<CapturedShot> {
    on_provider(renderer, name, board, making(), provider, &MAKE_FOLDER)
}

fn folder_not_empty(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    provider: BridgeCloudProvider,
) -> gpui::Result<CapturedShot> {
    let host = fixture::over(|replies| {
        replies.setup = Err(fixture::refusal(BridgeStorageFailure::OwnLocationRequired));
    });
    let steps = [chosen_folder(&provider), WindowStep::ClickAndLeave("Set up")];
    on_provider(renderer, name, board, host, provider, &steps)
}

/// A library whose setup runs report `step` and wait, past their last point to stop where
/// `past_cancel` says so.
fn running(step: BridgeStorageSetupStep, past_cancel: bool) -> FakeBridgeHost {
    let host = fixture::over(|replies| {
        let progress = fixture::progress(step);
        replies.setup_report = Some(FakeSetupReport { progress, past_cancel });
    });
    host.line.hold("save_sync_config");
    host.line.hold("setup_oauth_storage");
    host
}

/// `provider`'s folder choice while the setup of the chosen folder is at `step`.
fn folder_setup(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    provider: BridgeCloudProvider,
    step: BridgeStorageSetupStep,
) -> gpui::Result<CapturedShot> {
    let past_cancel = step == BridgeStorageSetupStep::CreatingStore;
    let host = running(step, past_cancel);
    let steps = [chosen_folder(&provider), WindowStep::ClickAndLeave("Set up")];
    on_provider(renderer, name, board, host, provider, &steps)
}

/// S3's form over `host`'s library, filled in, after `then`.
fn filled_s3(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    host: FakeBridgeHost,
    then: &[WindowStep],
) -> gpui::Result<CapturedShot> {
    let steps = [FILL_S3.as_slice(), then].concat();
    on_provider(renderer, name, board, host, BridgeCloudProvider::S3, &steps)
}

fn s3(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let back_to_the_endpoint = [WindowStep::Key("shift-tab"); 4];
    filled_s3(renderer, name, board, fixture::folders(), &back_to_the_endpoint)
}

/// S3's form after core refused its setup with `failure`.
fn s3_refused(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    failure: BridgeStorageFailure,
) -> gpui::Result<CapturedShot> {
    let host = fixture::over(|replies| replies.setup = Err(fixture::refusal(failure)));
    filled_s3(renderer, name, board, host, &[WindowStep::Key("enter")])
}

/// S3's setup at `step`.
fn s3_setup(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    step: BridgeStorageSetupStep,
) -> gpui::Result<CapturedShot> {
    let past_cancel = step == BridgeStorageSetupStep::CreatingStore;
    let host = running(step, past_cancel);
    filled_s3(renderer, name, board, host, &[WindowStep::Key("enter")])
}

use BridgeCloudProvider::{Dropbox, OneDrive};
use BridgeStorageSetupStep::{CheckingLocation, Connecting, CreatingStore, ReadingAccount};

pub(super) const SCENES: [Scene<Draw>; 38] = [
    shot("gpui.settings.sync-setup.choose-cloud", choose_cloud),
    shot("gpui.settings.sync-setup.dropbox-choose-home", |r, n, b| choose_home(r, n, b, Dropbox)),
    shot("gpui.settings.sync-setup.dropbox-signing-in", |r, n, b| signing_in(r, n, b, Dropbox)),
    shot("gpui.settings.sync-setup.dropbox-reading-folders", |r, n, b| {
        reading_folders(r, n, b, Dropbox)
    }),
    shot("gpui.settings.sync-setup.dropbox-choose-folder", |r, n, b| {
        choose_folder(r, n, b, Dropbox)
    }),
    shot("gpui.settings.sync-setup.dropbox-naming-folder", |r, n, b| {
        naming_folder(r, n, b, Dropbox)
    }),
    shot("gpui.settings.sync-setup.dropbox-no-folders", |r, n, b| no_folders(r, n, b, Dropbox)),
    shot("gpui.settings.sync-setup.dropbox-making-folder", |r, n, b| {
        making_folder(r, n, b, Dropbox)
    }),
    shot("gpui.settings.sync-setup.dropbox-folder-made", |r, n, b| folder_made(r, n, b, Dropbox)),
    shot("gpui.settings.sync-setup.dropbox-folder-not-empty", |r, n, b| {
        folder_not_empty(r, n, b, Dropbox)
    }),
    shot("gpui.settings.sync-setup.dropbox-checking-folder", |r, n, b| {
        folder_setup(r, n, b, Dropbox, CheckingLocation)
    }),
    shot("gpui.settings.sync-setup.dropbox-step-1", |r, n, b| {
        folder_setup(r, n, b, Dropbox, ReadingAccount)
    }),
    shot("gpui.settings.sync-setup.dropbox-step-2", |r, n, b| {
        folder_setup(r, n, b, Dropbox, Connecting)
    }),
    shot("gpui.settings.sync-setup.dropbox-step-3", |r, n, b| {
        folder_setup(r, n, b, Dropbox, CreatingStore)
    }),
    shot("gpui.settings.sync-setup.onedrive-choose-home", |r, n, b| choose_home(r, n, b, OneDrive)),
    shot("gpui.settings.sync-setup.onedrive-signing-in", |r, n, b| signing_in(r, n, b, OneDrive)),
    shot("gpui.settings.sync-setup.onedrive-reading-folders", |r, n, b| {
        reading_folders(r, n, b, OneDrive)
    }),
    shot("gpui.settings.sync-setup.onedrive-choose-folder", |r, n, b| {
        choose_folder(r, n, b, OneDrive)
    }),
    shot("gpui.settings.sync-setup.onedrive-naming-folder", |r, n, b| {
        naming_folder(r, n, b, OneDrive)
    }),
    shot("gpui.settings.sync-setup.onedrive-no-folders", |r, n, b| no_folders(r, n, b, OneDrive)),
    shot("gpui.settings.sync-setup.onedrive-making-folder", |r, n, b| {
        making_folder(r, n, b, OneDrive)
    }),
    shot("gpui.settings.sync-setup.onedrive-folder-made", |r, n, b| folder_made(r, n, b, OneDrive)),
    shot("gpui.settings.sync-setup.onedrive-folder-not-empty", |r, n, b| {
        folder_not_empty(r, n, b, OneDrive)
    }),
    shot("gpui.settings.sync-setup.onedrive-checking-folder", |r, n, b| {
        folder_setup(r, n, b, OneDrive, CheckingLocation)
    }),
    shot("gpui.settings.sync-setup.onedrive-step-1", |r, n, b| {
        folder_setup(r, n, b, OneDrive, ReadingAccount)
    }),
    shot("gpui.settings.sync-setup.onedrive-step-2", |r, n, b| {
        folder_setup(r, n, b, OneDrive, Connecting)
    }),
    shot("gpui.settings.sync-setup.onedrive-step-3", |r, n, b| {
        folder_setup(r, n, b, OneDrive, CreatingStore)
    }),
    shot("gpui.settings.sync-setup.s3", s3),
    shot("gpui.settings.sync-setup.s3-choose-home", |renderer, name, board| {
        choose_home(renderer, name, board, BridgeCloudProvider::S3)
    }),
    shot("gpui.settings.sync-setup.s3-access-denied", |renderer, name, board| {
        s3_refused(renderer, name, board, BridgeStorageFailure::PermissionDenied)
    }),
    shot("gpui.settings.sync-setup.s3-bucket-not-empty", |renderer, name, board| {
        s3_refused(renderer, name, board, BridgeStorageFailure::OwnLocationRequired)
    }),
    shot("gpui.settings.sync-setup.s3-bucket-not-found", |renderer, name, board| {
        s3_refused(renderer, name, board, BridgeStorageFailure::ContainerNotFound)
    }),
    shot("gpui.settings.sync-setup.s3-key-not-accepted", |renderer, name, board| {
        s3_refused(renderer, name, board, BridgeStorageFailure::Authentication)
    }),
    shot("gpui.settings.sync-setup.s3-region-mismatch", |renderer, name, board| {
        s3_refused(renderer, name, board, BridgeStorageFailure::RegionMismatch)
    }),
    shot("gpui.settings.sync-setup.s3-step-1", |renderer, name, board| {
        s3_setup(renderer, name, board, BridgeStorageSetupStep::CheckingLocation)
    }),
    shot("gpui.settings.sync-setup.s3-step-2", |renderer, name, board| {
        s3_setup(renderer, name, board, BridgeStorageSetupStep::DetectingSettings)
    }),
    shot("gpui.settings.sync-setup.s3-step-3", |renderer, name, board| {
        s3_setup(renderer, name, board, BridgeStorageSetupStep::Connecting)
    }),
    shot("gpui.settings.sync-setup.s3-step-4", |renderer, name, board| {
        s3_setup(renderer, name, board, BridgeStorageSetupStep::CreatingStore)
    }),
];
