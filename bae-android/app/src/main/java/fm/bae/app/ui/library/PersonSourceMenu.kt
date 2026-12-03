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
import uniffi.bae_bridge.BridgeLinksMenu
import uniffi.bae_bridge.BridgeLinksRowState
import uniffi.bae_bridge.BridgePersonSource
import uniffi.bae_bridge.BridgePersonSourceMenus
import uniffi.bae_bridge.BridgeTextMenu
import uniffi.bae_bridge.BridgeTextRowState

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

/** One row of a field's menu, for a field that takes a [V]. */
internal class MenuRowShown<V>(
    val source: BridgePersonSource,
    val state: RowShown<V>,
)

/** Where one source's answer for a field that takes a [V] stands. */
internal sealed interface RowShown<out V> {
    data object Asking : RowShown<Nothing>

    class Gives<V>(
        val value: V,
    ) : RowShown<V>

    data object None : RowShown<Nothing>

    data object NeedsKey : RowShown<Nothing>
}

/** A field's menu as core hands it, typed by what the field takes. [unreachable] is none while every source answers. */
internal class FieldMenuShown<V>(
    val rows: List<MenuRowShown<V>>,
    val unreachable: List<BridgePersonSource>?,
)

internal fun BridgeTextMenu.shown() =
    FieldMenuShown(
        rows =
            rows.map { row ->
                MenuRowShown(
                    row.source,
                    when (val state = row.state) {
                        BridgeTextRowState.Asking -> RowShown.Asking
                        is BridgeTextRowState.Gives -> RowShown.Gives(state.value)
                        BridgeTextRowState.Nothing -> RowShown.None
                        BridgeTextRowState.NeedsKey -> RowShown.NeedsKey
                    },
                )
            },
        unreachable = unreachable,
    )

internal fun BridgeLinksMenu.shown() =
    FieldMenuShown(
        rows =
            rows.map { row ->
                MenuRowShown(
                    row.source,
                    when (val state = row.state) {
                        BridgeLinksRowState.Asking -> RowShown.Asking
                        is BridgeLinksRowState.Gives -> RowShown.Gives(state.value)
                        BridgeLinksRowState.Nothing -> RowShown.None
                        BridgeLinksRowState.NeedsKey -> RowShown.NeedsKey
                    },
                )
            },
        unreachable = unreachable,
    )

/** A field that takes a source's value: which of the menus is its menu, and how a row shows the value. */
internal class MenuField<V>(
    val field: EditField,
    val menu: (BridgePersonSourceMenus) -> FieldMenuShown<V>,
    val shows: @Composable (V) -> String,
) {
    companion object {
        val NAME = MenuField(EditField.NAME, { it.name.shown() }) { it }
        val BIO = MenuField(EditField.BIO, { it.bio.shown() }) { it }
        val LINKS = MenuField(EditField.LINKS, { it.links.shown() }) { LocalContext.current.namesLine(it) }
    }
}

/**
 * The rows of [field]'s source menu as core hands them, the one the field's value came from ([checked]) with a ✓,
 * then the line that names the sources bae cannot reach. A failed read shows its failure with Retry. Picking a row
 * hands the source and its value to [onPick].
 */
@Composable
internal fun <V> ColumnScope.SourceMenuItems(
    sources: SourcesShown,
    field: MenuField<V>,
    checked: BridgePersonSource?,
    onPick: (BridgePersonSource, V) -> Unit,
) {
    val menu =
        when (val state = sources.state()) {
            is LiveValue.Failed -> {
                ReadFailure(error = state.error, onRetry = sources.onRetry)
                return
            }

            is LiveValue.Current -> {
                field.menu(state.value)
            }

            else -> {
                AndroidSpinner(modifier = Modifier.padding(ThemeSpace.group))
                return
            }
        }
    menu.rows.forEach { row ->
        val name = row.source.siteName()
        when (val state = row.state) {
            RowShown.Asking -> {
                SourceRow(title = name, checked = false, enabled = false, onClick = {}) { AndroidSpinner() }
            }

            is RowShown.Gives -> {
                SourceRow(
                    title = name,
                    checked = row.source == checked,
                    enabled = true,
                    onClick = { onPick(row.source, state.value) },
                ) { Text(text = field.shows(state.value), style = ThemeText.detail.style) }
            }

            RowShown.None -> {
                SourceRow(title = name, checked = false, enabled = false, onClick = {}) {
                    Text(text = field.field.noneText(), style = ThemeText.detail.style)
                }
            }

            RowShown.NeedsKey -> {
                SourceRow(title = name, checked = false, enabled = false, onClick = {}) {
                    Text(stringResource(R.string.person_edit_source_needs_key), style = ThemeText.detail.style)
                }
            }
        }
    }
    menu.unreachable?.let { unreachable ->
        Text(
            text = stringResource(field.field.unreachableLine(), unreachable.map { it.siteName() }.orLine()),
            style = ThemeText.detail.style,
            modifier = Modifier.padding(ThemeSpace.group),
        )
    }
}

/** The line that names the sources bae cannot reach and says the field stays as it is. */
private fun EditField.unreachableLine(): Int =
    when (this) {
        EditField.NAME -> R.string.person_edit_unreachable_name
        EditField.BIO -> R.string.person_edit_unreachable_bio
        EditField.LINKS -> R.string.person_edit_unreachable_links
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
