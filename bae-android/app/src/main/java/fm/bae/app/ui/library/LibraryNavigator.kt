package fm.bae.app.ui.library

import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateListOf
import fm.bae.app.LibraryListing
import fm.bae.app.OpenLibrary
import fm.bae.app.ui.SessionActions
import fm.bae.app.ui.albumdetail.AlbumDetailScreen
import fm.bae.app.ui.albumdetail.ReleaseDetailsScreen
import fm.bae.app.ui.albumdetail.rememberDetailsOpens
import fm.bae.app.ui.downloads.DownloadsScreen
import fm.bae.app.ui.settings.LibrarySettingsScreen
import fm.bae.app.ui.settings.MembersOpening
import fm.bae.app.ui.settings.MembersScreen
import fm.bae.app.ui.settings.SettingsScreen
import fm.bae.app.ui.settings.StorageScreen
import fm.bae.app.ui.settings.SyncScreen
import fm.bae.app.ui.settings.TransfersScreen
import kotlinx.coroutines.flow.StateFlow
import uniffi.bae_bridge.BridgePersonLink

/** The library list a person's page was opened from, which its Back names. */
internal enum class PersonOrigin {
    ARTISTS,
    COMPOSERS,
    ELSEWHERE,
}

/** An album page's opening: the album, the release it shows first and the track it scrolls to. */
internal data class AlbumTarget(
    val albumId: String,
    val initialReleaseId: String? = null,
    val initialTrackId: String? = null,
)

internal sealed interface LibraryDestination {
    /** A page of the catalog: an album, a work or a person. */
    sealed interface Catalog : LibraryDestination

    data class Album(
        val target: AlbumTarget,
    ) : Catalog

    /** An album's Details for one of its releases. */
    data class ReleaseDetails(
        val releaseId: String,
    ) : Catalog

    data class Work(
        val workId: String,
    ) : Catalog

    /** A person's page: an artist's, a composer's or any credited person's, opened from [origin]. */
    data class Person(
        val artistId: String,
        val origin: PersonOrigin = PersonOrigin.ELSEWHERE,
    ) : Catalog

    /** One section of a person's page, whole. */
    data class PersonSection(
        val seeAll: PersonSeeAll,
    ) : Catalog

    data class Playlist(
        val playlistId: String,
    ) : LibraryDestination

    /** Every playlist this device holds. */
    data object Playlists : LibraryDestination

    /** The plays this device holds, newest first, under the days they were played. */
    data object History : LibraryDestination

    /** Settings and the screens it opens. */
    sealed interface Setting : LibraryDestination

    /** The library's people and devices, with a dialog open at once when the person asked for it. */
    data class Members(
        val opening: MembersOpening? = null,
    ) : Setting

    /** The open library: its name, sync, people and devices, and restore code. */
    data object Library : Setting

    /** The state sync is in, the library's storage, and what sync waits on, each with its action. */
    data object Sync : Setting

    data object Settings : Setting

    /** How this phone moves files: Wi-Fi only, and how many download at once. */
    data object Transfers : Setting

    /** What this phone keeps for the library: its cache, its pins, and what a reset left. */
    data object Storage : Setting

    data object Downloads : LibraryDestination

    /** This device's libraries, each opening in place of the open one. */
    data object Libraries : LibraryDestination
}

/**
 * One pushed level of the library navigation stack. [key] is unique per push
 * for the composition lifetime and keys the entry's saved UI state (scroll
 * positions) in the [androidx.compose.runtime.saveable.SaveableStateHolder],
 * so revisiting the same destination twice never resurrects stale state.
 */
internal data class LibraryStackEntry(
    val key: Long,
    val destination: LibraryDestination,
)

/**
 * In-memory back stack over the library browser. An empty stack shows the
 * browser; pushing shows the new top; popping returns to the previous level.
 * Backed by snapshot state so composition reacts to changes. The stack lives
 * only as long as the open-library composition, like all other UI state here.
 */
internal class LibraryNavigator {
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
internal fun LibraryDestinationScreen(
    session: OpenLibrary,
    destination: LibraryDestination,
    libraries: StateFlow<LibraryListing>,
    onBack: () -> Unit,
    backLabel: String,
    onPush: (LibraryDestination) -> Unit,
    actions: SessionActions,
) {
    when (destination) {
        is LibraryDestination.Catalog -> {
            CatalogDestinationScreen(session, destination, onBack, backLabel, onPush)
        }

        is LibraryDestination.Playlist, LibraryDestination.Playlists, LibraryDestination.History -> {
            PersonalDestinationScreen(session, destination, onBack, backLabel, onPush)
        }

        is LibraryDestination.Setting -> {
            SettingsDestinationScreen(session, destination, actions, onBack, onPush)
        }

        LibraryDestination.Downloads -> {
            DownloadsScreen(session = session, onBack = onBack)
        }

        LibraryDestination.Libraries -> {
            LibrariesScreen(libraries = libraries, onBack = onBack, backLabel = backLabel, actions = actions)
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
    onPush: (LibraryDestination) -> Unit,
) {
    val pushWork: (String) -> Unit = { onPush(LibraryDestination.Work(it)) }
    val pushAlbum: (String, String) -> Unit = { albumId, releaseId ->
        onPush(LibraryDestination.Album(AlbumTarget(albumId, releaseId)))
    }
    val personOpens = personOpensOf(onPush)
    when (destination) {
        is LibraryDestination.Album -> {
            val target = destination.target
            AlbumDetailScreen(
                session = session,
                albumId = target.albumId,
                initialReleaseId = target.initialReleaseId,
                initialTrackId = target.initialTrackId,
                onBack = onBack,
                backLabel = backLabel,
                onShowDetails = { onPush(LibraryDestination.ReleaseDetails(it)) },
            )
        }

        is LibraryDestination.ReleaseDetails -> {
            ReleaseDetailsDestination(session, destination, onBack, backLabel, onPush)
        }

        is LibraryDestination.Work -> {
            WorkDetailScreen(
                session = session,
                workId = destination.workId,
                onBack = onBack,
                backLabel = backLabel,
                onSelectWork = pushWork,
                onSelectAlbum = pushAlbum,
            )
        }

        is LibraryDestination.Person -> {
            PersonScreen(
                session = session,
                artistId = destination.artistId,
                onBack = onBack,
                backLabel = backLabel,
                opens = personOpens,
                onSeeAll = { onPush(LibraryDestination.PersonSection(it)) },
            )
        }

        is LibraryDestination.PersonSection -> {
            PersonSeeAllScreen(
                session = session,
                seeAll = destination.seeAll,
                onBack = onBack,
                backLabel = backLabel,
                opens = personOpens,
            )
        }
    }
}

/** What a tap on a row of a person's page opens, pushed on the library's stack. */
private fun personOpensOf(onPush: (LibraryDestination) -> Unit) =
    PersonOpens(
        onAlbum = { onPush(LibraryDestination.Album(AlbumTarget(it))) },
        onWork = { onPush(LibraryDestination.Work(it)) },
        onPerson = { onPush(LibraryDestination.Person(it)) },
    )

/** What a track's menu opens, pushed on the library's stack. */
internal fun catalogOpensOf(onPush: (LibraryDestination) -> Unit) =
    CatalogOpens(
        album = { onPush(LibraryDestination.Album(it)) },
        work = { onPush(LibraryDestination.Work(it)) },
        person = { onPush(it.destination()) },
    )

/** The page a name opens. */
private fun BridgePersonLink.destination(): LibraryDestination =
    when (this) {
        is BridgePersonLink.Artist -> LibraryDestination.Person(id)
        is BridgePersonLink.Composer -> LibraryDestination.Person(id)
    }

/** An album's Details, whose names and works open their pages. */
@Composable
private fun ReleaseDetailsDestination(
    session: OpenLibrary,
    destination: LibraryDestination.ReleaseDetails,
    onBack: () -> Unit,
    backLabel: String,
    onPush: (LibraryDestination) -> Unit,
) {
    ReleaseDetailsScreen(
        session = session,
        releaseId = destination.releaseId,
        onBack = onBack,
        backLabel = backLabel,
        opens =
            rememberDetailsOpens(
                openPerson = { onPush(it.destination()) },
                openWork = { onPush(LibraryDestination.Work(it)) },
            ),
    )
}

/** The playlists, a playlist's page and History. */
@Composable
private fun PersonalDestinationScreen(
    session: OpenLibrary,
    destination: LibraryDestination,
    onBack: () -> Unit,
    backLabel: String,
    onPush: (LibraryDestination) -> Unit,
) {
    when (destination) {
        is LibraryDestination.Playlist -> {
            PlaylistScreen(session, destination.playlistId, onBack, backLabel)
        }

        LibraryDestination.Playlists -> {
            PlaylistsScreen(
                session = session,
                onBack = onBack,
                backLabel = backLabel,
                onSelectPlaylist = { onPush(LibraryDestination.Playlist(it)) },
            )
        }

        LibraryDestination.History -> {
            HistoryScreen(session = session, onBack = onBack, backLabel = backLabel)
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
    onPush: (LibraryDestination) -> Unit,
) {
    when (destination) {
        LibraryDestination.Settings -> {
            SettingsScreen(
                session = session,
                onBack = onBack,
                onPush = onPush,
            )
        }

        is LibraryDestination.Members -> {
            MembersScreen(session = session, onBack = onBack, opening = destination.opening)
        }

        LibraryDestination.Library -> {
            LibrarySettingsScreen(session = session, onBack = onBack, onPush = onPush)
        }

        LibraryDestination.Sync -> {
            SyncScreen(session = session, actions = actions, onBack = onBack)
        }

        LibraryDestination.Transfers -> {
            TransfersScreen(session = session, onBack = onBack)
        }

        LibraryDestination.Storage -> {
            StorageScreen(session = session, onBack = onBack)
        }
    }
}
