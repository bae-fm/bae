package fm.bae.app.data

import uniffi.bae_bridge.BridgeAlbumAppearance
import uniffi.bae_bridge.BridgeComposerDetailItem
import uniffi.bae_bridge.BridgePersonMember

/** One row of a section of a person's page: an album, a work of the Works section, or a member of a band. */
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

    /** A person or band of the Members or Member of section, with what the person plays there. */
    data class Member(
        val member: BridgePersonMember,
    ) : PersonRow {
        override val key: String get() = "member-${member.artistId}"
    }
}
