package fm.bae.app.ui.activity

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.viewinterop.AndroidView
import fm.bae.app.LocalBugReports
import fm.bae.app.ui.components.AndroidProgressBarView
import fm.bae.app.ui.work.countsLayout

/**
 * A transfer line's bar: the share of its work done that [share] gives, filled in the accent over a
 * track of the accent's tint. Screen readers name it [description], the line's words. A followed bar glides
 * to each value its stream hands it, up to four a second, so arriving bytes recompose nothing.
 */
@Composable
internal fun ShareBar(
    share: TransferShare,
    description: String,
    modifier: Modifier = Modifier,
) {
    val accent = MaterialTheme.colorScheme.primary
    val bugs = LocalBugReports.current
    AndroidView(
        modifier = modifier.fillMaxWidth().countsLayout("ShareBar"),
        factory = { context -> AndroidProgressBarView(context, bugs) },
        update = { view ->
            view.contentDescription = description
            view.applyAccent(accent)
            when (share) {
                is TransferShare.Followed -> {
                    view.movesWithoutShare = false
                    view.follow(share.source)
                }

                is TransferShare.FollowedOrMoving -> {
                    view.movesWithoutShare = true
                    view.follow(share.source)
                }

                is TransferShare.Fixed -> {
                    view.movesWithoutShare = false
                    view.stopFollowing()
                    view.showFraction(share.share.toFloat())
                }
            }
        },
        onRelease = { view -> view.stopFollowing() },
    )
}
