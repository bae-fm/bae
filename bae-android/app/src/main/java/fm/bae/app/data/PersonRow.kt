package fm.bae.app.data

import uniffi.bae_bridge.BridgeAlbumAppearance
import uniffi.bae_bridge.BridgeWorkSummary

/** One row of a section of a person's page: an album, or a work of the Works section. */
internal sealed interface PersonRow {
    /** A stable key for the row across deliveries. */
    val key: String

    data class Album(
        val appearance: BridgeAlbumAppearance,
    ) : PersonRow {
        override val key: String get() = "album-${appearance.album.id}"
    }

    /** A work, listed as a [part] of the work heading its group when the page indents it. */
    data class Work(
        val work: BridgeWorkSummary,
        val part: Boolean,
        val rowId: Long,
    ) : PersonRow {
        override val key: String get() = "work-$rowId"
    }
}
