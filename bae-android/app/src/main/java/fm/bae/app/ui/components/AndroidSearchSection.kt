package fm.bae.app.ui.components

import androidx.compose.foundation.clickable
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
import androidx.compose.ui.semantics.Role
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
internal fun AndroidSearchSection(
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
                style = ThemeText.heading.style,
                color = BaeTheme.colors.textTertiary,
            )
        }
        Row(modifier = Modifier.weight(1f), horizontalArrangement = Arrangement.End) {
            if (onSeeAll != null) {
                Text(
                    text = stringResource(R.string.person_see_all),
                    style = ThemeText.detail.style,
                    color = MaterialTheme.colorScheme.primary,
                    modifier = Modifier.clickable(role = Role.Button, onClick = onSeeAll),
                )
            }
        }
    }
}
