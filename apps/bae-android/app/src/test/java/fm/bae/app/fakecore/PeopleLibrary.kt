package fm.bae.app.fakecore

import fm.bae.app.BAND_MEMBER
import fm.bae.app.BROWSE_ALBUMS
import fm.bae.app.BROWSE_WORKS
import fm.bae.app.BridgeFixtures
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.RUN_LIBRARY
import fm.bae.app.plainCreditText
import uniffi.bae_bridge_people.BridgePeopleListRows
import uniffi.bae_bridge_people.BridgePersonMember
import uniffi.bae_bridge_people.BridgePersonSection
import uniffi.bae_bridge_people.BridgePersonSectionKind
import uniffi.bae_bridge_people.BridgePersonWork
import uniffi.bae_bridge_shared.BridgeAlbum
import uniffi.bae_bridge_shared.BridgeAlbumAppearance

/** The browse library with its artists' albums and composers' works. */
internal object PeopleLibrary {
    fun device(bandMembers: Boolean = false) =
        FakeCoreState(listOf(FakeCoreState.deviceLibrary("people-library", RUN_LIBRARY))) { _, line ->
            FakeCoreState.withStartValues(BrowseLibrary.handle(line, bandMembers))
        }

    fun pages(
        line: AnswerLine,
        bandMembers: Boolean,
    ): PersonPages {
        val names = BROWSE_ALBUMS.map { it.artist } + BROWSE_WORKS.map { it.composer }
        val pages = names.distinct().associate { BrowseLibrary.personId(it) to page(it) }.toMutableMap()
        if (bandMembers) {
            val band = pages.getValue(BrowseLibrary.personId(HARBOR_ARTIST))
            band.sections += memberSection(BridgePersonSectionKind.Members, BAND_MEMBER)
            pages[BrowseLibrary.personId(BAND_MEMBER)] =
                PersonPageModel(
                    BrowseLibrary.personHead(BAND_MEMBER),
                    mutableListOf(memberSection(BridgePersonSectionKind.MemberOf, HARBOR_ARTIST)),
                )
        }
        return PersonPages(line, pages)
    }

    fun page(name: String): PersonPageModel {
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
        val sections = listOfNotNull(albumSection(albums)).toMutableList()
        if (works.isNotEmpty()) sections += workSection(works)
        return PersonPageModel(BrowseLibrary.personHead(name), sections)
    }

    private fun albumSection(albums: List<BridgeAlbum>): PersonSectionModel? =
        albums.takeIf { it.isNotEmpty() }?.let {
            albumSection(
                BridgePersonSectionKind.Albums,
                albums.sortedBy { it.title }.map { album -> BridgeAlbumAppearance(album, false, null) },
            )
        }

    fun albumSection(
        kind: BridgePersonSectionKind,
        albums: List<BridgeAlbumAppearance>,
    ) = PersonSectionModel(section(kind, albums.size, shown = minOf(2, albums.size)), BridgePeopleListRows.Albums(albums))

    fun workSection(works: List<BridgePersonWork>): PersonSectionModel {
        val roots = works.filterNot { it.part }
        val shownIds = roots.take(WORKS_SHOWN).map { it.pageWorkId }.toSet()
        val shown = works.count { it.pageWorkId in shownIds }
        return PersonSectionModel(
            BridgePersonSection(BridgePersonSectionKind.Works, roots.size.toULong(), shown.toULong(), roots.size > WORKS_SHOWN),
            BridgePeopleListRows.PersonWorks(works),
        )
    }

    private const val WORKS_SHOWN = 5

    fun memberSection(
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
