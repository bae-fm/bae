package fm.bae.app.ui.albumpage

import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.work.countsLayout

/**
 * The lightbox's caption on the dark backdrop: the shown picture's [label] on one line, centred. The strip under it
 * names the picture's source.
 */
@Composable
fun AndroidLightboxCaption(
    label: String,
    modifier: Modifier = Modifier,
) {
    Text(
        text = label,
        style = ThemeText.body.style,
        color = BaeTheme.colors.onFill,
        textAlign = TextAlign.Center,
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
        modifier =
            modifier
                .fillMaxWidth()
                .padding(
                    PaddingValues(
                        start = ThemeSpace.edge,
                        top = ThemeSpace.related,
                        end = ThemeSpace.edge,
                        bottom = ThemeSpace.compact,
                    ),
                ).countsLayout("AndroidLightboxCaption"),
    )
}
