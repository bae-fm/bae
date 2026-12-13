package fm.bae.app.shots

import fm.bae.app.BridgeFixtures
import fm.bae.app.ui.PreviewData
import uniffi.bae_bridge.BridgePlaylistAddTarget
import uniffi.bae_bridge.BridgePlaylistCover
import uniffi.bae_bridge.BridgePlaylistListRow
import uniffi.bae_bridge.BridgeSharing

/** The person's playlists as the boards draw them, on Playlists and in the Add to playlist sheet. */
internal val boardPlaylists: List<BridgePlaylistListRow> =
    listOf(
        boardPlaylist(
            "late-night",
            "Late night",
            BridgeSharing.HOUSEHOLD,
            12uL,
            listOf("Low Tide Hours", "Copper Sky", "Small Hours", "Paper Lanterns"),
        ),
        boardPlaylist(
            "kitchen-radio",
            "Kitchen radio",
            BridgeSharing.HOUSEHOLD,
            40uL,
            listOf("Copper Sky", "Winter Kitchen", "Glass Harbor", "Field Recordings"),
        ),
        boardPlaylist("running", "Running", BridgeSharing.PRIVATE, 18uL, listOf("Small Hours", "Northbound")),
        boardPlaylist("for-ana", "For Ana", BridgeSharing.PRIVATE, 9uL, listOf("Glass Harbor", "Long Weekend")),
    )

private fun boardPlaylist(
    id: String,
    name: String,
    sharing: BridgeSharing,
    tracks: ULong,
    covers: List<String>,
) = BridgeFixtures.playlistRow(id = id, name = name, sharing = sharing).let { row ->
    row.copy(
        playlist =
            row.playlist.copy(
                // The board draws four covers as a grid and fewer as the first one alone.
                cover =
                    if (covers.size == 4) {
                        BridgePlaylistCover.Grid(covers = covers.map { PreviewData.imageRef(it) })
                    } else {
                        BridgePlaylistCover.Single(PreviewData.imageRef(covers.first()))
                    },
                trackCount = row.playlist.trackCount.copy(count = tracks),
            ),
    )
}

/** The playlist rows the Add to playlist sheet shows. */
internal val boardPlaylistAddTargets =
    boardPlaylists.map { row ->
        BridgePlaylistAddTarget(playlist = row.playlist)
    }
