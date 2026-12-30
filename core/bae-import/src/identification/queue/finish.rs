//! What one settled answer does to the job it answered, and the import it
//! starts.

use super::*;

/// What one settled answer does to the job it answered. Returns the cover its
/// stored pick is still to get, which the queue fetches whatever became of the
/// job: the import that waits for it is decided when the fetch ends.
pub(super) async fn finish(
    context: &Context,
    queue: &mut Queue,
    mut done: Finished,
) -> Option<crate::pick_cover_fetches::RunningPickCover> {
    let mut cover = match &mut done.settled {
        Settled::Stored { cover, .. } => cover.take(),
        _ => None,
    };
    let Some(index) = queue.settling_job(&done.identity, &done.representative_key, done.run) else {
        debug!(
            "identification: {} settled for a job the queue has moved off",
            done.representative_key
        );
        // The person cancelled after the write of this run's pick had begun,
        // or asked to identify it again. A stored match still gets its cover,
        // and nothing imports it.
        if let Some(cover) = &mut cover {
            context.import.import_nothing_after(cover).await;
        }
        if matches!(done.settled, Settled::Stored { import_asked: true, .. }) {
            info!(
                "identification: the queue moved off {}'s run; the Import asked of it is dropped",
                done.representative_key
            );
        }
        return cover;
    };
    let job = queue.jobs.remove(index).expect("the located job exists");
    let marks = job.marks();
    for (key, _) in &marks {
        super::withdraw(context, key).await;
    }
    match done.settled {
        Settled::Stored { picked_unattended, import_asked, cover: _ } => {
            info!("identification: stored the verdict for {}", done.representative_key);
            // A stored row with no pick imports nothing, whoever asked.
            if cover.is_some() {
                info!("identification: fetching the cover of {}'s pick", done.representative_key);
            } else if picked_unattended {
                context
                    .import
                    .import_when_identified(&done.representative_key, import_asked, true)
                    .await;
            } else if import_asked {
                info!(
                    "identification: {} stored no pick; the Import asked of it is dropped",
                    done.representative_key
                );
            }
        }
        // Nothing was stored, and nothing runs again on its own.
        Settled::Refused | Settled::Abandoned => {
            info!("identification: {} stored no answer; its job is over", done.representative_key);
        }
        Settled::WriteFailed { error } | Settled::Unwritable { error } => {
            for (key, files) in &marks {
                super::record(
                    context,
                    "Record that a candidate's answer could not be written",
                    Some(key),
                    context
                        .import
                        .fail_identification(
                            key,
                            done.run,
                            files,
                            crate::SaveFailure::NotWritten { error: error.clone() },
                        )
                        .await,
                );
            }
        }
        Settled::Inapplicable { error } => {
            for (key, files) in &marks {
                super::record(
                    context,
                    "Record that a candidate's answer could not be read into its draft",
                    Some(key),
                    context
                        .import
                        .fail_identification(
                            key,
                            done.run,
                            files,
                            crate::SaveFailure::Inapplicable { error: error.clone() },
                        )
                        .await,
                );
            }
        }
    }
    cover
}

#[cfg(test)]
#[path = "finish_tests.rs"]
mod tests;
