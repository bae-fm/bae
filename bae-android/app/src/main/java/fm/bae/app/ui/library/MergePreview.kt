package fm.bae.app.ui.library

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.ThemeRadius
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import uniffi.bae_bridge.BridgeImageRef

/** The side of the picture on a person's card in the merge preview. */
private val CARD_PICTURE = 28.dp

/** One person of the merge preview: their picture, their name and the names of the sections their page has. */
internal class MergeCardShown(
    val name: String,
    val picture: BridgeImageRef?,
    val sections: List<String>,
)

/**
 * What a merge shows before it merges: the two people side by side, each with its picture and the sections its page
 * has, a plus between them, an arrow, then the one page they become, outlined in the accent, with every section of
 * both.
 */
@Composable
internal fun MergePreview(
    first: MergeCardShown,
    second: MergeCardShown,
    merged: MergeCardShown,
    modifier: Modifier = Modifier,
) {
    Column(modifier = modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(ThemeSpace.compact)) {
        Row(
            modifier = Modifier.height(IntrinsicSize.Min),
            horizontalArrangement = Arrangement.spacedBy(ThemeSpace.related),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            MergeCard(first, accent = false, modifier = Modifier.weight(1f))
            Text(text = "+", color = BaeTheme.colors.textTertiary, style = ThemeText.body.style)
            MergeCard(second, accent = false, modifier = Modifier.weight(1f))
        }
        Text(
            text = "↓",
            color = BaeTheme.colors.textTertiary,
            style = ThemeText.body.style,
            modifier = Modifier.align(Alignment.CenterHorizontally),
        )
        MergeCard(merged, accent = true, modifier = Modifier.fillMaxWidth())
    }
}

@Composable
private fun MergeCard(
    card: MergeCardShown,
    accent: Boolean,
    modifier: Modifier = Modifier,
) {
    val shape = RoundedCornerShape(ThemeRadius.card)
    Column(
        modifier =
            modifier
                .background(BaeTheme.surfaces.well, shape)
                .then(if (accent) Modifier.border(1.5.dp, MaterialTheme.colorScheme.primary, shape) else Modifier)
                .padding(horizontal = ThemeSpace.inline, vertical = ThemeSpace.related),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.compact),
    ) {
        Row(
            horizontalArrangement = Arrangement.spacedBy(ThemeSpace.related),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            PersonPicture(picture = card.picture, size = CARD_PICTURE)
            Text(
                text = card.name,
                style = ThemeText.strong.style,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
        Column(verticalArrangement = Arrangement.spacedBy(ThemeSpace.hairline)) {
            for (section in card.sections) {
                Text(text = section, style = ThemeText.detail.style, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
    }
}
