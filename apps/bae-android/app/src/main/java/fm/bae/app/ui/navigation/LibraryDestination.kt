package fm.bae.app.ui.navigation

import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import fm.bae.app.data.PersonSectionRequest
import uniffi.bae_bridge_shared.BridgePersonLink
import uniffi.bae_bridge_shared.BridgeWorkPage

/** The library list a person's page was opened from, which its Back names. */
enum class PersonOrigin {
    ARTISTS,
    COMPOSERS,
    ELSEWHERE,
}

/** An album page's opening: the album, the release it shows first and the track it scrolls to. */
data class AlbumTarget(
    val albumId: String,
    val initialReleaseId: String? = null,
    val initialTrackId: String? = null,
)

sealed interface LibraryDestination {
    /** A page of the catalog: an album, a work or a person. */
    sealed interface Catalog : LibraryDestination

    data class Album(
        val target: AlbumTarget,
    ) : Catalog

    data class Work(
        val workId: String,
    ) : Catalog

    /** The page of an album or a work the library lacks, which shows what the catalogs say of it. */
    sealed interface Lacked : Catalog

    /** The page of an album the library lacks, by the id its catalogs' lists give it. */
    data class LackedAlbum(
        val itemId: String,
    ) : Lacked

    /** The page of a work the library lacks, by its MusicBrainz id. */
    data class LackedWork(
        val workKey: String,
    ) : Lacked

    /** A person's page: an artist's, a composer's or any credited person's, opened from [origin]. */
    data class Person(
        val personId: String,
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

    /** The library's releases and where this phone keeps each one's files, which the person only reads. */
    data object StorageReleases : Setting

    data object Downloads : LibraryDestination

    /** This device's libraries, each opening in place of the open one. */
    data object Libraries : LibraryDestination
}

/**
 * What a track's menu opens, pushed on the library's stack: an album at one of its releases, a work or
 * a person. [LocalCatalogOpens] gives every list its own.
 */
class CatalogOpens(
    val album: (AlbumTarget) -> Unit,
    val work: (BridgeWorkPage) -> Unit,
    val person: (BridgePersonLink) -> Unit,
)

val LocalCatalogOpens =
    staticCompositionLocalOf<CatalogOpens> { error("LibraryScreen provides what a track's menu opens") }

/** A section whose whole list the person opened with See all, with the words that title the screen. */
data class PersonSeeAll(
    val request: PersonSectionRequest,
    val title: String,
)
