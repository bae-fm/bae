package fm.bae.app.ui.library

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.data.LiveValue
import fm.bae.app.data.SEARCH_DEBOUNCE_MS
import fm.bae.app.namesLine
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidLibraryRow
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.components.AndroidSpinner
import fm.bae.app.ui.components.AndroidTextField
import fm.bae.app.ui.components.name
import fm.bae.app.ui.settings.ReadFailure
import fm.bae.app.ui.settings.SettingsRead
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.delay
import uniffi.bae_bridge_people.BridgeCatalogArtistMatch
import uniffi.bae_bridge_people.BridgeCatalogSays
import uniffi.bae_bridge_people.BridgeCatalogSearchState
import uniffi.bae_bridge_people.BridgePersonHead
import uniffi.bae_bridge_shared.BridgeLookupCatalog

/**
 * The screen that links [head]'s person to a record of [catalog]: its field, with the person's name typed in, finds
 * the artists the catalog lists under that name, and picking one links it and returns to the editor.
 */
@Composable
internal fun PersonLinkScreen(
    session: OpenLibrary,
    head: BridgePersonHead,
    catalog: BridgeLookupCatalog,
    modifier: Modifier = Modifier,
    onClose: () -> Unit,
) {
    var name by remember(head.personId) { mutableStateOf(head.name) }
    var searched by remember(head.personId) { mutableStateOf(head.name) }
    LaunchedEffect(name) {
        delay(SEARCH_DEBOUNCE_MS)
        searched = name
    }
    val read = rememberCatalogSearch(session, head.personId, catalog, searched)
    // Derived, so that the screen runs again only when what it shows changes: it shows a search with no answer yet as
    // it shows one that searches.
    val found by remember(read) { derivedStateOf { read.value ?: BridgeCatalogSearchState.Searching } }
    val failure by remember(read) { derivedStateOf { read.state as? LiveValue.Failed } }
    PersonLinkPage(
        catalog = catalog,
        name = name,
        onNameChange = { name = it },
        state = found,
        failure = failure,
        onRetry = read::watch,
        onBack = onClose,
        onPick = { match ->
            session.messages.perform("link ${head.personId} to ${match.recordId}") {
                session.appHandle.peopleArea.linkPersonCatalogRecord(head.personId, catalog, match.recordId)
            }
            onClose()
        },
        modifier = modifier.countsLayout("PersonLinkScreen"),
    )
}

/** One live search of [catalog] for [name], restarted for each name, open while the screen shows it. */
@Composable
private fun rememberCatalogSearch(
    session: OpenLibrary,
    personId: String,
    catalog: BridgeLookupCatalog,
    name: String,
): SettingsRead<BridgeCatalogSearchState> =
    rememberPersonRead(session, personId, "a catalog's artists", listOf(catalog, name)) {
        it.catalogArtistSearch(catalog, name)
    }

/** The screen's bar and field over what the search found, or why it found nothing yet. */
@Composable
fun PersonLinkPage(
    catalog: BridgeLookupCatalog,
    name: String,
    onNameChange: (String) -> Unit,
    state: BridgeCatalogSearchState?,
    failure: LiveValue.Failed?,
    onRetry: () -> Unit,
    onBack: () -> Unit,
    modifier: Modifier = Modifier,
    onPick: (BridgeCatalogArtistMatch) -> Unit,
) {
    AndroidScreen(
        title = stringResource(R.string.person_link_title, catalog.catalogName()),
        onBack = onBack,
        modifier = modifier.countsLayout("PersonLinkPage"),
    ) {
        AndroidTextField(
            value = name,
            onValueChange = onNameChange,
            label = stringResource(R.string.artist_name),
            modifier = Modifier.padding(horizontal = ThemeSpace.edge, vertical = ThemeSpace.related),
        )
        Column(modifier = Modifier.fillMaxWidth().verticalScroll(rememberScrollState())) {
            if (failure != null) {
                ReadFailure(error = failure.error, onRetry = onRetry)
            } else {
                SearchAnswer(catalog, state, onPick)
            }
        }
    }
}

/** What the search answers: the artists it found, each with what the catalog says of them, or a line saying why not. */
@Composable
private fun SearchAnswer(
    catalog: BridgeLookupCatalog,
    state: BridgeCatalogSearchState?,
    onPick: (BridgeCatalogArtistMatch) -> Unit,
) {
    when (state) {
        null, BridgeCatalogSearchState.Searching -> {
            AndroidSpinner(
                text = stringResource(R.string.person_link_searching, catalog.catalogName()),
                modifier = Modifier.padding(ThemeSpace.edge),
            )
        }

        is BridgeCatalogSearchState.Found -> {
            state.matches.forEach { match ->
                AndroidLibraryRow(
                    title = match.name,
                    subtitle = match.says.shown(),
                    noArt = true,
                    onClick = { onPick(match) },
                )
            }
        }

        BridgeCatalogSearchState.NeedsKey -> {
            SearchLine(stringResource(R.string.person_link_needs_key))
        }

        BridgeCatalogSearchState.Unreachable -> {
            SearchLine(stringResource(R.string.person_link_unreachable, catalog.catalogName()))
        }
    }
}

/** A line in the list's place. */
@Composable
private fun SearchLine(text: String) {
    Text(
        text = text,
        style = ThemeText.body.style,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
        modifier = Modifier.padding(ThemeSpace.edge).countsLayout("SearchLine"),
    )
}

/** What a catalog says of an artist it found, in one line: MusicBrainz's note, country and years; Discogs says none. */
@Composable
private fun BridgeCatalogSays.shown(): String? {
    val context = LocalContext.current
    return when (this) {
        is BridgeCatalogSays.MusicBrainz -> {
            val from = begin
            val to = end
            val years =
                when {
                    from != null && to != null -> stringResource(R.string.person_link_dates, from, to)
                    else -> from ?: to
                }
            context.namesLine(listOf(disambiguation, country, years)).ifEmpty { null }
        }

        is BridgeCatalogSays.Discogs -> {
            null
        }
    }
}
