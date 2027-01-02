//! What one settled answer leaves the queue to do, and the import it starts.

use super::*;

/// What one settled answer leaves the queue to do. Its settle wrote where its
/// candidate and the copies that waited for it stand. The cover its stored
/// pick is still to get is fetched whatever became of the run: the import that
/// waits for it is decided when the fetch ends.
pub(super) async fn finish(
    context: &Context,
    queue: &mut Queue,
    answered: AnsweredRun,
    settled: Settled,
) {
    let AnsweredRun { key, files, run } = answered;
    queue.look_for_covers |= matches!(settled, Settled::Stored { cover_to_fetch: true, .. });
    let Some(index) = queue.index_of(run) else {
        debug!("identification: {key} settled for a run the queue has dropped");
        // The person cancelled after the write of this run's pick had begun,
        // asked to identify it again, or asked to import it. A stored match
        // still gets its cover, and the write that ended the run says in the
        // cover's row what may import it.
        if matches!(settled, Settled::Stored { import_asked: true, .. }) {
            info!("identification: {key} is past its run; the Import asked of it is dropped");
        }
        // An answer the write stored is checked whoever cancelled its run.
        if matches!(settled, Settled::Stored { check_owed: true, .. }) {
            checks::join(context, queue, &key).await;
        }
        return;
    };
    queue.runs.remove(index);
    queue.look_for_waiting = true;
    match settled {
        Settled::Stored { picked_unattended, import_asked, cover_to_fetch, check_owed } => {
            info!("identification: stored the verdict for {key}");
            // A stored row with no pick imports nothing, whoever asked.
            if cover_to_fetch {
                info!("identification: fetching the cover of {key}'s pick");
            } else if picked_unattended && !check_owed {
                context.import.import_when_identified(&key, import_asked, true).await;
            } else if import_asked {
                info!("identification: {key} stored no pick; the Import asked of it is dropped");
            }
        }
        // Nothing was stored, and nothing runs again on its own.
        Settled::Refused | Settled::NoWrite(NoWrite::Abandoned) => {
            info!("identification: {key} stored no answer; its identification is over");
        }
        // The settle recorded or logged what happened.
        Settled::RunEnded
        | Settled::WriteFailed { .. }
        | Settled::NoWrite(
            NoWrite::Missing { .. } | NoWrite::Unwritable { .. } | NoWrite::Inapplicable { .. },
        ) => {}
    }
    // The check of a stored answer joins its queue, and so does the one an
    // earlier answer is still owed where this run stored none.
    checks::join_files(context, queue, &files.content_hash).await;
}

#[cfg(test)]
#[path = "finish_tests.rs"]
mod tests;
