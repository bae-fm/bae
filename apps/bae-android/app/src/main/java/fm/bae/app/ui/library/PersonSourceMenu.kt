package fm.bae.app.ui.library

import android.content.Context
import android.net.Uri
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.data.LiveValue
import fm.bae.app.namesLine
import fm.bae.app.ui.appearance.ThemeRadius
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidDiscogsDataNotice
import fm.bae.app.ui.components.AndroidSpinner
import fm.bae.app.ui.settings.ReadFailure
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_people.BridgeFetchedSource
import uniffi.bae_bridge_people.BridgeLinkedSourceMenus
import uniffi.bae_bridge_people.BridgeLinksRowState
import uniffi.bae_bridge_people.BridgePersonSource
import uniffi.bae_bridge_people.BridgePersonSourceMenus
import uniffi.bae_bridge_people.BridgeTextMenu
import uniffi.bae_bridge_people.BridgeTextRowState
import uniffi.bae_bridge_shared.bridgeDiscogsDataNotice
import uniffi.bae_bridge_shared.bridgeMusicbrainzBusyKey

/** The fields of the editor that take a value from a source's menu. */
enum class EditField { NAME, BIO, LINKS }

/** A source menu's corners, the board's card radius. */
val SOURCE_MENU_SHAPE = RoundedCornerShape(ThemeRadius.card)

/** A source menu's shadow: the menu height nearest the board's wide, soft shadow. */
val SOURCE_MENU_ELEVATION = 12.dp

/** The space between a source menu's edges and its rows, the board's compact space. */
val SOURCE_MENU_PADDING = ThemeSpace.compact

private val SOURCE_MENU_MAX_WIDTH = 300.dp

/**
 * The state of the sources' menus read, which the menu reads where it draws; none while the read waits to start.
 * [discogsDataNotice] gives the words of the notice that ends a menu that shows Discogs' data.
 */
class SourcesShown(
    val state: () -> LiveValue<BridgePersonSourceMenus>?,
    val discogsDataNotice: () -> String = ::bridgeDiscogsDataNotice,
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
internal fun BridgeFetchedSource.siteName(): String = LocalContext.current.siteName(this)

/** [source]'s name, outside composition. */
internal fun Context.siteName(source: BridgeFetchedSource): String =
    source.personSource()?.siteName() ?: getString(R.string.person_source_commons)

/** The names of sources on one line, the last after "or" ("Wikipedia or Discogs"). */
@Composable
internal fun List<String>.orLine(): String = namesEndingIn(R.string.source_names_or)

/** The names of sources on one line, the last after "and" ("Wikimedia Commons and Discogs"). */
@Composable
internal fun List<String>.andLine(): String = namesEndingIn(R.string.source_names_and)

/** The names on one line, the last joined to the others by [lastJoin]. */
@Composable
private fun List<String>.namesEndingIn(lastJoin: Int): String {
    val last = lastOrNull() ?: return ""
    return if (size == 1) {
        last
    } else {
        stringResource(lastJoin, LocalContext.current.namesLine(dropLast(1)), last)
    }
}

/**
 * The rows of the name's or the bio's source menu as core hands them: [menu] picks it from the sources read. The one
 * the field's value came from ([checked]) shows a ✓, and picking a row hands the source and its text to [onPick].
 */
@Composable
fun ColumnScope.TextMenuItems(
    sources: SourcesShown,
    field: EditField,
    menu: (BridgeLinkedSourceMenus) -> BridgeTextMenu,
    checked: BridgePersonSource?,
    onPick: (BridgePersonSource, String) -> Unit,
) {
    MenuFrame(sources, field, menu, { it.musicbrainzBusy }, { it.unreachable }, { it.discogsPage }) { shown ->
        shown.rows.forEach { row ->
            when (val state = row.state) {
                BridgeTextRowState.Asking -> {
                    AskingRow(row.source)
                }

                is BridgeTextRowState.Gives -> {
                    GivesRow(row.source, row.source == checked, state.value) { onPick(row.source, state.value) }
                }

                BridgeTextRowState.Nothing -> {
                    NothingRow(row.source, field)
                }

                BridgeTextRowState.NeedsKey -> {
                    NeedsKeyRow(row.source)
                }
            }
        }
    }
}

/** The rows of the links' source menu as core hands them; a pick hands the source and its addresses to [onPick]. */
@Composable
internal fun ColumnScope.LinksMenuItems(
    sources: SourcesShown,
    checked: BridgePersonSource?,
    onPick: (BridgePersonSource, List<String>) -> Unit,
) {
    val context = LocalContext.current
    MenuFrame(
        sources,
        EditField.LINKS,
        { it.links },
        { it.musicbrainzBusy },
        { it.unreachable },
        { it.discogsPage },
    ) { shown ->
        shown.rows.forEach { row ->
            when (val state = row.state) {
                BridgeLinksRowState.Asking -> {
                    AskingRow(row.source)
                }

                is BridgeLinksRowState.Gives -> {
                    GivesRow(row.source, row.source == checked, context.namesLine(state.value)) {
                        onPick(row.source, state.value)
                    }
                }

                BridgeLinksRowState.Nothing -> {
                    NothingRow(row.source, EditField.LINKS)
                }

                BridgeLinksRowState.NeedsKey -> {
                    NeedsKeyRow(row.source)
                }
            }
        }
    }
}

/**
 * What every field's menu draws around its rows: the failure of the sources read with Retry, a spinner while it
 * waits, or, for a person who links no record, one line that says so. For a person who links one, it draws the menu
 * [pick]ed from the answer with its [rows], then the line that says a busy MusicBrainz keeps the sources asking
 * ([musicBrainzBusy]), then the line that names the sources bae cannot reach ([unreachable]), then Discogs' data
 * notice while a row shows Discogs' data ([discogsPage]).
 */
@Composable
private fun <M> ColumnScope.MenuFrame(
    sources: SourcesShown,
    field: EditField,
    pick: (BridgeLinkedSourceMenus) -> M,
    musicBrainzBusy: (M) -> Boolean,
    unreachable: (M) -> List<BridgePersonSource>?,
    discogsPage: (M) -> Uri?,
    rows: @Composable ColumnScope.(M) -> Unit,
) {
    val answer =
        when (val state = sources.state()) {
            is LiveValue.Failed -> {
                ReadFailure(error = state.error, onRetry = sources.onRetry)
                return
            }

            is LiveValue.Current -> {
                state.value
            }

            else -> {
                AndroidSpinner(modifier = Modifier.padding(ThemeSpace.group))
                return
            }
        }
    // The board's menu is at most 300 wide, and its rows' fills stop short of its sides.
    Column(
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.line),
        modifier = Modifier.widthIn(max = SOURCE_MENU_MAX_WIDTH).padding(horizontal = SOURCE_MENU_PADDING),
    ) {
        when (answer) {
            BridgePersonSourceMenus.NoLinkedRecord -> {
                MenuNote(stringResource(R.string.person_edit_no_linked_record))
            }

            is BridgePersonSourceMenus.Linked -> {
                val menu = pick(answer.menus)
                rows(menu)
                if (musicBrainzBusy(menu)) {
                    MenuNote(LocalContext.current.coreString(bridgeMusicbrainzBusyKey()))
                }
                unreachable(menu)?.let { names ->
                    MenuNote(stringResource(field.unreachableLine(), names.map { it.siteName() }.orLine()))
                }
                discogsPage(menu)?.let { page ->
                    AndroidDiscogsDataNotice(
                        words = sources.discogsDataNotice(),
                        page = page,
                        inset = ThemeSpace.fieldInset,
                    )
                }
            }
        }
    }
}

/** A line under a source menu's rows, or in their place. */
@Composable
private fun MenuNote(words: String) {
    Text(
        text = words,
        style = ThemeText.detail.style,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
        modifier =
            Modifier
                .padding(horizontal = ThemeSpace.fieldInset, vertical = ThemeSpace.related)
                .countsLayout("MenuNote"),
    )
}

/** The line that names the sources bae cannot reach and says the field stays as it is. */
private fun EditField.unreachableLine(): Int =
    when (this) {
        EditField.NAME -> R.string.person_edit_unreachable_name
        EditField.BIO -> R.string.person_edit_unreachable_bio
        EditField.LINKS -> R.string.person_edit_unreachable_links
    }
