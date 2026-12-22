package fm.bae.app.ui.activity

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.viewinterop.AndroidView
import fm.bae.app.LocalBugReports
import fm.bae.app.ui.components.AndroidProgressBarView
import fm.bae.app.ui.components.MovingBar
import fm.bae.app.ui.work.countsLayout
import fm.bae.fastvalues.LatestSource

/**
 * A transfer line's bar: the share of its batch's bytes done that [share] holds, filled in the
 * accent over a track of the accent's tint, or a moving bar while there is no share to show, as the
 * line for syncing has none. Screen readers name it [description], the line's words. The bar glides
 * to each value [share] hands it, up to four a second, so arriving bytes recompose nothing.
 */
@Composable
internal fun ShareBar(
    share: LatestSource<Double>?,
    description: String,
    modifier: Modifier = Modifier,
) {
    if (share == null) {
        MovingBar(description = description, modifier = modifier.countsLayout("ShareBar"))
        return
    }
    val accent = MaterialTheme.colorScheme.primary
    val bugs = LocalBugReports.current
    AndroidView(
        modifier = modifier.fillMaxWidth().countsLayout("ShareBar"),
        factory = { context -> AndroidProgressBarView(context, bugs) },
        update = { view ->
            view.contentDescription = description
            view.applyAccent(accent)
            view.follow(share)
        },
        onRelease = { view -> view.stopFollowing() },
    )
}
