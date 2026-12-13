package fm.bae.app.shots

import androidx.compose.runtime.Composable
import fm.bae.app.BridgeFixtures
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.library.AndroidPlaylistHeader
import org.junit.Test
import uniffi.bae_bridge_playlists.BridgePlaylistCover
import uniffi.bae_bridge_playlists.BridgePlaylistSummary
import uniffi.bae_bridge_playlists.BridgeSharing
import uniffi.bae_bridge_shared.BridgeMemberRef

/** The component shots of `AndroidPlaylistHeader`, one for each row of its preview. */
class AndroidPlaylistHeaderShots : BaeBoardShot() {
    @Test
    fun androidComponentPlaylistHeaderPlaylist() =
        component("android.component.playlist-header.playlist") { Header(playlistHeaderSummary(name = "Late night")) }

    @Test
    fun androidComponentPlaylistHeaderLongName() =
        component("android.component.playlist-header.long-name") {
            Header(playlistHeaderSummary(name = "Sunday mornings in the kitchen"))
        }
}

@Composable
private fun Header(summary: BridgePlaylistSummary) = Covers { AndroidPlaylistHeader(summary, onPlay = {}) }

/** The preview's playlist, whose rows change only what they are named for. */
private fun playlistHeaderSummary(name: String) =
    BridgeFixtures
        .playlistSummary(
            name = name,
            sharing = BridgeSharing.HOUSEHOLD,
            cover =
                BridgePlaylistCover.Grid(
                    covers =
                        listOf("Low Tide Hours", "Copper Sky", "Small Hours", "Paper Lanterns").map {
                            PreviewData.imageRef(it)
                        },
                ),
        ).copy(owner = BridgeMemberRef(member = "person-1", name = "Ana", initials = "A", avatarVersion = null))
