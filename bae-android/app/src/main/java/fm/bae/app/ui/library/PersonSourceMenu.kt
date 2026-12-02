package fm.bae.app.ui.library

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.data.LiveValue
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidMenuEntry
import fm.bae.app.ui.components.AndroidSpinner
import fm.bae.app.ui.settings.ReadFailure
import uniffi.bae_bridge.BridgeFetchedSource
import uniffi.bae_bridge.BridgePersonSource
import uniffi.bae_bridge.BridgePersonSources
import uniffi.bae_bridge.BridgeSourceState
import uniffi.bae_bridge.BridgeSourceValues

/** The fields of the editor that take a value from a source's menu. */
internal enum class EditField { NAME, BIO, LINKS }

/** The bio a source gives in the library language [language]; none when it has none. */
internal fun BridgeSourceValues.bioIn(language: String?): String? = bios.firstOrNull { it.language == language }?.text

/** The addresses of the links a source gives for the library language [language]; none when it has none. */
internal fun BridgeSourceValues.linksIn(language: String?): List<String>? =
    links
        .filter { it.language == null || it.language == language }
        .map { it.url }
        .takeIf { it.isNotEmpty() }

/** The sources' answer a field's menu draws: what they say, or why the read has no answer, with its Retry. */
internal class SourcesShown(
    val answer: BridgePersonSources?,
    val failure: LiveValue.Failed?,
    val onRetry: () -> Unit,
)

/** The source a fetched source stands for in a stored value; Wikimedia Commons gives pictures only, so none. */
internal fun BridgeFetchedSource.personSource(): BridgePersonSource? =
    when (this) {
        BridgeFetchedSource.WIKIPEDIA -> BridgePersonSource.WIKIPEDIA
        BridgeFetchedSource.DISCOGS -> BridgePersonSource.DISCOGS
        BridgeFetchedSource.MUSIC_BRAINZ -> BridgePersonSource.MUSIC_BRAINZ
        BridgeFetchedSource.COMMONS -> null
    }

/** A source's name; Commons is the one that is no person source. */
@Composable
internal fun BridgeFetchedSource.siteName(): String {
    val person = personSource()
    return if (person != null) person.siteName() else stringResource(R.string.person_source_commons)
}

/**
 * The rows of a field's source menu: each source that gives the field a value ([valueOf] reads it from a source's
 * answer, and [shown] says it in words), the one the field's value came from checked, a source with nothing for the
 * field dimmed with [none], a source still answering with a spinner, and one that cannot be asked or reached saying
 * so. A failed read shows its failure with Retry. Picking a row hands the source and its value to [onPick].
 */
@Composable
internal fun <Value> ColumnScope.SourceMenuItems(
    sources: SourcesShown,
    valueOf: (BridgeSourceValues) -> Value?,
    shown: @Composable (Value) -> String,
    none: String,
    checked: BridgePersonSource?,
    onPick: (BridgePersonSource, Value) -> Unit,
) {
    sources.failure?.let {
        ReadFailure(error = it.error, onRetry = sources.onRetry)
        return
    }
    val answer = sources.answer
    if (answer == null) {
        AndroidSpinner(modifier = Modifier.padding(ThemeSpace.group))
        return
    }
    answer.sources.forEach { entry ->
        val source = entry.source.personSource() ?: return@forEach
        val name = entry.source.siteName()
        when (val state = entry.state) {
            BridgeSourceState.Asking -> {
                SourceRow(title = name, checked = false, enabled = false, onClick = {}) { AndroidSpinner() }
            }

            is BridgeSourceState.Answered -> {
                val value = valueOf(state.values)
                SourceRow(
                    title = name,
                    checked = source == checked,
                    enabled = value != null,
                    onClick = { value?.let { onPick(source, it) } },
                ) { Text(text = value?.let { shown(it) } ?: none, style = ThemeText.detail.style) }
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
