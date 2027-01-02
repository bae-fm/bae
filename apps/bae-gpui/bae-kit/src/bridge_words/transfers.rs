use std::borrow::Cow;

use bae_bridge::BridgeActivityLine;
use bae_bridge_shared::{
    bridge_awaited_original_line, bridge_metadata_wait_key, bridge_original_problem_key,
    bridge_queue_wait_key, bridge_transfer_action_key, bridge_transfer_wait_key,
    bridge_upload_step_key, BridgeAwaitedOriginal, BridgeCountLabel, BridgeMetadataWait,
    BridgeOriginalProblem, BridgeQueueWait, BridgeReleaseStorageAction, BridgeTransferWait,
    BridgeUploadStep,
};
use bae_bridge_sync::{BridgeMetadataActivity, BridgeTransferBatch};
use bae_bridge_transfers::{
    BridgeDownloadKind, BridgeDownloadOp, BridgeDownloadTransferProgress,
    BridgeMoveToThisDeviceProgress, BridgeOutputOp, BridgeQueuedRelease, BridgeUploadBar,
};

use super::{BridgeText, FactList, ShownBytesProgress, ShownFileSize};
use crate::{
    strings::{Argument, DesktopTimeZone, Strings},
    LibraryHome,
};

pub struct StorageWords;

impl StorageWords {
    pub fn destination(strings: &Strings) -> Cow<'static, str> {
        text!(strings, Core, "ui.gpui.storage.destination")
    }

    pub fn queued(strings: &Strings) -> Cow<'static, str> {
        text!(strings, Core, "ui.gpui.storage.queued")
    }

    /// The words for a release that waits its turn in the download queue, as the storage chip
    /// and the file mark show it.
    pub fn queued_download(kind: BridgeDownloadKind, strings: &Strings) -> Cow<'static, str> {
        match kind {
            BridgeDownloadKind::Pin => text!(strings, Localizable, "Queued to pin"),
            BridgeDownloadKind::MoveToThisDevice => Self::queued(strings),
        }
    }

    pub fn failed(strings: &Strings) -> Cow<'static, str> {
        text!(strings, Core, "ui.gpui.storage.failed")
    }

    /// The state of a pin that waits for an original, over the line that says which.
    pub fn waiting_to_pin(strings: &Strings) -> Cow<'static, str> {
        text!(strings, Core, "ui.storage.waiting_to_pin")
    }

    pub fn count(label: &BridgeCountLabel, strings: &Strings) -> Cow<'static, str> {
        match label.key.as_str() {
            "core.queue.moving_to_this_device" => {
                text!(strings, Core, "ui.gpui.queue.moving_to_this_device", label.count)
            }
            "core.queue.queued_to_move_to_this_device" => {
                text!(strings, Core, "ui.gpui.queue.queued_to_move_to_this_device", label.count)
            }
            _ => strings.count_label(label),
        }
    }
}

pub trait StorageActionWords {
    /// The action's name, in a library kept at `home`.
    fn label(&self, home: &LibraryHome, strings: &Strings) -> Cow<'static, str>;
    fn transfer_label(&self, strings: &Strings) -> Cow<'static, str>;
}

impl StorageActionWords for BridgeReleaseStorageAction {
    fn label(&self, home: &LibraryHome, strings: &Strings) -> Cow<'static, str> {
        match self {
            Self::Upload => home.move_label(strings),
            Self::Pin => text!(strings, Localizable, "Pin"),
            Self::Unpin => text!(strings, Localizable, "Unpin"),
            Self::MoveToThisDevice => text!(strings, Core, "ui.gpui.storage.move"),
        }
    }

    fn transfer_label(&self, strings: &Strings) -> Cow<'static, str> {
        match bridge_transfer_action_key(*self).as_str() {
            "core.transfer.action.move_to_this_device" => {
                text!(strings, Core, "ui.gpui.transfer.action.move_to_this_device")
            }
            key => strings.core(key, &[]),
        }
    }
}

impl BridgeText for BridgeActivityLine {
    fn text(&self, strings: &Strings) -> String {
        let key = match self {
            Self::Uploads => "core.activity.uploading",
            Self::Pins => "core.activity.pinning",
            Self::MovingToThisDevice => "core.activity.moving_to_this_device",
            Self::SyncingChanges => "core.activity.syncing",
        };
        match key {
            "core.activity.moving_to_this_device" => {
                text!(strings, Core, "ui.gpui.activity.moving_to_this_device")
            }
            key => strings.core(key, &[]),
        }
        .into_owned()
    }
}

/// How a screen words what holds a queue back.
pub trait QueueWaitText {
    /// The wait in words. A retry's time is worded in `zone`, the device's, which is `None` when
    /// it could not be read.
    fn text(&self, strings: &Strings, zone: Option<&DesktopTimeZone>) -> String;
}

impl QueueWaitText for BridgeQueueWait {
    fn text(&self, strings: &Strings, zone: Option<&DesktopTimeZone>) -> String {
        match self {
            Self::Transfer { wait } => wait.text(strings, zone),
            Self::Computer { computer } => {
                let key = bridge_queue_wait_key(self.clone());
                strings.core(&key, &[("computer", Argument::Text(computer))]).into_owned()
            }
        }
    }
}

impl QueueWaitText for BridgeTransferWait {
    fn text(&self, strings: &Strings, zone: Option<&DesktopTimeZone>) -> String {
        let key = bridge_transfer_wait_key(self.clone());
        if let Self::Retrying { at_ms } = self {
            return retry_text(&key, *at_ms, strings, zone);
        }
        strings.core(&key, &[]).into_owned()
    }
}

/// Core's retry line `key` with the clock time `at_ms` names, worded in `zone`, the device's,
/// which is `None` when it could not be read.
fn retry_text(key: &str, at_ms: i64, strings: &Strings, zone: Option<&DesktopTimeZone>) -> String {
    match zone.and_then(|zone| strings.clock_time(at_ms, zone)) {
        Some(clock) => strings.core(key, &[("time", Argument::Text(&clock))]),
        None => text!(strings, Core, "core.error.category.internal"),
    }
    .into_owned()
}

pub trait MetadataActivityText {
    /// What the Downloading metadata line says at its end: what the downloads wait for, else how
    /// many people are done. A retry's time is worded in `zone`, as an upload's.
    fn count_text(&self, strings: &Strings, zone: Option<&DesktopTimeZone>) -> String;
}

impl MetadataActivityText for BridgeMetadataActivity {
    fn count_text(&self, strings: &Strings, zone: Option<&DesktopTimeZone>) -> String {
        let Some(wait) = self.wait else {
            let (done, total) = (self.batch.done, self.batch.total);
            return text!(strings, Core, "core.activity.metadata_people", done, total).into_owned();
        };
        let key = bridge_metadata_wait_key(wait);
        match wait {
            BridgeMetadataWait::Retrying { at_ms } => retry_text(&key, at_ms, strings, zone),
            BridgeMetadataWait::Offline | BridgeMetadataWait::MusicBrainzBusy => {
                strings.core(&key, &[]).into_owned()
            }
        }
    }
}

impl BridgeText for BridgeUploadStep {
    fn text(&self, strings: &Strings) -> String {
        strings.core(&bridge_upload_step_key(self.clone()), &[]).into_owned()
    }
}

/// The word for a release whose original this computer can't read.
impl BridgeText for BridgeOriginalProblem {
    fn text(&self, strings: &Strings) -> String {
        strings.core(&bridge_original_problem_key(*self), &[]).into_owned()
    }
}

/// The line that says which original a pin waits for, and on which computer.
impl BridgeText for BridgeAwaitedOriginal {
    fn text(&self, strings: &Strings) -> String {
        strings.message(&bridge_awaited_original_line(self)).into_owned()
    }
}

impl BridgeText for BridgeTransferBatch {
    fn text(&self, strings: &Strings) -> String {
        text!(strings, Core, "core.activity.releases_done", self.done, self.total).into_owned()
    }
}

pub trait TransferBytes {
    fn shown_bytes(&self) -> ShownBytesProgress;
}

impl TransferBytes for BridgeUploadBar {
    fn shown_bytes(&self) -> ShownBytesProgress {
        ShownBytesProgress::new(self.bytes_done, self.bytes_total)
    }
}

impl TransferBytes for BridgeDownloadTransferProgress {
    fn shown_bytes(&self) -> ShownBytesProgress {
        ShownBytesProgress::new(self.bytes_done, self.bytes_total)
    }
}

impl TransferBytes for BridgeMoveToThisDeviceProgress {
    fn shown_bytes(&self) -> ShownBytesProgress {
        ShownBytesProgress::new(self.bytes_done, self.bytes_total)
    }
}

pub trait MoveFileBytes {
    fn shown_file_bytes(&self) -> Option<ShownBytesProgress>;
}

impl MoveFileBytes for BridgeMoveToThisDeviceProgress {
    fn shown_file_bytes(&self) -> Option<ShownBytesProgress> {
        self.file.map(|file| ShownBytesProgress::new(file.bytes_done, file.bytes_total))
    }
}

pub trait DownloadWords {
    fn title_text(&self, strings: &Strings) -> Cow<'_, str>;
    fn detail_text(&self, strings: &Strings) -> String;
}

impl DownloadWords for BridgeDownloadOp {
    fn title_text(&self, strings: &Strings) -> Cow<'_, str> {
        queued_release_title(self.release.as_ref(), strings)
    }

    fn detail_text(&self, strings: &Strings) -> String {
        queued_files_text(self.file_count, self.total_size, None, strings)
    }
}

/// A queued release's file count and total size, with what else its row says of it.
pub fn queued_files_text(
    file_count: u64,
    total_size: u64,
    more: Option<&str>,
    strings: &Strings,
) -> String {
    let files = text!(strings, Localizable, "%llu files", file_count);
    let size = ShownFileSize::new(total_size).text(strings);
    FactList::joined([Some(files.as_ref()), Some(size.as_str()), more], strings)
}

pub trait OutputWords {
    fn title_text(&self, strings: &Strings) -> Cow<'_, str>;
}

impl OutputWords for BridgeOutputOp {
    fn title_text(&self, strings: &Strings) -> Cow<'_, str> {
        queued_release_title(self.release.as_ref(), strings)
    }
}

/// How a screen words a download that waits its turn.
pub trait DownloadKindWords {
    fn queued_label(&self, strings: &Strings) -> Cow<'static, str>;
}

impl DownloadKindWords for BridgeDownloadKind {
    fn queued_label(&self, strings: &Strings) -> Cow<'static, str> {
        match self {
            Self::Pin => text!(strings, Localizable, "Queued to pin"),
            Self::MoveToThisDevice => StorageWords::queued(strings),
        }
    }
}

fn queued_release_title<'a>(
    release: Option<&'a BridgeQueuedRelease>,
    strings: &Strings,
) -> Cow<'a, str> {
    match release {
        Some(release) => Cow::Borrowed(&release.title),
        None => text!(strings, Core, "core.queue.release_missing"),
    }
}
