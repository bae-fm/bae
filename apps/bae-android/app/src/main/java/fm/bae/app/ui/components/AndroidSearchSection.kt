package fm.bae.app.ui.components

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.FlowRow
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
 * A section's heading. A person's page gives its sections' [count], in tertiary text after the title, with
 * [inLibrary], how many of them the library holds, where the section also lists some it lacks. A section that lists
 * more than it shows gives [onSeeAll], which See all at the end of the heading calls. [count] and [inLibrary] are
 * read where the numbers show, so that a count that answers later runs the numbers and not the heading.
 */
@Composable
fun AndroidSearchSection(
    title: String,
    modifier: Modifier = Modifier,
    count: () -> Int? = NO_COUNT,
    inLibrary: () -> Int? = NO_COUNT,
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
        // The row measures See all first, at its own width, and the title and count share what is left: a count
        // that does not fit beside the title goes under it.
        FlowRow(
            modifier = Modifier.weight(1f),
            horizontalArrangement = Arrangement.spacedBy(ThemeSpace.inline),
        ) {
            Text(
                text = title,
                style = ThemeText.heading.style,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            SectionCount(count, inLibrary)
        }
        if (onSeeAll != null) {
            SeeAllLink(onSeeAll)
        }
    }
}

private val NO_COUNT: () -> Int? = { null }

/** The numbers after a heading's title, once the section has a count. */
@Composable
private fun SectionCount(
    count: () -> Int?,
    inLibrary: () -> Int?,
) {
    val shown = count() ?: return
    val held = inLibrary()
    val words =
        if (held == null) shown.toString() else stringResource(R.string.person_section_count_in_library, shown, held)
    Text(
        text = words,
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
