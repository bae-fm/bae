package fm.bae.app.data

import uniffi.bae_bridge_people.BridgeLackedItem
import uniffi.bae_bridge_people.BridgePersonMember
import uniffi.bae_bridge_people.BridgePersonWork
import uniffi.bae_bridge_shared.BridgeAlbumAppearance
import uniffi.bae_bridge_shared.BridgeWorkSummary

/** One row of a section of a person's page: an album, a work of the Works section, or a member of a band. */
sealed interface PersonRow {
    /** A stable key for the row across deliveries. */
    val key: String

    data class Album(
        val appearance: BridgeAlbumAppearance,
    ) : PersonRow {
        override val key: String get() = "album-${appearance.album.id}"
    }

    /** A work, which the page indents as a part of the work heading its group when [work] says so. */
    data class Work(
        val work: BridgePersonWork,
    ) : PersonRow {
        override val key: String get() = "work-${work.id}"
    }

    /** A work the library holds that a catalog lists for the person, whom no credit of the library lists on it. */
    data class CataloguedWork(
        val work: BridgeWorkSummary,
    ) : PersonRow {
        override val key: String get() = "catalogued-work-${work.workId}"
    }

    /** An album a catalog lists for the person that the library lacks. */
    data class LackedAlbum(
        val item: BridgeLackedItem,
    ) : PersonRow {
        override val key: String get() = "lacked-album-${item.id}"
    }

    /** A work a catalog lists for the person that the library lacks. */
    data class LackedWork(
        val item: BridgeLackedItem,
    ) : PersonRow {
        override val key: String get() = "lacked-work-${item.id}"
    }

    /** A person or band of the Members or Member of section, with what the person plays there. */
    data class Member(
        val member: BridgePersonMember,
    ) : PersonRow {
        override val key: String get() = "member-${member.personId}"
    }
}
