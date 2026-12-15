package fm.bae.app.fakecore

import fm.bae.app.BAND_MEMBER
import fm.bae.app.BROWSE_ALBUMS
import fm.bae.app.BROWSE_WORKS
import fm.bae.app.BridgeFixtures
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.RUN_LIBRARY
import fm.bae.app.plainCreditText
import uniffi.bae_bridge_people.BridgePeopleListRows
import uniffi.bae_bridge_people.BridgePersonHead
import uniffi.bae_bridge_people.BridgePersonMember
import uniffi.bae_bridge_people.BridgePersonSection
import uniffi.bae_bridge_people.BridgePersonSectionKind
import uniffi.bae_bridge_people.BridgePersonWork
import uniffi.bae_bridge_shared.BridgeAlbum
import uniffi.bae_bridge_shared.BridgeAlbumAppearance
import uniffi.bae_bridge_shared.BridgeLookupCatalog

/** The browse library with its artists' albums and composers' works. */
internal object PeopleLibrary {
    fun device(bandMembers: Boolean = false) =
        FakeCoreState(listOf(FakeCoreState.deviceLibrary("people-library", RUN_LIBRARY))) { _, line ->
            val handle = FakeCoreState.withStartValues(BrowseLibrary.handle(line))
            val artists = BROWSE_ALBUMS.map { it.artist }.distinct()
            val composers = BROWSE_WORKS.map { it.composer }.distinct()
            val pages = (artists + composers).associate { BrowseLibrary.personId(it) to page(it) }.toMutableMap()
            if (bandMembers) {
                val band = pages.getValue(BrowseLibrary.personId(HARBOR_ARTIST))
                band.sections += memberSection(BridgePersonSectionKind.Members, BAND_MEMBER)
                pages[BrowseLibrary.personId(BAND_MEMBER)] =
                    PersonPageModel(head(BAND_MEMBER), mutableListOf(memberSection(BridgePersonSectionKind.MemberOf, HARBOR_ARTIST)))
            }
            handle.people().personPages = PersonPages(line, pages)
            handle
        }

    private fun page(name: String): PersonPageModel {
        val albums = BrowseLibrary.albums.filter { plainCreditText(it.artistLine) == name }
        val works =
            BROWSE_WORKS.filter { it.composer == name }.sortedBy { it.title }.mapIndexed { index, work ->
                val id = BrowseLibrary.workId(work.title)
                BridgePersonWork(
                    index.toLong(),
                    BridgeFixtures.workSummary(id, work.title).copy(composerNames = name),
                    part = false,
                    pageWorkId = id,
                )
            }
        return PersonPageModel(head(name), listOfNotNull(albumSection(albums), workSection(works, works.size)).toMutableList())
    }

    fun head(name: String) =
        BridgePersonHead(
            personId = BrowseLibrary.personId(name),
            name = name,
            picture = null,
            alsoKnownAs = null,
            linked = emptyList(),
            unlinked = listOf(BridgeLookupCatalog.MUSIC_BRAINZ, BridgeLookupCatalog.DISCOGS),
        )

    private fun albumSection(albums: List<BridgeAlbum>): PersonSectionModel? =
        albums.takeIf { it.isNotEmpty() }?.let {
            PersonSectionModel(
                section(BridgePersonSectionKind.Albums, albums.size, shown = minOf(2, albums.size)),
                BridgePeopleListRows.Albums(albums.sortedBy { it.title }.map { album -> BridgeAlbumAppearance(album, false, null) }),
            )
        }

    fun workSection(
        works: List<BridgePersonWork>,
        count: Int,
        shown: Int = works.size,
    ): PersonSectionModel? =
        works.takeIf { it.isNotEmpty() }?.let {
            PersonSectionModel(
                BridgePersonSection(BridgePersonSectionKind.Works, count.toULong(), shown.toULong(), shown < works.size),
                BridgePeopleListRows.PersonWorks(works),
            )
        }

    private fun memberSection(
        kind: BridgePersonSectionKind,
        name: String,
    ) = PersonSectionModel(
        section(kind, 1),
        BridgePeopleListRows.PersonMembers(listOf(BridgePersonMember(BrowseLibrary.personId(name), name, null, listOf("Piano")))),
    )

    private fun section(
        kind: BridgePersonSectionKind,
        count: Int,
        shown: Int = count,
    ) = BridgePersonSection(kind, count.toULong(), shown.toULong(), count > shown)
}
