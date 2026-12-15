package fm.bae.app.ui.components

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.work.countsLayout

/**
 * A section's heading. A person's page gives its sections' [count], in tertiary text after the title, and a section
 * that lists more than it shows gives [onSeeAll], which See all at the end of the heading calls. [count] is read
 * where the number shows, so that a count that answers later runs the number and not the heading.
 */
@Composable
fun AndroidSearchSection(
    title: String,
    modifier: Modifier = Modifier,
    count: () -> Int? = NO_COUNT,
    onSeeAll: (() -> Unit)? = null,
) {
    Row(
        modifier =
            modifier
                .fillMaxWidth()
                .padding(
                    horizontal = ThemeSpace.edge,
                    vertical = ThemeSpace.related,
                ).countsLayout("AndroidSearchSection"),
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.inline),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text = title,
            style = ThemeText.heading.style,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
        SectionCount(count)
        Row(modifier = Modifier.weight(1f), horizontalArrangement = Arrangement.End) {
            if (onSeeAll != null) {
                SeeAllLink(onSeeAll)
            }
        }
    }
}

private val NO_COUNT: () -> Int? = { null }

/** The number after a heading's title, once the section has a count. */
@Composable
private fun SectionCount(count: () -> Int?) {
    val shown = count() ?: return
    Text(
        text = shown.toString(),
        style = ThemeText.heading.style.copy(fontWeight = ThemeText.body.style.fontWeight),
        color = BaeTheme.colors.textTertiary,
        modifier = Modifier.padding(start = ThemeSpace.inline).countsLayout("SectionCount"),
    )
}

/** The heading's link to every row of its section, which a screen reader reads as a link. */
@Composable
private fun SeeAllLink(onClick: () -> Unit) {
    val label = stringResource(R.string.person_see_all)
    Text(
        text = plainLink(label, tag = label, onClick = onClick),
        style = ThemeText.androidLabel.style,
        color = MaterialTheme.colorScheme.primary,
        modifier = Modifier.countsLayout("SeeAllLink"),
    )
}
