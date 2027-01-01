//! Where each release's files are on this device: the `release_storage`
//! table, which triggers keep from the release's files, coven's records of
//! them, pins and the upload queue.

use crate::unavailable_originals::unavailable_of_json;
use crate::ReleaseStorageState;

// Each release's storage row, and what a read says from it:
//
// - `pinned`: this device keeps every file of the release pinned and whole.
//   Its pinned count, which local triggers keep from the pins coven's
//   `coven_pins` lists as kept, has reached its file count.
// - `waiting_files`, `sending_files` and `stored_files`: of the release's
//   files, how many are queued and only wait, how many this process is
//   sending now, and how many are not queued. How far the files being sent
//   have got is the release's transfer.
// - `bytes_stored`: the release's whole size less the sizes of its files
//   still queued to upload.
// - `elsewhere`: the JSON text `null` when no other device alone holds an
//   audio file of the release, and otherwise a JSON array of the device the
//   row names as holding one, in hex, and coven's registration of it: its
//   name, its state, whether a member removed its person from the library and
//   whether it is this device, or `null` when coven registers no such device.
// - `kept_here`: whether this computer keeps the library, so that the
//   release's files are on it unless another device alone holds them.
// - `unavailable`: the JSON text `null` when this computer can read each of the
//   release's originals, and otherwise a JSON array of what is wrong with the
//   first one it can't read, by name, that file's name, and how many of the
//   release's files have that problem.
coven::fragment!(
    ReleaseStorage complete {
        pinned: bool,
        waiting_files: i64,
        sending_files: i64,
        stored_files: i64,
        bytes_stored: i64,
        elsewhere: String,
        kept_here: bool,
        unavailable: String,
    },
    r#"
    SELECT kept.release_id, kept.file_count, kept.total_size, kept.stored,
           kept.queued_count, kept.first_queued_position, kept.failed_move_file,
           kept.failed_move_cause, kept.missing_original_file,
           kept.audio_elsewhere_device,
           (kept.file_count > 0 AND kept.pinned_count = kept.file_count) AS pinned,
           kept.queued_count - COALESCE((
               SELECT sending.files
               FROM @crate::records::queued_uploads::ReleaseSending AS sending
               WHERE sending.release_id = kept.release_id), 0) AS waiting_files,
           COALESCE((
               SELECT sending.files
               FROM @crate::records::queued_uploads::ReleaseSending AS sending
               WHERE sending.release_id = kept.release_id), 0) AS sending_files,
           kept.file_count - kept.queued_count AS stored_files,
           kept.total_size - COALESCE((
               SELECT SUM(coven.size)
               FROM @crate::records::spread_fragments::ReleaseFileRow AS file
               JOIN coven_upload_queue AS queued ON queued.file = file.stored_file
               JOIN coven_files AS coven ON coven.id = file.stored_file
               WHERE file.release_id = kept.release_id), 0) AS bytes_stored,
           CASE WHEN kept.audio_elsewhere_device IS NULL THEN 'null'
                ELSE json_array(hex(kept.audio_elsewhere_device), json((
                    SELECT json_array(device.name, device.state, member.removed, device.is_self)
                    FROM coven_devices AS device
                    JOIN coven_members AS member ON member.member = device.member
                    WHERE device.device = kept.audio_elsewhere_device)))
           END AS elsewhere,
           EXISTS (
               SELECT 1 FROM @bae_store::network::LibraryKeeper AS keeper
               WHERE keeper.kept_here) AS kept_here,
           COALESCE((
               SELECT json_array(first.problem, first.original_filename, (
                   SELECT COUNT(*)
                   FROM @crate::unavailable_originals::UnavailableReleaseFile AS alike
                   WHERE alike.release_id = first.release_id AND alike.problem = first.problem))
               FROM @crate::unavailable_originals::UnavailableReleaseFile AS first
               WHERE first.release_id = kept.release_id
               ORDER BY first.original_filename COLLATE natural_order, first.file_id
               LIMIT 1), 'null') AS unavailable
    FROM release_storage AS kept
"#
);

// What a release's storage read and the album page take of its storage row:
// whether it is in storage and pinned, its files in the upload queue, its
// failed move, the other device its audio is on, whether this computer keeps
// the library and the originals it can't read (see [`ReleaseStorage`]).
coven::fragment!(
    ReleaseBandStorage complete {
        pinned: bool,
        waiting_files: i64,
        sending_files: i64,
        stored_files: i64,
        elsewhere: String,
        kept_here: bool,
        unavailable: String,
    },
    r#"
    SELECT storage.release_id, storage.stored, storage.pinned, storage.queued_count,
           storage.waiting_files, storage.sending_files, storage.stored_files,
           storage.failed_move_file, storage.failed_move_cause,
           storage.missing_original_file, storage.elsewhere, storage.kept_here,
           storage.unavailable
    FROM @crate::release_storage::ReleaseStorage AS storage
"#
);

// Each release whose own files wait in this device's upload queue, with its
// first file's place in the queue.
#[cfg(any(test, feature = "test-utils"))]
coven::fragment!(
    QueuedReleases { first_queued_position: sql, release_id: sql },
    r#"
    SELECT storage.release_id, storage.first_queued_position
    FROM release_storage AS storage
    WHERE storage.first_queued_position IS NOT NULL
"#
);

// The storage columns of the release `:release` that the album page reads.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    ShownStorage(release: String),
    r#"
    SELECT storage.*
    FROM @crate::release_storage::ReleaseBandStorage AS storage
    WHERE storage.release_id = :release
"#
);

/// The other device `release`'s audio is on, as the album page reads it from
/// `store`; `None` when the release plays here.
#[cfg(any(test, feature = "test-utils"))]
pub async fn shown_other_device_for_test(
    store: &bae_store::Store,
    release: &str,
) -> Result<Option<bae_store::OtherDevice>, bae_store::DbError> {
    let statement = ShownStorageParams { release: release.to_string() };
    other_device_of(store.read(move |sql| Ok(sql.reads(&statement)?)).await?)
}

/// Follow the other device `release`'s audio is on, as the album page reads
/// it from `store`.
#[cfg(any(test, feature = "test-utils"))]
pub fn subscribe_shown_other_device_for_test(
    store: &bae_store::Store,
    release: &str,
) -> coven::LiveQuery<Option<bae_store::OtherDevice>, bae_store::DbError> {
    store.subscribe(ShownStorageParams { release: release.to_string() }).process(other_device_of)
}

/// The other device the read of the release's one row names.
#[cfg(any(test, feature = "test-utils"))]
fn other_device_of(
    rows: Vec<ShownStorageRow>,
) -> Result<Option<bae_store::OtherDevice>, bae_store::DbError> {
    rows.into_iter().next().expect("the release").storage.other_device()
}

// The device, as coven stores it, that the release `:release`'s storage row
// names as alone holding one of its audio files.
#[cfg(test)]
coven::read!(
    AudioElsewhereDevice(release: String) {
        audio_elsewhere_device: Option<coven::DeviceId>,
    },
    r#"
    SELECT storage.audio_elsewhere_device FROM release_storage AS storage
    WHERE storage.release_id = :release
"#
);

impl ReleaseStorage {
    /// Whether this device keeps every file of the release pinned and whole.
    pub fn pinned(&self) -> bool {
        self.pinned
    }

    /// Whether the release is in storage.
    pub fn stored(&self) -> Result<bool, bae_store::DbError> {
        stored_flag(self.stored)
    }

    /// How many files the release has.
    pub fn file_count(&self) -> i64 {
        self.file_count
    }

    /// The size of every one of the release's files.
    pub fn total_size(&self) -> Result<u64, bae_store::DbError> {
        u64::try_from(self.total_size)
            .map_err(|_error| bae_store::DbError::unreadable("a release's size", self.total_size))
    }

    /// The release's failed move: the name of the file whose original changed,
    /// and the text of the error behind the failure when coven kept it; `None`
    /// while no move failed.
    pub fn failed_move(&self) -> Option<(&str, Option<&str>)> {
        failed_move(&self.failed_move_file, &self.failed_move_cause)
    }

    /// The other device the release's audio is on, as
    /// [`ReleaseBandStorage::other_device`] reads it.
    pub fn other_device(&self) -> Result<Option<bae_store::OtherDevice>, bae_store::DbError> {
        elsewhere_of_json(&self.elsewhere)
    }

    /// Where the release's files are, as [`ReleaseBandStorage::state`] reads it.
    pub fn state(&self) -> Result<ReleaseStorageState, bae_store::DbError> {
        state_of(
            self.kept_here,
            self.other_device()?,
            &self.unavailable,
            self.stored()?,
            self.pinned,
        )
    }
}

impl ReleaseBandStorage {
    /// Whether this device keeps every file of the release pinned and whole.
    pub fn pinned(&self) -> bool {
        self.pinned
    }

    /// Whether the release is in storage.
    pub fn stored(&self) -> Result<bool, bae_store::DbError> {
        stored_flag(self.stored)
    }

    /// The release's failed move, as [`ReleaseStorage::failed_move`] reads
    /// it.
    pub fn failed_move(&self) -> Option<(&str, Option<&str>)> {
        failed_move(&self.failed_move_file, &self.failed_move_cause)
    }

    /// The other device the release's audio is on; `None` when no other
    /// device alone holds an audio file of it.
    pub fn other_device(&self) -> Result<Option<bae_store::OtherDevice>, bae_store::DbError> {
        elsewhere_of_json(&self.elsewhere)
    }

    /// Where the release's files are. A release whose audio another device
    /// alone has is on that device, whoever keeps the library. Each other
    /// release has one state on the computer that keeps the library.
    pub fn state(&self) -> Result<ReleaseStorageState, bae_store::DbError> {
        state_of(
            self.kept_here,
            self.other_device()?,
            &self.unavailable,
            self.stored()?,
            self.pinned,
        )
    }
}

/// The other device a release's audio is on, from the `elsewhere` text of its
/// storage row ([`ReleaseStorage`]); `None` when no other device alone holds an
/// audio file of the release. A device that coven doesn't register, or that is
/// this device, fails the read: the storage row names only a device that
/// coven's record of a file names, and never this one, so either is a bug.
pub fn elsewhere_of_json(json: &str) -> Result<Option<bae_store::OtherDevice>, bae_store::DbError> {
    type Registration = (String, String, i64, i64);
    const COLUMN: &str = "a release's other device";
    let Some((device, registration)) =
        serde_json::from_str::<Option<(String, Option<Registration>)>>(json)
            .map_err(|error| bae_store::DbError::unreadable_json(COLUMN, json, error))?
    else {
        return Ok(None);
    };
    let fail = |cause: String| bae_store::DbError::unreadable(COLUMN, cause);
    let Some((name, state, member_removed, is_self)) = registration else {
        return Err(fail(format!(
            "the release's storage row names the device {device}, which coven doesn't register"
        )));
    };
    if is_self != 0 {
        return Err(fail(format!(
            "the release's storage row names this device, {device}, as the other device \
             that alone holds one of its audio files"
        )));
    }
    let state = state.parse().map_err(|error| fail(format!("{error}")))?;
    Ok(Some(bae_store::OtherDevice::registered(name, state, member_removed != 0)))
}

/// A storage row's `failed_move_file` and `failed_move_cause` columns as the
/// failed move they record.
fn failed_move<'row>(
    file: &'row Option<String>,
    cause: &'row Option<String>,
) -> Option<(&'row str, Option<&'row str>)> {
    Some((file.as_deref()?, cause.as_deref()))
}

/// Where a release's files are, from its storage row's columns and the other
/// device that alone has its audio (`elsewhere`), which has the files in each
/// library. The computer that keeps the library has the files of each other
/// release; on each other device they are in storage or not.
fn state_of(
    kept_here: bool,
    elsewhere: Option<bae_store::OtherDevice>,
    unavailable: &str,
    stored: bool,
    pinned: bool,
) -> Result<ReleaseStorageState, bae_store::DbError> {
    Ok(match elsewhere {
        Some(device) => ReleaseStorageState::OnOtherDevice(device),
        None if kept_here => {
            ReleaseStorageState::OnThisComputer { unavailable: unavailable_of_json(unavailable)? }
        }
        None => crate::storage_state(stored, pinned),
    })
}

/// A storage row's `stored` column as a flag.
fn stored_flag(stored: i64) -> Result<bool, bae_store::DbError> {
    match stored {
        0 => Ok(false),
        1 => Ok(true),
        other => Err(bae_store::DbError::unreadable("a release's stored flag", other)),
    }
}

/// Plant, in the library file under `directory`, the device `device` as the
/// one `release`'s storage row names as alone holding one of its audio files,
/// as damage to the row would leave it.
#[cfg(test)]
pub(crate) fn plant_audio_elsewhere_device_for_test(
    directory: &std::path::Path,
    release: &str,
    device: coven::DeviceId,
) {
    bae_store::test_fixtures::planted_damage::plant_in_library_file(
        directory,
        "release_storage",
        &format!(
            "UPDATE release_storage SET audio_elsewhere_device = x'{}' WHERE release_id = '{release}';",
            hex::encode(device.0.to_be_bytes())
        ),
    );
}

// Each release's storage row's counts as the triggers keep them, which other
// domains' tests compare to what they probe from the files themselves.
#[cfg(any(test, feature = "test-utils"))]
coven::fragment!(
    ReleaseStorageCounts complete,
    r#"
    SELECT kept.release_id, kept.file_count, kept.total_size, kept.stored,
           kept.pinned_count, kept.queued_count, kept.first_queued_position,
           kept.failed_move_file, kept.missing_original_file
    FROM release_storage AS kept
"#
);

#[cfg(test)]
#[path = "release_storage_tests.rs"]
mod tests;
