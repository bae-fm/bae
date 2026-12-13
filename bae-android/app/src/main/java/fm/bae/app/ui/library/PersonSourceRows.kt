package fm.bae.app.ui.library

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.LocalPrimaryFill
import fm.bae.app.ui.appearance.ThemeRadius
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidMenuEntry
import fm.bae.app.ui.components.AndroidSpinner
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_people.BridgePersonSource

/** A source's row while it asks. */
@Composable
internal fun AskingRow(source: BridgePersonSource) {
    SourceRow(title = source.siteName(), checked = false, enabled = false, onClick = {
    }, modifier = Modifier.countsLayout("AskingRow")) {
        // The board draws the waiting ring in the row's secondary text, with an inline space above and below.
        AndroidSpinner(modifier = Modifier.padding(vertical = ThemeSpace.inline), color = LocalContentColor.current)
    }
}

/** A source's row with the [value] it gives, which a pick takes. */
@Composable
internal fun GivesRow(
    source: BridgePersonSource,
    checked: Boolean,
    value: String,
    onClick: () -> Unit,
) {
    SourceRow(
        title = source.siteName(),
        checked = checked,
        enabled = true,
        onClick = onClick,
        modifier = Modifier.countsLayout("GivesRow"),
    ) {
        Text(text = value, style = ThemeText.detail.style)
    }
}

/** A source's row when it has nothing for [field]. */
@Composable
internal fun NothingRow(
    source: BridgePersonSource,
    field: EditField,
) {
    SourceRow(
        title = source.siteName(),
        checked = false,
        enabled = false,
        onClick = {},
        unavailable = true,
        modifier = Modifier.countsLayout("NothingRow"),
    ) {
        Text(text = field.noneText(), style = ThemeText.detail.style)
    }
}

/** Discogs' row when no key is stored. */
@Composable
internal fun NeedsKeyRow(source: BridgePersonSource) {
    SourceRow(
        title = source.siteName(),
        checked = false,
        enabled = false,
        onClick = {},
        unavailable = true,
        modifier = Modifier.countsLayout("NeedsKeyRow"),
    ) {
        Text(stringResource(R.string.person_edit_source_needs_key), style = ThemeText.detail.style)
    }
}

/** The words a menu row shows for a source with nothing for this field. */
@Composable
internal fun EditField.noneText(): String =
    stringResource(
        when (this) {
            EditField.NAME -> R.string.person_edit_none_name
            EditField.BIO -> R.string.person_edit_none_bio
            EditField.LINKS -> R.string.person_edit_none_links
        },
    )

/**
 * One source's row: its name, with a ✓ and the selection fill when its value is the field's, over what it says. A
 * source with nothing to give ([unavailable]) is in tertiary text; a row that waits for its source stays in full text.
 */
@Composable
private fun SourceRow(
    title: String,
    checked: Boolean,
    enabled: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    unavailable: Boolean = false,
    says: @Composable () -> Unit,
) {
    val tertiary = BaeTheme.colors.textTertiary
    AndroidMenuEntry(
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(ThemeSpace.line)) {
                val titleColor = if (unavailable) tertiary else LocalContentColor.current
                Text(text = if (checked) "✓ $title" else title, style = ThemeText.heading.style, color = titleColor)
                val secondary = if (unavailable) tertiary else MaterialTheme.colorScheme.onSurfaceVariant
                CompositionLocalProvider(LocalContentColor provides secondary) { says() }
            }
        },
        onClick = onClick,
        enabled = enabled,
        dimmed = false,
        contentPadding = PaddingValues(horizontal = ThemeSpace.related, vertical = ThemeSpace.compact),
        modifier =
            modifier
                .then(
                    if (checked) {
                        Modifier.clip(RoundedCornerShape(ThemeRadius.control)).background(LocalPrimaryFill.current)
                    } else {
                        Modifier
                    },
                ).countsLayout("SourceRow"),
    )
}
