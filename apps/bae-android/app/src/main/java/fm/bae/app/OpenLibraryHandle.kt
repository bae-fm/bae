package fm.bae.app

import uniffi.bae_bridge.AppHandle
import uniffi.bae_bridge.AppHandleInterface
import uniffi.bae_bridge_albums.BridgeAlbumsInterface
import uniffi.bae_bridge_people.BridgePeopleInterface
import uniffi.bae_bridge_playback.BridgePlaybackInterface
import uniffi.bae_bridge_playlists.BridgePlaylistsInterface
import uniffi.bae_bridge_settings.BridgeSettingsInterface
import uniffi.bae_bridge_sync.BridgeSyncInterface
import uniffi.bae_bridge_transfers.BridgeTransfersInterface

/**
 * The bridge handle of one open library: every call the app makes on it, and
 * closing it, which only the open library that owns it does.
 */
interface OpenLibraryHandle :
    AppHandleInterface,
    AutoCloseable {
    val albumsArea: BridgeAlbumsInterface get() = albums()
    val peopleArea: BridgePeopleInterface get() = people()
    val playbackArea: BridgePlaybackInterface get() = playback()
    val playlistsArea: BridgePlaylistsInterface get() = playlists()
    val settingsArea: BridgeSettingsInterface get() = settings()
    val transfersArea: BridgeTransfersInterface get() = transfers()
    val syncArea: BridgeSyncInterface get() = sync()
}

/** The bridge's own [AppHandle] as the [OpenLibraryHandle] an open library owns. */
class BridgeLibraryHandle(
    handle: AppHandle,
) : OpenLibraryHandle,
    AppHandleInterface by handle,
    AutoCloseable by handle
