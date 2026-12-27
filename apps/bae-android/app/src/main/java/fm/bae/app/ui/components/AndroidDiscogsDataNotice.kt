package fm.bae.app.ui.components

import android.net.Uri
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.work.countsLayout

/**
 * The notice Discogs' terms require next to data taken from Discogs: the [words] the terms give, as one link to [page],
 * the Discogs page that has the data, in from the screen's edge as the rows around it are. A press reaches past the
 * words to a control's height and takes no layout, so the words keep their place. When no app opens the page, the
 * notice a link's row shows goes under them.
 */
@Composable
fun AndroidDiscogsDataNotice(
    words: String,
    page: Uri,
    modifier: Modifier = Modifier,
) {
    val pageLinks = rememberPageLinks(page)
    val url = page.toString()
    Column(modifier = modifier.countsLayout("AndroidDiscogsDataNotice")) {
        Text(
            text = words,
            style = ThemeText.detail.style,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            modifier =
                Modifier
                    .padding(start = ThemeSpace.edge, top = ThemeSpace.compact, end = ThemeSpace.edge)
                    .clickable { pageLinks.open(url) }
                    .wholeLink(),
        )
        pageLinks.failure(url)?.let { OpenFailureNotice(it) }
    }
}
