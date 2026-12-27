package fm.bae.app.fakecore

import android.net.Uri
import fm.bae.app.BAND_MEMBER
import fm.bae.app.BROWSE_ALBUMS
import fm.bae.app.BROWSE_WORKS
import fm.bae.app.BridgeFixtures
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.RUN_LIBRARY
import fm.bae.app.plainCreditText
import uniffi.bae_bridge_people.BridgeMembershipDiscogsPages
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
        // No person of the browse library has more than five works, so the page shows each row.
        if (works.isNotEmpty()) sections += workSection(works, shown = works.size)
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
    ) = PersonSectionModel(
        section(kind, albums.size, shown = minOf(2, albums.size), most = 2),
        BridgePeopleListRows.Albums(albums, albums.size.toULong()),
    )

    /** The Works section of [works], of which the page shows the first [shown] rows. */
    fun workSection(
        works: List<BridgePersonWork>,
        shown: Int,
    ) = PersonSectionModel(
        section(BridgePersonSectionKind.Works, works.count { !it.part }, shown, most = 5, showsSeeAll = shown < works.size),
        BridgePeopleListRows.PersonWorks(works, shown.toULong()),
    )

    fun memberSection(
        kind: BridgePersonSectionKind,
        name: String,
        discogsPage: Uri? = null,
    ) = PersonSectionModel(
        section(kind, 1, shown = 1, most = 5),
        BridgePeopleListRows.PersonMembers(
            listOf(BridgePersonMember(BrowseLibrary.personId(name), name, null, listOf("Piano"))),
            1uL,
            BridgeMembershipDiscogsPages(discogsPage, discogsPage),
        ),
    )

    private fun section(
        kind: BridgePersonSectionKind,
        count: Int,
        shown: Int,
        most: Int,
        showsSeeAll: Boolean = count > shown,
    ) = BridgePersonSection(kind, count.toULong(), shown.toULong(), most.toULong(), showsSeeAll)
}
