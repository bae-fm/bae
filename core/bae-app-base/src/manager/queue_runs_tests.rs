//! The transfer queues as the manager's tests read them, through the queues'
//! fragments.

use super::LibraryManager;

/// What holds the upload queue back, while the queue holds a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct UploadQueueRun {
    pub(super) wait: Option<bae_records::UploadQueueWait>,
    pub(super) paused: bool,
}

/// What holds a queue that works through one release at a time back, and the
/// release it runs, while the queue holds work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ReleaseQueueRun {
    pub(super) wait: Option<bae_transfers::QueueWait>,
    pub(super) active: Option<String>,
}

/// The transfer queues that hold work, as the queues' fragments give them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ListedQueues {
    pub(super) uploads: Option<UploadQueueRun>,
    pub(super) downloads: Option<ReleaseQueueRun>,
    pub(super) outputs: Option<ReleaseQueueRun>,
}

/// Follow the upload queue, a value while it holds a file.
pub(super) fn subscribe_upload_queue_run(
    manager: &LibraryManager,
) -> coven::LiveQuery<Option<UploadQueueRun>, bae_store::DbError> {
    manager.store.subscribe(super::held_queues::HeldUploadQueueParams {}).process(|rows| {
        rows.into_iter()
            .next()
            .map(|row| Ok(UploadQueueRun { wait: row.held.wait()?, paused: row.paused }))
            .transpose()
    })
}

pub(super) async fn listed_queues(manager: &LibraryManager) -> ListedQueues {
    let uploads =
        manager.store.read_rows(super::held_queues::HeldUploadQueueParams {}).await.unwrap();
    let downloads =
        manager.store.read_rows(super::held_queues::WorkingDownloadQueueParams {}).await.unwrap();
    let outputs =
        manager.store.read_rows(super::held_queues::WorkingOutputQueueParams {}).await.unwrap();
    ListedQueues {
        uploads: uploads
            .into_iter()
            .next()
            .map(|row| UploadQueueRun { wait: row.held.wait().unwrap(), paused: row.paused }),
        downloads: downloads.into_iter().next().map(|row| ReleaseQueueRun {
            wait: row.work.wait().unwrap(),
            active: row.work.active_release().map(str::to_string),
        }),
        outputs: outputs.into_iter().next().map(|row| ReleaseQueueRun {
            wait: row.work.wait(),
            active: row.work.active_release().map(str::to_string),
        }),
    }
}
