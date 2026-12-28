package fm.bae.app.activity

import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.ui.Modifier
import fm.bae.app.session.LibraryListing
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.ScreenKeeps
import fm.bae.app.ui.SessionActions
import fm.bae.app.ui.albumpage.AndroidAlbumPage
import fm.bae.app.ui.credits.DetailsOpens
import fm.bae.app.ui.credits.rememberDetailsOpens
import fm.bae.app.ui.library.AndroidHistoryPage
import fm.bae.app.ui.library.AndroidLibraryLackedAlbum
import fm.bae.app.ui.library.AndroidLibraryLackedWork
import fm.bae.app.ui.library.AndroidLibraryLibraries
import fm.bae.app.ui.library.AndroidLibraryPerson
import fm.bae.app.ui.library.AndroidLibraryWork
import fm.bae.app.ui.library.AndroidPlaylistsList
import fm.bae.app.ui.library.AndroidPlaylistsPlaylist
import fm.bae.app.ui.library.PersonOpens
import fm.bae.app.ui.library.PersonSeeAllScreen
import fm.bae.app.ui.navigation.AlbumTarget
import fm.bae.app.ui.navigation.CatalogOpens
import fm.bae.app.ui.navigation.LibraryDestination
import fm.bae.app.ui.settings.AndroidSettingsLibraryContainer
import fm.bae.app.ui.settings.AndroidSettingsPeopleContainer
import fm.bae.app.ui.settings.AndroidSettingsStorageContainer
import fm.bae.app.ui.settings.AndroidSettingsSyncContainer
import fm.bae.app.ui.settings.AndroidSettingsTransfersContainer
import fm.bae.app.ui.settings.AndroidStorageReleasesContainer
import fm.bae.app.ui.settings.SettingsScreen
import fm.bae.app.ui.storage.AndroidStoragePinningContainer
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.flow.StateFlow
import uniffi.bae_bridge_shared.BridgePersonLink
import uniffi.bae_bridge_shared.BridgeWorkPage

/**
 * One pushed level of the library navigation stack. [key] is unique per push
 * for the composition lifetime and keys the entry's saved UI state (scroll
 * positions) in the [androidx.compose.runtime.saveable.SaveableStateHolder],
 * so revisiting the same destination twice never resurrects stale state.
 * [keeps] holds its screen's last answers while other screens cover it.
 */
data class LibraryStackEntry(
    val key: Long,
    val destination: LibraryDestination,
) {
    val keeps = ScreenKeeps()
}

/**
 * In-memory back stack over the library browser. An empty stack shows the
 * browser; pushing shows the new top; popping returns to the previous level.
 * Backed by snapshot state so composition reacts to changes. The stack lives
 * only as long as the open-library composition, like all other UI state here.
 */
class LibraryNavigator {
    private var nextKey = 0L
    val entries = mutableStateListOf<LibraryStackEntry>()
    val top: LibraryStackEntry? get() = entries.lastOrNull()

    fun push(destination: LibraryDestination) {
        entries.add(LibraryStackEntry(nextKey++, destination))
    }

    /**
     * Removes and returns the top entry, or null when the stack is already
     * empty. Empty is a designed-for input: a back event can be dispatched in
     * the same frame the stack emptied, before the BackHandler's enabled flag
     * catches up; the next press then gets the system default.
     */
    fun pop(): LibraryStackEntry? = entries.removeLastOrNull()
}

@Composable
fun LibraryDestinationScreen(
    session: OpenLibrary,
    destination: LibraryDestination,
    libraries: StateFlow<LibraryListing>,
    onBack: () -> Unit,
    backLabel: String,
    onPush: (LibraryDestination) -> Unit,
    actions: SessionActions,
    modifier: Modifier = Modifier,
) {
    when (destination) {
        is LibraryDestination.Catalog -> {
            CatalogDestinationScreen(
                session,
                destination,
                onBack,
                backLabel,
                modifier = modifier.countsLayout("LibraryDestinationScreen"),
                onPush = onPush,
            )
        }

        is LibraryDestination.Playlist, LibraryDestination.Playlists, LibraryDestination.History -> {
            PersonalDestinationScreen(
                session,
                destination,
                onBack,
                backLabel,
                modifier = modifier.countsLayout("LibraryDestinationScreen"),
                onPush = onPush,
            )
        }

        is LibraryDestination.Setting -> {
            SettingsDestinationScreen(
                session,
                destination,
                actions,
                onBack,
                modifier = modifier.countsLayout("LibraryDestinationScreen"),
                onPush = onPush,
            )
        }

        LibraryDestination.Downloads -> {
            AndroidStoragePinningContainer(
                session = session,
                onBack = onBack,
                modifier = modifier.countsLayout("LibraryDestinationScreen"),
            )
        }

        LibraryDestination.Libraries -> {
            AndroidLibraryLibraries(
                libraries = libraries,
                onBack = onBack,
                backLabel = backLabel,
                actions = actions,
                modifier = modifier.countsLayout("LibraryDestinationScreen"),
            )
        }
    }
}

/** An album, a work or a person. */
@Composable
private fun CatalogDestinationScreen(
    session: OpenLibrary,
    destination: LibraryDestination.Catalog,
    onBack: () -> Unit,
    backLabel: String,
    modifier: Modifier = Modifier,
    onPush: (LibraryDestination) -> Unit,
) {
    val pushWork: (String) -> Unit = { onPush(LibraryDestination.Work(it)) }
    val pushAlbum: (String, String) -> Unit = { albumId, releaseId ->
        onPush(LibraryDestination.Album(AlbumTarget(albumId, releaseId)))
    }
    val personOpens = personOpensOf(onPush)
    val detailsOpens = detailsOpensOf(onPush)
    when (destination) {
        is LibraryDestination.Album -> {
            val target = destination.target
            AndroidAlbumPage(
                modifier = modifier.countsLayout("CatalogDestinationScreen"),
                session = session,
                albumId = target.albumId,
                initialReleaseId = target.initialReleaseId,
                initialTrackId = target.initialTrackId,
                onBack = onBack,
                backLabel = backLabel,
                detailsOpens = detailsOpens,
            )
        }

        is LibraryDestination.Work -> {
            AndroidLibraryWork(
                modifier = modifier.countsLayout("CatalogDestinationScreen"),
                session = session,
                workId = destination.workId,
                onBack = onBack,
                backLabel = backLabel,
                onSelectWork = pushWork,
                onSelectAlbum = pushAlbum,
            )
        }

        is LibraryDestination.Lacked -> {
            val counted = modifier.countsLayout("CatalogDestinationScreen")
            LackedDestinationScreen(session, destination, onBack, backLabel, detailsOpens, counted, onPush)
        }

        is LibraryDestination.Person -> {
            AndroidLibraryPerson(
                modifier = modifier.countsLayout("CatalogDestinationScreen"),
                session = session,
                personId = destination.personId,
                onBack = onBack,
                backLabel = backLabel,
                opens = personOpens,
                onSeeAll = { onPush(LibraryDestination.PersonSection(it)) },
            )
        }

        is LibraryDestination.PersonSection -> {
            PersonSeeAllScreen(
                modifier = modifier.countsLayout("CatalogDestinationScreen"),
                session = session,
                seeAll = destination.seeAll,
                onBack = onBack,
                backLabel = backLabel,
                opens = personOpens,
            )
        }
    }
}

/** The page of an album or a work the library lacks. */
@Composable
private fun LackedDestinationScreen(
    session: OpenLibrary,
    destination: LibraryDestination.Lacked,
    onBack: () -> Unit,
    backLabel: String,
    opens: DetailsOpens,
    modifier: Modifier,
    onPush: (LibraryDestination) -> Unit,
) {
    when (destination) {
        is LibraryDestination.LackedAlbum -> {
            AndroidLibraryLackedAlbum(
                modifier = modifier.countsLayout("LackedDestinationScreen"),
                session = session,
                itemId = destination.itemId,
                onBack = onBack,
                backLabel = backLabel,
                detailsOpens = opens,
                onSelectAlbum = { onPush(LibraryDestination.Album(AlbumTarget(it))) },
            )
        }

        is LibraryDestination.LackedWork -> {
            AndroidLibraryLackedWork(
                modifier = modifier.countsLayout("LackedDestinationScreen"),
                session = session,
                workKey = destination.workKey,
                onBack = onBack,
                backLabel = backLabel,
                opens = opens,
            )
        }
    }
}

/** What a tap on a name or a work in an album's details opens, pushed on the library's stack. */
@Composable
private fun detailsOpensOf(onPush: (LibraryDestination) -> Unit): DetailsOpens =
    rememberDetailsOpens(
        openPerson = { onPush(it.destination()) },
        openWork = { onPush(it.destination()) },
    )

/** What a tap on a row of a person's page opens, pushed on the library's stack. */
private fun personOpensOf(onPush: (LibraryDestination) -> Unit) =
    PersonOpens(
        onAlbum = { onPush(LibraryDestination.Album(AlbumTarget(it))) },
        onWork = { onPush(LibraryDestination.Work(it)) },
        onPerson = { onPush(LibraryDestination.Person(it)) },
        onLackedAlbum = { onPush(LibraryDestination.LackedAlbum(it)) },
        onLackedWork = { onPush(LibraryDestination.LackedWork(it)) },
    )

/** What a track's menu opens, pushed on the library's stack. */
internal fun catalogOpensOf(onPush: (LibraryDestination) -> Unit) =
    CatalogOpens(
        album = { onPush(LibraryDestination.Album(it)) },
        work = { onPush(it.destination()) },
        person = { onPush(it.destination()) },
    )

/** The page of a work: the library's, or for a work it lacks the one that shows what MusicBrainz says of it. */
private fun BridgeWorkPage.destination(): LibraryDestination =
    when (this) {
        is BridgeWorkPage.Held -> LibraryDestination.Work(workId)
        is BridgeWorkPage.Lacked -> LibraryDestination.LackedWork(workKey)
    }

/** The page a name opens. */
private fun BridgePersonLink.destination(): LibraryDestination =
    when (this) {
        is BridgePersonLink.Artist -> LibraryDestination.Person(id)
        is BridgePersonLink.Composer -> LibraryDestination.Person(id)
    }

/** The playlists, a playlist's page and History. */
@Composable
private fun PersonalDestinationScreen(
    session: OpenLibrary,
    destination: LibraryDestination,
    onBack: () -> Unit,
    backLabel: String,
    modifier: Modifier = Modifier,
    onPush: (LibraryDestination) -> Unit,
) {
    when (destination) {
        is LibraryDestination.Playlist -> {
            AndroidPlaylistsPlaylist(
                session,
                destination.playlistId,
                onBack,
                backLabel,
                modifier = modifier.countsLayout("PersonalDestinationScreen"),
            )
        }

        LibraryDestination.Playlists -> {
            AndroidPlaylistsList(
                session = session,
                onBack = onBack,
                backLabel = backLabel,
                onSelectPlaylist = { onPush(LibraryDestination.Playlist(it)) },
                modifier = modifier.countsLayout("PersonalDestinationScreen"),
            )
        }

        LibraryDestination.History -> {
            AndroidHistoryPage(
                session = session,
                onBack = onBack,
                backLabel = backLabel,
                modifier = modifier.countsLayout("PersonalDestinationScreen"),
            )
        }

        else -> {
            error("$destination is not a playlist or History")
        }
    }
}

/** Settings and the screens it opens. */
@Composable
private fun SettingsDestinationScreen(
    session: OpenLibrary,
    destination: LibraryDestination.Setting,
    actions: SessionActions,
    onBack: () -> Unit,
    modifier: Modifier = Modifier,
    onPush: (LibraryDestination) -> Unit,
) {
    when (destination) {
        LibraryDestination.Settings -> {
            SettingsScreen(
                session = session,
                onBack = onBack,
                onPush = onPush,
                modifier = modifier.countsLayout("SettingsDestinationScreen"),
            )
        }

        is LibraryDestination.Members -> {
            AndroidSettingsPeopleContainer(
                session = session,
                onBack = onBack,
                opening = destination.opening,
                modifier = modifier.countsLayout("SettingsDestinationScreen"),
            )
        }

        LibraryDestination.Library -> {
            AndroidSettingsLibraryContainer(
                session = session,
                onBack = onBack,
                onPush = onPush,
                modifier = modifier.countsLayout("SettingsDestinationScreen"),
            )
        }

        LibraryDestination.Sync -> {
            AndroidSettingsSyncContainer(
                session = session,
                actions = actions,
                onBack = onBack,
                modifier = modifier.countsLayout("SettingsDestinationScreen"),
            )
        }

        LibraryDestination.Transfers -> {
            AndroidSettingsTransfersContainer(
                session = session,
                onBack = onBack,
                modifier = modifier.countsLayout("SettingsDestinationScreen"),
            )
        }

        LibraryDestination.Storage -> {
            AndroidSettingsStorageContainer(
                session = session,
                onBack = onBack,
                onPush = onPush,
                modifier = modifier.countsLayout("SettingsDestinationScreen"),
            )
        }

        LibraryDestination.StorageReleases -> {
            AndroidStorageReleasesContainer(
                session = session,
                onBack = onBack,
                modifier = modifier.countsLayout("SettingsDestinationScreen"),
            )
        }
    }
}
