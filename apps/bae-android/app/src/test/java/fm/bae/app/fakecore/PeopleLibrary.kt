package fm.bae.app.fakecore

import android.net.Uri
import fm.bae.app.BAND_MEMBER
import fm.bae.app.BROWSE_ALBUMS
import fm.bae.app.BROWSE_WORKS
import fm.bae.app.BridgeFixtures
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.RUN_LIBRARY
import fm.bae.app.plainCreditText
import uniffi.bae_bridge_people.BridgeLackedItem
import uniffi.bae_bridge_people.BridgeListedAlbum
import uniffi.bae_bridge_people.BridgeListedRows
import uniffi.bae_bridge_people.BridgeListedSection
import uniffi.bae_bridge_people.BridgeListedWork
import uniffi.bae_bridge_people.BridgeMembershipDiscogsPages
import uniffi.bae_bridge_people.BridgePeopleListRows
import uniffi.bae_bridge_people.BridgePersonMember
import uniffi.bae_bridge_people.BridgePersonSectionKind
import uniffi.bae_bridge_people.BridgePersonWork
import uniffi.bae_bridge_shared.BridgeAlbum
import uniffi.bae_bridge_shared.BridgeAlbumAppearance

/** The browse library with its artists' albums and composers' works. */
internal object PeopleLibrary {
    /**
     * How many albums of a section a phone's page shows, as core does, which lists them as rows.
     */
    private const val ALBUMS_SHOWN = 5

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

    /**
     * A section of the [albums] the library holds and then the [lacked] ones. [discogsPage] is where the notice under
     * the page's section opens, and [wholeListDiscogsPage] where the one under See all does.
     */
    fun albumSection(
        kind: BridgePersonSectionKind,
        albums: List<BridgeAlbumAppearance>,
        lacked: List<BridgeLackedItem> = emptyList(),
        discogsPage: Uri? = null,
        wholeListDiscogsPage: Uri? = null,
        most: Int = ALBUMS_SHOWN,
    ): PersonSectionModel {
        val rows = albums.map(BridgeListedAlbum::Held) + lacked.map(BridgeListedAlbum::Lacked)
        return PersonSectionModel(
            section(kind, rows.size, albums.size, shown = minOf(most, rows.size), most = most, discogsPage = discogsPage),
            PersonSectionRows.Listed(BridgeListedRows.Albums(rows, rows.size.toULong(), wholeListDiscogsPage)),
        )
    }

    /** The Works section of the credited [works], of which the page shows the first [shown] rows. */
    fun workSection(
        works: List<BridgePersonWork>,
        shown: Int,
    ) = listedWorkSection(works.map(BridgeListedWork::Credited), shown)

    /** The Works section of [rows], of which the page shows the first [shown]; a work's parts count no work. */
    fun listedWorkSection(
        rows: List<BridgeListedWork>,
        shown: Int,
    ): PersonSectionModel {
        val works = rows.filterNot { it is BridgeListedWork.Credited && it.work.part }
        val held = works.count { it !is BridgeListedWork.Lacked }
        return PersonSectionModel(
            section(BridgePersonSectionKind.Works, works.size, held, shown, most = 5, showsSeeAll = shown < rows.size),
            PersonSectionRows.Listed(BridgeListedRows.Works(rows, shown.toULong())),
        )
    }

    fun memberSection(
        kind: BridgePersonSectionKind,
        name: String,
        discogsPage: Uri? = null,
    ) = membersSection(
        kind,
        listOf(BridgePersonMember(BrowseLibrary.personId(name), name, null, listOf("Piano"))),
        discogsPages = BridgeMembershipDiscogsPages(discogsPage, discogsPage),
    )

    /** A membership section of [members], of which the page shows at most [most]. */
    fun membersSection(
        kind: BridgePersonSectionKind,
        members: List<BridgePersonMember>,
        most: Int = 5,
        discogsPages: BridgeMembershipDiscogsPages = BridgeMembershipDiscogsPages(null, null),
    ) = PersonSectionModel(
        section(kind, members.size, members.size, shown = minOf(members.size, most), most = most),
        PersonSectionRows.Members(
            BridgePeopleListRows.PersonMembers(members, members.size.toULong(), discogsPages),
        ),
    )

    private fun section(
        kind: BridgePersonSectionKind,
        count: Int,
        held: Int,
        shown: Int,
        most: Int,
        showsSeeAll: Boolean = count > shown,
        discogsPage: Uri? = null,
    ) = BridgeListedSection(kind, count.toULong(), held.toULong(), shown.toULong(), most.toULong(), showsSeeAll, discogsPage)
}
