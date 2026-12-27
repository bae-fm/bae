package fm.bae.app.ui.components

import android.net.Uri
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.unit.Dp
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.work.countsLayout

/**
 * The notice Discogs' terms require next to data taken from Discogs: the [words] the terms give, as one link to [page],
 * the Discogs page that has the data, [inset] in from each side as the rows around it are: the screen's edge unless the
 * caller's block already stands in from it. A press reaches past the
 * words to a control's height and takes no layout, so the words keep their place. When no app opens the page, the
 * notice a link's row shows goes under them. With no [page] it keeps its line and shows nothing, so that what is around
 * it stays where it is. [onStage] says it is on the lightbox's dark backdrop.
 */
@Composable
fun AndroidDiscogsDataNotice(
    words: String,
    page: Uri?,
    onStage: Boolean = false,
    inset: Dp = ThemeSpace.edge,
) {
    val color = if (onStage) BaeTheme.colors.onFillSecondary else MaterialTheme.colorScheme.onSurfaceVariant
    val place = Modifier.padding(start = inset, top = ThemeSpace.compact, end = inset)
    Column(modifier = Modifier.countsLayout("AndroidDiscogsDataNotice")) {
        if (page == null) {
            Text(
                text = words,
                style = ThemeText.detail.style,
                color = color,
                modifier = place.alpha(0f).clearAndSetSemantics {},
            )
        } else {
            val pageLinks = rememberPageLinks(page)
            val url = page.toString()
            Text(
                text = words,
                style = ThemeText.detail.style,
                color = color,
                modifier = place.clickable { pageLinks.open(url) }.wholeLink(),
            )
            pageLinks.failure(url)?.let { OpenFailureNotice(it) }
        }
    }
}
