package fm.bae.app.ui.components

import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.viewinterop.AndroidView
import fm.bae.app.LocalBugReports
import fm.bae.app.ui.appearance.ThemeIcon
import fm.bae.app.ui.work.countsLayout

/**
 * The progress ring, as far across as the spinner beside small text is: it shows [content] in the accent over a
 * hairline. A followed share reaches the view from its stream, so arriving bytes recompose nothing.
 */
@Composable
fun AndroidProgressRing(
    content: RingShare,
    modifier: Modifier = Modifier,
) {
    val accent = MaterialTheme.colorScheme.primary
    val hairline = MaterialTheme.colorScheme.outlineVariant
    val bugs = LocalBugReports.current
    AndroidView(
        modifier = modifier.size(ThemeIcon.small).countsLayout("AndroidProgressRing"),
        factory = { context -> AndroidProgressRingView(context, bugs) },
        update = { view ->
            view.applyColors(accent, hairline)
            view.show(content)
        },
        onRelease = { view -> view.stopFollowing() },
    )
}
