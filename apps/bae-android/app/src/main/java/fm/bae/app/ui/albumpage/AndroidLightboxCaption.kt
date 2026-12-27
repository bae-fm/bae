package fm.bae.app.ui.albumpage

import android.net.Uri
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidDiscogsDataNotice
import fm.bae.app.ui.work.countsLayout

/**
 * The line for Discogs' data notice under the caption of a gallery with a Discogs picture, which the gallery keeps
 * under each of its pictures: the notice's [words], and the [page] it opens, none while the shown picture is from
 * elsewhere.
 */
data class LightboxDiscogsLine(
    val words: String,
    val page: Uri?,
)

/**
 * The lightbox's caption on the dark backdrop: the shown picture's [label] on one line, centred, and under it the
 * [discogs] line when the gallery has one. The strip under it names the picture's source.
 */
@Composable
fun AndroidLightboxCaption(
    label: String,
    discogs: LightboxDiscogsLine?,
    modifier: Modifier = Modifier,
) {
    Column(
        modifier =
            modifier
                .fillMaxWidth()
                .padding(bottom = ThemeSpace.compact)
                .countsLayout("AndroidLightboxCaption"),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Text(
            text = label,
            style = ThemeText.body.style,
            color = BaeTheme.colors.onFill,
            textAlign = TextAlign.Center,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier =
                Modifier
                    .fillMaxWidth()
                    .padding(start = ThemeSpace.edge, top = ThemeSpace.related, end = ThemeSpace.edge),
        )
        discogs?.let { AndroidDiscogsDataNotice(words = it.words, page = it.page, onStage = true) }
    }
}
