package fm.bae.app.data

import uniffi.bae_bridge.BridgeAlbumAppearance
import uniffi.bae_bridge.BridgeComposerDetailItem

/** One row of a section of a person's page: an album, or a work of the Works section. */
internal sealed interface PersonRow {
    /** A stable key for the row across deliveries. */
    val key: String

    data class Album(
        val appearance: BridgeAlbumAppearance,
    ) : PersonRow {
        override val key: String get() = "album-${appearance.album.id}"
    }

    /** A work, which the page indents as a part of the work heading its group when [item] says so. */
    data class Work(
        val item: BridgeComposerDetailItem.Work,
        val rowId: Long,
    ) : PersonRow {
        override val key: String get() = "work-$rowId"
    }
}
