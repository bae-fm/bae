package fm.bae.app.ui.components

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.LineBreak
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import fm.bae.app.text
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.work.countsLayout

/** The picture of a page head, as the album page and the playlist page draw it. */
internal val HEAD_PICTURE_SIZE = 240.dp

/**
 * The stacked, centred head of a page about one thing, so its buttons never move with the title's length: the
 * [picture], the [title], the [byline] under it, and [actions] across the page.
 */
@Composable
internal fun AndroidPageHead(
    title: String,
    picture: @Composable () -> Unit,
    byline: @Composable () -> Unit,
    modifier: Modifier = Modifier,
    actions: @Composable () -> Unit,
) {
    Column(
        modifier = modifier.fillMaxWidth().countsLayout("AndroidPageHead"),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        picture()
        Text(
            text = title,
            style = ThemeText.hero.style.copy(lineBreak = LineBreak.Heading),
            textAlign = TextAlign.Center,
            modifier = Modifier.padding(top = ThemeSpace.group),
        )
        Box(modifier = Modifier.padding(top = ThemeSpace.inline)) { byline() }
        Column(modifier = Modifier.fillMaxWidth().padding(top = ThemeSpace.group)) { actions() }
    }
}
