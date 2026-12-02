package fm.bae.app.ui.library

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.namesLine
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidMenuEntry
import fm.bae.app.ui.components.AndroidSpinner
import uniffi.bae_bridge.BridgeFetchedSource
import uniffi.bae_bridge.BridgePersonSource
import uniffi.bae_bridge.BridgePersonSources
import uniffi.bae_bridge.BridgeSourceState
import uniffi.bae_bridge.BridgeSourceValues

/** The fields of the editor that take a value from a source's menu. */
internal enum class EditField { NAME, BIO, LINKS }

/** What a source says for a field: the text of a name or a bio, or the addresses of links. */
internal sealed interface SourceValue {
    class Text(
        val text: String,
    ) : SourceValue

    class Urls(
        val urls: List<String>,
    ) : SourceValue
}

/** The value a source gives [field], in the library language [language]; none when it has nothing for it. */
internal fun BridgeSourceValues.valueFor(
    field: EditField,
    language: String?,
): SourceValue? =
    when (field) {
        EditField.NAME -> {
            name?.let { SourceValue.Text(it) }
        }

        EditField.BIO -> {
            bios.firstOrNull { it.language == language }?.let { SourceValue.Text(it.text) }
        }

        EditField.LINKS -> {
            links
                .filter { it.language == null || it.language == language }
                .map { it.url }
                .takeIf { it.isNotEmpty() }
                ?.let { SourceValue.Urls(it) }
        }
    }

/** The source a fetched source stands for in a stored value; Wikimedia Commons gives pictures only, so none. */
internal fun BridgeFetchedSource.personSource(): BridgePersonSource? =
    when (this) {
        BridgeFetchedSource.WIKIPEDIA -> BridgePersonSource.WIKIPEDIA
        BridgeFetchedSource.DISCOGS -> BridgePersonSource.DISCOGS
        BridgeFetchedSource.MUSIC_BRAINZ -> BridgePersonSource.MUSIC_BRAINZ
        BridgeFetchedSource.COMMONS -> null
    }

/** A source's name. */
@Composable
internal fun BridgeFetchedSource.siteName(): String =
    stringResource(
        when (this) {
            BridgeFetchedSource.WIKIPEDIA -> R.string.site_wikipedia
            BridgeFetchedSource.DISCOGS -> R.string.site_discogs
            BridgeFetchedSource.MUSIC_BRAINZ -> R.string.site_musicbrainz
            BridgeFetchedSource.COMMONS -> R.string.person_source_commons
        },
    )

/**
 * The rows of a field's source menu: each source that gives the field a value, with the value it gives, the one the
 * field's value came from checked, a source with nothing for the field dimmed, a source still answering with a spinner,
 * and one that cannot be asked or reached saying so. Picking a row hands the source and its value to [onPick].
 */
@Composable
internal fun ColumnScope.SourceMenuItems(
    sources: BridgePersonSources?,
    field: EditField,
    language: String?,
    checked: BridgePersonSource?,
    onPick: (BridgePersonSource, SourceValue) -> Unit,
) {
    if (sources == null) {
        AndroidSpinner(modifier = Modifier.padding(ThemeSpace.group))
        return
    }
    sources.sources.forEach { entry ->
        val source = entry.source.personSource() ?: return@forEach
        val name = entry.source.siteName()
        when (val state = entry.state) {
            BridgeSourceState.Asking -> {
                SourceRow(title = name, checked = false, enabled = false, onClick = {}) { AndroidSpinner() }
            }

            is BridgeSourceState.Answered -> {
                val value = state.values.valueFor(field, language)
                SourceRow(
                    title = name,
                    checked = source == checked,
                    enabled = value != null,
                    onClick = { value?.let { onPick(source, it) } },
                ) { Text(text = value?.shown() ?: field.noneText(), style = ThemeText.detail.style) }
            }

            BridgeSourceState.NeedsKey -> {
                SourceRow(title = name, checked = false, enabled = false, onClick = {}) {
                    Text(stringResource(R.string.person_edit_source_needs_key), style = ThemeText.detail.style)
                }
            }

            BridgeSourceState.Unreachable -> {
                SourceRow(title = name, checked = false, enabled = false, onClick = {}) {
                    Text(stringResource(R.string.person_edit_source_unreachable), style = ThemeText.detail.style)
                }
            }
        }
    }
}

/** One source's row: its name, with a ✓ when its value is the field's, over what it says. */
@Composable
private fun SourceRow(
    title: String,
    checked: Boolean,
    enabled: Boolean,
    onClick: () -> Unit,
    says: @Composable () -> Unit,
) {
    AndroidMenuEntry(
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(ThemeSpace.line)) {
                Text(text = if (checked) "✓ $title" else title, style = ThemeText.heading.style)
                says()
            }
        },
        onClick = onClick,
        enabled = enabled,
        modifier = Modifier.padding(vertical = ThemeSpace.compact),
    )
}

/** What the person reads of a source's value in its menu row. */
@Composable
internal fun SourceValue.shown(): String =
    when (this) {
        is SourceValue.Text -> text
        is SourceValue.Urls -> LocalContext.current.namesLine(urls)
    }

/** The words a menu row shows for a source with nothing for this field. */
@Composable
private fun EditField.noneText(): String =
    stringResource(
        when (this) {
            EditField.NAME -> R.string.person_edit_none_name
            EditField.BIO -> R.string.person_edit_none_bio
            EditField.LINKS -> R.string.person_edit_none_links
        },
    )
