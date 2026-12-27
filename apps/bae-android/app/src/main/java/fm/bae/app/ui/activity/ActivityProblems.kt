package fm.bae.app.ui.activity

import fm.bae.app.DisplayError
import fm.bae.app.ui.ActivityProblemId
import fm.bae.app.ui.AppProblem
import uniffi.bae_bridge_sync.BridgeSyncIndicator

/**
 * The problems the Activity sheet lists, in the order it lists them: [listed] is every one there is,
 * and [shown] the ones the person hasn't dismissed.
 */
data class ActivityProblems(
    val listed: List<ActivityProblemId>,
    val shown: List<ActivityProblemId>,
) {
    /** Something is listed that the person hasn't dismissed: the button shows a warning. */
    val needsAttention: Boolean get() = shown.isNotEmpty()
}

/**
 * The problems to list: the [app]'s own, then a failure to read sync's activity ([error]), then sync's
 * own failure from the [indicator], then a full disk that stopped a write, from the [indicator] too.
 * [dismissed] ones are listed but not shown.
 */
fun activityProblems(
    app: List<AppProblem>,
    indicator: BridgeSyncIndicator?,
    error: DisplayError?,
    dismissed: Set<ActivityProblemId>,
): ActivityProblems {
    val listed =
        app.map { it.id } +
            listOfNotNull(
                ActivityProblemId.SYNC_STATUS_UNREAD.takeIf { error != null },
                ActivityProblemId.SYNC_FAILURE.takeIf { indicator?.failure != null },
                ActivityProblemId.FULL_DISK.takeIf { indicator?.fullDisk != null },
            )
    return ActivityProblems(
        listed = listed,
        shown = listed.filter { it !in dismissed },
    )
}
