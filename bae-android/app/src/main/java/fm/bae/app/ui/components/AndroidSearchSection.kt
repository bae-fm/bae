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
import androidx.compose.ui.text.LinkAnnotation
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLinkStyles
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.withLink
import fm.bae.app.R
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.work.countsLayout

/**
 * A section's heading. A person's page gives its sections' [count], in tertiary text after the title, and a section
 * that lists more than it shows gives [onSeeAll], which See all at the end of the heading calls.
 */
@Composable
fun AndroidSearchSection(
    title: String,
    modifier: Modifier = Modifier,
    count: Int? = null,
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
        if (count != null) {
            Text(
                text = count.toString(),
                style = ThemeText.heading.style.copy(fontWeight = ThemeText.body.style.fontWeight),
                color = BaeTheme.colors.textTertiary,
                modifier = Modifier.padding(start = ThemeSpace.inline),
            )
        }
        Row(modifier = Modifier.weight(1f), horizontalArrangement = Arrangement.End) {
            if (onSeeAll != null) {
                SeeAllLink(onSeeAll)
            }
        }
    }
}

/** The heading's link to every row of its section, which a screen reader reads as a link. */
@Composable
private fun SeeAllLink(onClick: () -> Unit) {
    val label = stringResource(R.string.person_see_all)
    val link =
        LinkAnnotation.Clickable(
            tag = label,
            styles = TextLinkStyles(style = SpanStyle(textDecoration = TextDecoration.None)),
            linkInteractionListener = { onClick() },
        )
    Text(
        text = buildAnnotatedString { withLink(link) { append(label) } },
        style = ThemeText.androidLabel.style,
        color = MaterialTheme.colorScheme.primary,
        modifier = Modifier.countsLayout("SeeAllLink"),
    )
}
