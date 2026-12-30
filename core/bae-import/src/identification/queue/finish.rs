//! What one settled answer does to the job it answered, and the import it
//! starts.

use super::*;

/// What one settled answer does to the job it answered. The cover its stored
/// pick is still to get is fetched in `fetching`, whatever became of the job:
/// the import that waits for it is decided when the fetch ends.
pub(super) async fn finish(
    context: &Context,
    queue: &mut Queue,
    fetch_token: &CancellationToken,
    fetching: &mut JoinSet<()>,
    answered: AnsweredRun,
    mut settled: Settled,
) {
    let cover = match &mut settled {
        Settled::Stored { cover, .. } => cover.take(),
        _ => None,
    };
    let Some(index) =
        queue.settling_job(&answered.identity, &answered.representative_key, answered.run)
    else {
        debug!(
            "identification: {} settled for a job the queue has moved off",
            answered.representative_key
        );
        // The person cancelled after the write of this run's pick had begun,
        // asked to identify it again, or asked to import it. A stored match
        // still gets its cover, and the setting imports nothing after it: the
        // write that moved the job off dropped or kept an Import.
        if let Some(mut cover) = cover {
            cover.keep_setting_from_importing();
            fetch_cover(context, fetch_token, fetching, cover);
        }
        if matches!(settled, Settled::Stored { import_asked: true, .. }) {
            info!(
                "identification: the queue moved off {}'s run; the Import asked of it is dropped",
                answered.representative_key
            );
        }
        // An answer the write stored is checked whoever cancelled its job.
        if matches!(settled, Settled::Stored { check_owed: true, .. }) {
            checks::join(context, queue, &answered.representative_key).await;
        }
        return;
    };
    // A combine or a separation replaced the run's release, or a person asked
    // to import it, before the queue heard so: the release leaves the job, and
    // the rest wait for a run of their own.
    if matches!(settled, Settled::RunEnded) {
        queue.leave_job(context, index, &answered.representative_key, true).await;
        return;
    }
    // An answer that did not land fails the identification of the whole job,
    // in one write, before the job is let go: where that write finds the run
    // ended, the rest of the job still waits.
    if let Some(failure) = settled.save_failure() {
        let representative = &answered.representative_key;
        let members = queue.jobs[index].marks();
        let written = context
            .import
            .fail_identification_job(answered.run, representative, members, failure)
            .await;
        match written {
            Ok(true) => {}
            Ok(false) => {
                run_ended(representative, settled);
                queue.leave_job(context, index, representative, true).await;
                return;
            }
            Err(error) => super::record(
                context,
                "Record that a job's answer could not be written",
                Some(representative),
                Err(error),
            ),
        }
    }
    let job = queue.jobs.remove(index).expect("the located job exists");
    let marks = job.marks();
    for (key, _) in &marks {
        super::withdraw(context, key).await;
    }
    match settled {
        Settled::Stored { picked_unattended, import_asked, cover: _, check_owed } => {
            info!("identification: stored the verdict for {}", answered.representative_key);
            // A stored row with no pick imports nothing, whoever asked.
            if cover.is_some() {
                info!(
                    "identification: fetching the cover of {}'s pick",
                    answered.representative_key
                );
            } else if picked_unattended && !check_owed {
                context
                    .import
                    .import_when_identified(&answered.representative_key, import_asked, true)
                    .await;
            } else if import_asked {
                info!(
                    "identification: {} stored no pick; the Import asked of it is dropped",
                    answered.representative_key
                );
            }
        }
        Settled::RunEnded => unreachable!("an ended run's release left its job above"),
        // Nothing was stored, and nothing runs again on its own.
        Settled::Refused | Settled::NoWrite(NoWrite::Abandoned) => {
            info!(
                "identification: {} stored no answer; its job is over",
                answered.representative_key
            );
        }
        // Recorded above.
        Settled::WriteFailed { .. }
        | Settled::NoWrite(
            NoWrite::Missing { .. } | NoWrite::Unwritable { .. } | NoWrite::Inapplicable { .. },
        ) => {}
    }
    if let Some(cover) = cover {
        fetch_cover(context, fetch_token, fetching, cover);
    }
    // The check of a stored answer joins its queue, and so does the one an
    // earlier answer is still owed where this run stored none.
    for (key, _) in &marks {
        checks::join(context, queue, key).await;
    }
}

#[cfg(test)]
#[path = "finish_tests.rs"]
mod tests;
