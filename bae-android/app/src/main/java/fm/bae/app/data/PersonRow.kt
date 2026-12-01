package fm.bae.app.data

import uniffi.bae_bridge.BridgeAlbumAppearance
import uniffi.bae_bridge.BridgeComposerDetailRow

/** One row of a section of a person's page: an album, or a work row of the Works section. */
internal sealed interface PersonRow {
    /** A stable key for the row across deliveries. */
    val key: String

    data class Album(
        val appearance: BridgeAlbumAppearance,
    ) : PersonRow {
        override val key: String get() = "album-${appearance.album.id}"
    }

    data class Work(
        val row: BridgeComposerDetailRow,
    ) : PersonRow {
        override val key: String get() = "work-${row.id}"
    }
}
