//! What a release's storage offers its person, decided in SQL from where its
//! files are: a fragment every read of a release's storage state spreads.

use bae_store::{statement_rows, DbError, WriteContext};
use bae_types::release_storage::ReleaseStorageAction;

/// The storage actions a release, or every release of a selection, offers,
/// and whether the Storage Manager offers only Cancel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DbStorageActionFlags {
    pub upload: bool,
    pub pin: bool,
    pub unpin: bool,
    pub move_to_this_device: bool,
    /// Whether the Storage Manager offers only Cancel: a release is
    /// mid-transition, or its move to storage failed and cancelling ends the
    /// move.
    pub cancel_only: bool,
}

impl DbStorageActionFlags {
    /// The actions offered, in the order the screens list them.
    pub fn list(&self) -> Vec<ReleaseStorageAction> {
        [
            (self.upload, ReleaseStorageAction::Upload),
            (self.pin, ReleaseStorageAction::Pin),
            (self.unpin, ReleaseStorageAction::Unpin),
            (self.move_to_this_device, ReleaseStorageAction::MoveToThisDevice),
        ]
        .into_iter()
        .filter_map(|(offered, action)| offered.then_some(action))
        .collect()
    }
}

/// The storage actions a release offers and whether it is mid-transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DbStorageActions {
    pub offered: DbStorageActionFlags,
    /// Whether files wait to upload or a transfer runs: the release offers
    /// only cancelling then.
    pub transitioning: bool,
}

// The storage actions each release offers and whether it is mid-transition,
// by `actions_release_id`: a release mid-transition (files waiting in the
// upload queue, or its download entry running or a move to this device
// waiting) offers none. A release not in storage offers Upload while storage
// is connected, unless its move to storage failed: coven refuses another move
// until the person cancels that one. A release in storage offers Pin or Unpin
// by whether this device keeps every file, and Move to This Device. The
// computer that keeps the library offers none of these for any release, and in
// a library that a computer keeps no device offers Move to This Device. The other
// refusals are coven's to give, and the app shows its reason: a move of a file
// another device holds, or a pin or a move to this device with no storage.
// coven queues a move with no storage connected rather than refusing it, so
// the offer of Upload waits for storage.
coven::fragment!(
    ReleaseStorageActions {
        can_upload: bool,
        can_pin: bool,
        can_unpin: bool,
        can_move_to_this_device: bool,
        transitioning: bool,
        cancel_only: bool,
        actions_release_id: sql
    },
    r#"
    WITH offered AS (
        SELECT storage.release_id AS offered_release_id, storage.stored = 1 AS in_storage,
               keeper.kept_here, keeper.kept_by_a_computer,
               storage.pinned, storage.failed_move_file IS NOT NULL AS move_failed,
               storage.queued_count > 0
                   OR COALESCE(queued.state = 'active'
                               OR (queued.kind = 'move_to_this_device'
                                   AND queued.state = 'queued'), 0) AS moving
        FROM @bae_records::release_storage::ReleaseStorage AS storage
        CROSS JOIN @bae_store::network::LibraryKeeper AS keeper
        LEFT JOIN @crate::download_entry::QueuedDownloadEntry AS queued
               ON queued.release_id = storage.release_id)
    SELECT offered.offered_release_id AS actions_release_id,
           NOT offered.moving AND NOT offered.move_failed
               AND (SELECT sync.storage = 'connected' FROM coven_sync_status AS sync)
               AND NOT offered.in_storage AND NOT offered.kept_here AS can_upload,
           NOT offered.moving AND offered.in_storage AND NOT offered.pinned
               AND NOT offered.kept_here AS can_pin,
           NOT offered.moving AND offered.in_storage AND offered.pinned
               AND NOT offered.kept_here AS can_unpin,
           NOT offered.moving AND offered.in_storage
               AND NOT offered.kept_by_a_computer AS can_move_to_this_device,
           offered.moving AS transitioning,
           offered.moving OR offered.move_failed AS cancel_only
    FROM offered
"#
);

impl ReleaseStorageActions {
    /// The actions the release offers.
    pub fn actions(&self) -> DbStorageActions {
        DbStorageActions {
            offered: DbStorageActionFlags {
                upload: self.can_upload,
                pin: self.can_pin,
                unpin: self.can_unpin,
                move_to_this_device: self.can_move_to_this_device,
                cancel_only: self.cancel_only,
            },
            transitioning: self.transitioning,
        }
    }
}

// The releases of `releases`, a JSON array of ids, that offer the action
// `action` names, in the array's order. A release mid-transition offers none,
// and one whose move to storage failed offers no Upload.
coven::read!(
    ReleasesOffering(releases: String, action: String) { release: String },
    r#"
    SELECT actions.actions_release_id AS release
    FROM json_each(:releases) AS asked
    JOIN @crate::storage_actions::ReleaseStorageActions AS actions
      ON actions.actions_release_id = asked.value
    WHERE CASE :action
              WHEN 'upload' THEN actions.can_upload
              WHEN 'pin' THEN actions.can_pin
              WHEN 'unpin' THEN actions.can_unpin
              WHEN 'move_to_this_device' THEN actions.can_move_to_this_device
          END
    ORDER BY asked.key
    "#
);

/// The releases of `release_ids` that still offer `action`, in their order,
/// read in the write that runs it: a release the person confirmed can stop
/// offering the action before that write.
pub(crate) fn offering_on(
    sql: &WriteContext<'_>,
    release_ids: &[String],
    action: ReleaseStorageAction,
) -> Result<Vec<String>, DbError> {
    let statement = ReleasesOfferingParams {
        releases: serde_json::Value::from(release_ids.to_vec()).to_string(),
        action: action.key().to_string(),
    };
    Ok(statement_rows(sql, &statement)?.into_iter().map(|row| row.release).collect())
}
