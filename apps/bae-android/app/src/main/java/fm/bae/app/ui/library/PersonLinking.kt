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
import androidx.compose.runtime.State
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.data.LiveValue
import fm.bae.app.data.SEARCH_DEBOUNCE_MS
import fm.bae.app.namesLine
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidDiscogsDataNotice
import fm.bae.app.ui.components.AndroidLibraryRow
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.components.AndroidSpinner
import fm.bae.app.ui.components.AndroidTextField
import fm.bae.app.ui.components.name
import fm.bae.app.ui.settings.ReadFailure
import fm.bae.app.ui.settings.SettingsRead
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.collectLatest
import uniffi.bae_bridge_people.BridgeCatalogArtistMatch
import uniffi.bae_bridge_people.BridgeCatalogSays
import uniffi.bae_bridge_people.BridgeCatalogSearchState
import uniffi.bae_bridge_people.BridgePersonHead
import uniffi.bae_bridge_shared.BridgeLookupCatalog
import uniffi.bae_bridge_shared.bridgeDiscogsDataNotice
import uniffi.bae_bridge_shared.bridgeLookupCatalogName
import uniffi.bae_bridge_shared.bridgeMusicbrainzBusyKey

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
    val name = remember(head.personId) { mutableStateOf(head.name) }
    var searched by remember(head.personId) { mutableStateOf(head.name) }
    // The typed name goes to the field that shows it, and only the search that starts for it runs this screen.
    LaunchedEffect(name) {
        snapshotFlow { name.value }.collectLatest {
            delay(SEARCH_DEBOUNCE_MS)
            searched = it
        }
    }
    val read = rememberCatalogSearch(session, head.personId, catalog, searched)
    // Derived, so that the screen runs again only when what it shows changes: it shows a search with no answer yet as
    // it shows one that searches.
    val found = remember(read) { derivedStateOf { read.value ?: BridgeCatalogSearchState.Searching(false) } }
    val failure = remember(read) { derivedStateOf { read.state as? LiveValue.Failed } }
    PersonLinkPage(
        catalog = catalog,
        name = name,
        onNameChange = { name.value = it },
        state = found,
        failure = failure,
        onRetry = read::watch,
        onBack = onClose,
        onPick = { match ->
            session.messages.perform("link a person", about = "${head.personId} to ${match.recordId}") {
                session.appHandle.peopleArea.linkPersonCatalogRecord(head.personId, catalog, match.recordId, null)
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

/**
 * The screen's bar and field over what the search found, or why it found nothing yet. [discogsDataNotice] gives the
 * words of the notice under Discogs' matches.
 */
@Composable
fun PersonLinkPage(
    catalog: BridgeLookupCatalog,
    name: State<String>,
    onNameChange: (String) -> Unit,
    state: State<BridgeCatalogSearchState?>,
    failure: State<LiveValue.Failed?>,
    onRetry: () -> Unit,
    onBack: () -> Unit,
    modifier: Modifier = Modifier,
    discogsDataNotice: () -> String = ::bridgeDiscogsDataNotice,
    onPick: (BridgeCatalogArtistMatch) -> Unit,
) {
    AndroidScreen(
        title = stringResource(R.string.person_link_title, bridgeLookupCatalogName(catalog)),
        onBack = onBack,
        modifier = modifier.countsLayout("PersonLinkPage"),
    ) {
        NameInput(name, onNameChange)
        Column(modifier = Modifier.fillMaxWidth().verticalScroll(rememberScrollState())) {
            SearchResults(catalog, state, failure, onRetry, discogsDataNotice, onPick)
        }
    }
}

/** The field with the name to search for, which reads the typed name where it shows it. */
@Composable
private fun NameInput(
    name: State<String>,
    onNameChange: (String) -> Unit,
) {
    AndroidTextField(
        value = name.value,
        onValueChange = onNameChange,
        label = stringResource(R.string.artist_name),
        modifier =
            Modifier
                .padding(horizontal = ThemeSpace.edge, vertical = ThemeSpace.related)
                .countsLayout("NameInput"),
    )
}

/** The search's failure, or what it answers, read where the list shows it. */
@Composable
private fun SearchResults(
    catalog: BridgeLookupCatalog,
    state: State<BridgeCatalogSearchState?>,
    failure: State<LiveValue.Failed?>,
    onRetry: () -> Unit,
    discogsDataNotice: () -> String,
    onPick: (BridgeCatalogArtistMatch) -> Unit,
) {
    val failed = failure.value
    if (failed != null) {
        ReadFailure(error = failed.error, onRetry = onRetry)
    } else {
        SearchAnswer(catalog, state.value, discogsDataNotice, onPick)
    }
}

/** What the search answers: the artists it found, each with what the catalog says of them, or a line saying why not. */
@Composable
private fun SearchAnswer(
    catalog: BridgeLookupCatalog,
    state: BridgeCatalogSearchState?,
    discogsDataNotice: () -> String,
    onPick: (BridgeCatalogArtistMatch) -> Unit,
) {
    when (state) {
        null -> {
            Searching(catalog, musicBrainzBusy = false)
        }

        is BridgeCatalogSearchState.Searching -> {
            Searching(catalog, state.musicbrainzBusy)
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
            state.discogsPage?.let { AndroidDiscogsDataNotice(words = discogsDataNotice(), page = it) }
        }

        BridgeCatalogSearchState.NeedsKey -> {
            SearchLine(stringResource(R.string.person_link_needs_key))
        }

        BridgeCatalogSearchState.Unreachable -> {
            SearchLine(stringResource(R.string.person_link_unreachable, bridgeLookupCatalogName(catalog)))
        }
    }
}

/** The spinner in the list's place, which says that MusicBrainz is busy while the search waits for it. */
@Composable
private fun Searching(
    catalog: BridgeLookupCatalog,
    musicBrainzBusy: Boolean,
) {
    AndroidSpinner(
        text =
            if (musicBrainzBusy) {
                LocalContext.current.coreString(bridgeMusicbrainzBusyKey())
            } else {
                stringResource(R.string.person_link_searching, bridgeLookupCatalogName(catalog))
            },
        modifier = Modifier.padding(ThemeSpace.edge).countsLayout("Searching"),
    )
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
