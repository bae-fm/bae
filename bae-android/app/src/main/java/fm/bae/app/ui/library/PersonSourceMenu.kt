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
import fm.bae.app.data.LiveValue
import fm.bae.app.namesLine
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidMenuEntry
import fm.bae.app.ui.components.AndroidSpinner
import fm.bae.app.ui.settings.ReadFailure
import uniffi.bae_bridge.BridgeFetchedSource
import uniffi.bae_bridge.BridgeFieldMenu
import uniffi.bae_bridge.BridgeFieldValue
import uniffi.bae_bridge.BridgeMenuRowState
import uniffi.bae_bridge.BridgePersonSource
import uniffi.bae_bridge.BridgePersonSourceMenus

/** The fields of the editor that take a value from a source's menu. */
internal enum class EditField { NAME, BIO, LINKS }

/** The state of the sources' menus read, which the menu reads where it draws; none while the read waits to start. */
internal class SourcesShown(
    val state: () -> LiveValue<BridgePersonSourceMenus>?,
    val onRetry: () -> Unit,
)

/** The source a fetched source stands for in a stored value; Wikimedia Commons gives pictures only, so none. */
private fun BridgeFetchedSource.personSource(): BridgePersonSource? =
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

/** The names of sources on one line, the last after "or" ("Wikipedia or Discogs"). */
@Composable
internal fun List<String>.orLine(): String {
    val context = LocalContext.current
    val last = lastOrNull() ?: return ""
    return if (size == 1) last else context.getString(R.string.source_names_or, context.namesLine(dropLast(1)), last)
}

/**
 * The rows of [field]'s source menu as core hands them, the one the field's value came from ([checked]) with a ✓,
 * then the line that names the sources bae cannot reach. A failed read shows its failure with Retry. Picking a row
 * hands the source and its value to [onPick].
 */
@Composable
internal fun ColumnScope.SourceMenuItems(
    sources: SourcesShown,
    field: EditField,
    checked: BridgePersonSource?,
    onPick: (BridgePersonSource, BridgeFieldValue) -> Unit,
) {
    val menu =
        when (val state = sources.state()) {
            is LiveValue.Failed -> {
                ReadFailure(error = state.error, onRetry = sources.onRetry)
                return
            }

            is LiveValue.Current -> {
                field.of(state.value)
            }

            else -> {
                AndroidSpinner(modifier = Modifier.padding(ThemeSpace.group))
                return
            }
        }
    menu.rows.forEach { row ->
        val name = row.source.siteName()
        when (val state = row.state) {
            BridgeMenuRowState.Asking -> {
                SourceRow(title = name, checked = false, enabled = false, onClick = {}) { AndroidSpinner() }
            }

            is BridgeMenuRowState.Gives -> {
                SourceRow(
                    title = name,
                    checked = row.source == checked,
                    enabled = true,
                    onClick = { onPick(row.source, state.value) },
                ) { Text(text = state.value.shown(), style = ThemeText.detail.style) }
            }

            BridgeMenuRowState.Nothing -> {
                SourceRow(title = name, checked = false, enabled = false, onClick = {}) {
                    Text(text = field.noneText(), style = ThemeText.detail.style)
                }
            }

            BridgeMenuRowState.NeedsKey -> {
                SourceRow(title = name, checked = false, enabled = false, onClick = {}) {
                    Text(stringResource(R.string.person_edit_source_needs_key), style = ThemeText.detail.style)
                }
            }
        }
    }
    if (menu.unreachable.isNotEmpty()) {
        Text(
            text = stringResource(field.unreachableLine(), menu.unreachable.map { it.siteName() }.orLine()),
            style = ThemeText.detail.style,
            modifier = Modifier.padding(ThemeSpace.group),
        )
    }
}

private fun EditField.of(menus: BridgePersonSourceMenus): BridgeFieldMenu =
    when (this) {
        EditField.NAME -> menus.name
        EditField.BIO -> menus.bio
        EditField.LINKS -> menus.links
    }

/** The line that names the sources bae cannot reach and says the field stays as it is. */
private fun EditField.unreachableLine(): Int =
    when (this) {
        EditField.NAME -> R.string.person_edit_unreachable_name
        EditField.BIO -> R.string.person_edit_unreachable_bio
        EditField.LINKS -> R.string.person_edit_unreachable_links
    }

/** What the person reads of a source's value in its menu row. */
@Composable
private fun BridgeFieldValue.shown(): String =
    when (this) {
        is BridgeFieldValue.Text -> text
        is BridgeFieldValue.Links -> LocalContext.current.namesLine(urls)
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
