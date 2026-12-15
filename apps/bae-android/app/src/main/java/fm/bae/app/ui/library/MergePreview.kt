package fm.bae.app.ui.library

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import fm.bae.app.countText
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.ThemeRadius
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.PersonPicture
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_shared.BridgeImageRef

/** The side of the picture on a person's card in the merge preview. */
private val CARD_PICTURE = 28.dp

/**
 * One person of the merge preview: their picture, their name and the sections their page has, each with its count.
 * A card whose values stand is skipped as the other choice of name changes the merged one.
 */
@Immutable
data class MergeCardShown(
    val name: String,
    val picture: BridgeImageRef?,
    val sections: List<MergeLine>,
)

/** One section line of a card: the section's name and how many it lists. */
data class MergeLine(
    val name: String,
    val count: Int,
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
    Column(
        modifier = modifier.fillMaxWidth().countsLayout("MergePreview"),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.compact),
    ) {
        Row(
            modifier = Modifier.height(IntrinsicSize.Min),
            horizontalArrangement = Arrangement.spacedBy(ThemeSpace.related),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            MergeCard(first, accent = false, modifier = Modifier.weight(1f).fillMaxHeight())
            MergeSign("+")
            MergeCard(second, accent = false, modifier = Modifier.weight(1f).fillMaxHeight())
        }
        MergeSign("↓", modifier = Modifier.align(Alignment.CenterHorizontally))
        MergeCard(merged, accent = true, modifier = Modifier.fillMaxWidth())
    }
}

/** A sign between the cards, which TalkBack skips. */
@Composable
private fun MergeSign(
    sign: String,
    modifier: Modifier = Modifier,
) {
    Text(
        text = sign,
        color = BaeTheme.colors.textTertiary,
        style = ThemeText.body.style,
        modifier = modifier.clearAndSetSemantics {}.countsLayout("MergeSign"),
    )
}

@OptIn(ExperimentalLayoutApi::class)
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
                .padding(horizontal = ThemeSpace.inline, vertical = ThemeSpace.related)
                .countsLayout("MergeCard"),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.compact),
    ) {
        Row(
            horizontalArrangement = Arrangement.spacedBy(ThemeSpace.related),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            PersonPicture(picture = card.picture, size = CARD_PICTURE, onWell = true)
            Text(
                text = card.name,
                color = MaterialTheme.colorScheme.onSurface,
                style = ThemeText.detail.style.copy(fontWeight = ThemeText.strong.style.fontWeight),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
        if (accent) {
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(ThemeSpace.group),
                verticalArrangement = Arrangement.spacedBy(ThemeSpace.hairline),
            ) { card.sections.forEach { MergeLineText(it) } }
        } else {
            Column(verticalArrangement = Arrangement.spacedBy(ThemeSpace.hairline)) {
                card.sections.forEach { MergeLineText(it) }
            }
        }
    }
}

/** A section's name, then its count in tertiary text. */
@Composable
private fun MergeLineText(line: MergeLine) {
    Row(
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.compact),
        modifier = Modifier.countsLayout("MergeLineText"),
    ) {
        Text(text = line.name, style = ThemeText.detail.style, color = MaterialTheme.colorScheme.onSurfaceVariant)
        val count = LocalContext.current.countText(line.count)
        Text(text = count, style = ThemeText.detail.style, color = BaeTheme.colors.textTertiary)
    }
}
