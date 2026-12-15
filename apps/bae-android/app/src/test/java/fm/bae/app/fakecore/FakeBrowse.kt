package fm.bae.app.fakecore

import uniffi.bae_bridge_albums.AlbumSectionsSubscription
import uniffi.bae_bridge_albums.BridgeAlbumsListRows
import uniffi.bae_bridge_albums.BridgeLibraryBrowseSection
import uniffi.bae_bridge_albums.NoHandle
import uniffi.bae_bridge_shared.BridgeArtistSummary

/** The sections of the album grid grouped by artist, which the app pulls once and which stay as the test gave them. */
internal class FakeAlbumSectionsSubscription(
    line: AnswerLine?,
    sections: List<BridgeLibraryBrowseSection>,
) : AlbumSectionsSubscription(NoHandle) {
    private val pulls = PullChannel<List<BridgeLibraryBrowseSection>>(line).also { it.deliver(sections) }

    override suspend fun next(): List<BridgeLibraryBrowseSection> = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** The artist list as the bridge lists it, over [artists] in the order a test gives them. */
internal class FakeArtistList(
    line: AnswerLine?,
    artists: List<BridgeArtistSummary>,
) : FakeList<BridgeArtistSummary>(
        artists,
        idOf = { it.personId },
        wrap = { BridgeAlbumsListRows.Artists(it) },
        line = line,
    )
