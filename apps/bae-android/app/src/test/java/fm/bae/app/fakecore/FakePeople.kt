package fm.bae.app.fakecore

import uniffi.bae_bridge_people.BridgeAlbumLayout
import uniffi.bae_bridge_people.BridgeCataloguedSection
import uniffi.bae_bridge_people.BridgeComposerDetailRow
import uniffi.bae_bridge_people.BridgeKeptName
import uniffi.bae_bridge_people.BridgeLackedWork
import uniffi.bae_bridge_people.BridgeOpenPersonPage
import uniffi.bae_bridge_people.BridgePeople
import uniffi.bae_bridge_people.BridgePeopleList
import uniffi.bae_bridge_people.BridgePeopleListCount
import uniffi.bae_bridge_people.BridgePeopleListRows
import uniffi.bae_bridge_people.BridgePeoplePagedList
import uniffi.bae_bridge_people.BridgePersonEdit
import uniffi.bae_bridge_people.BridgeWorkChild
import uniffi.bae_bridge_people.BridgeWorkReleaseSummary
import uniffi.bae_bridge_people.BridgeWorkSections
import uniffi.bae_bridge_people.CatalogArtistSearchSubscription
import uniffi.bae_bridge_people.CatalogPeopleSubscription
import uniffi.bae_bridge_people.LackedWorkSubscription
import uniffi.bae_bridge_people.MergePreviewSubscription
import uniffi.bae_bridge_people.NoHandle
import uniffi.bae_bridge_people.PeopleListCountSubscription
import uniffi.bae_bridge_people.PeopleListPageSubscription
import uniffi.bae_bridge_people.PersonEditTextSubscription
import uniffi.bae_bridge_people.PersonGallerySubscription
import uniffi.bae_bridge_people.PersonHeadSubscription
import uniffi.bae_bridge_people.PersonListingSubscription
import uniffi.bae_bridge_people.PersonListingViewSubscription
import uniffi.bae_bridge_people.PersonPictureSubscription
import uniffi.bae_bridge_people.PersonPicturesSubscription
import uniffi.bae_bridge_people.PersonShownTextSubscription
import uniffi.bae_bridge_people.PersonSourceMenusSubscription
import uniffi.bae_bridge_people.PersonSourcePicturesSubscription
import uniffi.bae_bridge_people.SourcePictureKeptSubscription
import uniffi.bae_bridge_people.WorkHeadSubscription
import uniffi.bae_bridge_people.WorkPartsSubscription
import uniffi.bae_bridge_people.WorkReleasesSubscription
import uniffi.bae_bridge_people.WorkSectionsSubscription
import uniffi.bae_bridge_people.WorkTracksSubscription
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgeLookupCatalog
import uniffi.bae_bridge_shared.BridgeRowsOnScreen
import uniffi.bae_bridge_shared.BridgeTrackRow
import uniffi.bae_bridge_shared.BridgeWorkSummary
import java.util.concurrent.ConcurrentHashMap

internal typealias FakePeoplePages<Row> = FakeListPaging<Row, BridgePeopleListRows, BridgePeopleListCount>

/**
 * The test library's people and works reads. Media browser tests supply paged lists. The phone's people tests
 * supply person pages, picture and catalog answers, and merge previews through [personPages].
 */
internal class FakePeople(
    private val line: AnswerLine?,
    private val composerRows: Map<String, List<BridgeComposerDetailRow>>,
    private val workChildren: Map<String, List<BridgeWorkChild>>,
    private val workHeads: Map<String, BridgeWorkSummary> = emptyMap(),
    private val workReleases: Map<String, List<BridgeWorkReleaseSummary>> = emptyMap(),
    private val workTracks: Map<String, List<BridgeListedTrack>> = emptyMap(),
    private val workSections: Map<String, BridgeWorkSections> = emptyMap(),
    private val workParts: Map<String, List<BridgeWorkSummary>> = emptyMap(),
) : BridgePeople(NoHandle) {
    /** The people whose page the app said is open, in order. */
    val personPagesOpened = mutableListOf<String>()

    /** The people whose page the app has since closed, in order. */
    val personPagesClosed = mutableListOf<String>()

    /** The people whose page the app asked the head of, in order. */
    val personHeadsRead = mutableListOf<String>()

    /** The works whose page the app asked the head of, in order. */
    val workHeadsRead = mutableListOf<String>()

    private var suppliedPages: Lazy<PersonPages>? = null
    val personPages: PersonPages? get() = suppliedPages?.value

    fun providePersonPages(create: () -> PersonPages) {
        check(suppliedPages == null) { "the fake already has person pages" }
        suppliedPages = lazy(create)
    }

    private fun pages(method: String): PersonPages = personPages ?: unfaked(method)

    override fun openPersonPage(personId: String): BridgeOpenPersonPage {
        personPagesOpened += personId
        return FakeOpenPersonPage { personPagesClosed += personId }
    }

    override fun subscribePersonHead(): PersonHeadSubscription {
        val requests = personHeadsRead
        return FakePersonHeadSubscription(pages("subscribePersonHead").openHead()) { requests += it }
    }

    override fun subscribeListView(
        list: BridgePeopleList,
        rows: BridgeRowsOnScreen,
    ) = pages("subscribeListView").openView(list, rows)

    override fun subscribeListCount(list: BridgePeopleList) = pages("subscribeListCount").openCount(list)

    override fun subscribePersonPictures(personId: String): PersonPicturesSubscription =
        personPages?.pictures(personId) ?: FakePersonPicturesSubscription(line)

    override fun subscribePersonPicture(
        personId: String,
        pictureId: String,
    ): PersonPictureSubscription = FakePersonPictureSubscription(line)

    override fun subscribeMergePreview(
        firstId: String,
        secondId: String,
    ): MergePreviewSubscription = pages("subscribeMergePreview").mergePreview(firstId, secondId)

    override fun subscribePersonEditText(): PersonEditTextSubscription =
        FakePersonEditTextSubscription(pages("subscribePersonEditText").openEditText())

    override fun subscribePersonShownText(
        personId: String,
        deviceLanguage: String,
    ): PersonShownTextSubscription = pages("subscribePersonShownText").shownText(personId, deviceLanguage)

    override suspend fun linkPersonCatalogRecord(
        personId: String,
        catalog: BridgeLookupCatalog,
        recordId: String,
    ) = pages("linkPersonCatalogRecord").link(personId, catalog, recordId)

    override suspend fun editPerson(
        personId: String,
        edit: BridgePersonEdit,
    ) = pages("editPerson").edit(personId, edit)

    override fun subscribePersonListing(
        personId: String,
        albumLayout: BridgeAlbumLayout,
    ): PersonListingSubscription = personPages?.listing(personId) ?: FakePersonListingSubscription(line)

    override fun subscribePersonListingView(
        personId: String,
        section: BridgeCataloguedSection,
        rows: BridgeRowsOnScreen,
    ): PersonListingViewSubscription = pages("subscribePersonListingView").openListingView(personId, section, rows)

    override fun subscribePersonListingCount(
        personId: String,
        section: BridgeCataloguedSection,
    ): PeopleListCountSubscription = pages("subscribePersonListingCount").openListingCount(personId, section)

    override suspend fun fetchCatalogCoverBytes(url: String): ByteArray? = pages("fetchCatalogCoverBytes").catalogCoverBytes(url)

    override suspend fun subscribePersonSourceMenus(
        personId: String,
        language: String?,
    ): PersonSourceMenusSubscription = pages("subscribePersonSourceMenus").sourceMenus(personId, language)

    override suspend fun subscribePersonSourcePictures(personId: String): PersonSourcePicturesSubscription =
        pages("subscribePersonSourcePictures").sourcePictures(personId)

    override suspend fun subscribePersonGallery(personId: String): PersonGallerySubscription =
        pages("subscribePersonGallery").gallery(personId)

    override suspend fun sourcePictureBytes(url: String): ByteArray = pages("sourcePictureBytes").sourcePictureBytes(url)

    override fun subscribeSourcePictureKept(
        personId: String,
        url: String,
    ): SourcePictureKeptSubscription = pages("subscribeSourcePictureKept").subscribeSourceKept(personId, url)

    override suspend fun subscribeCatalogArtistSearch(
        catalog: BridgeLookupCatalog,
        name: String,
    ): CatalogArtistSearchSubscription = pages("subscribeCatalogArtistSearch").catalogSearch(catalog, name)

    override suspend fun subscribeCatalogPeople(name: String): CatalogPeopleSubscription = unfaked("subscribeCatalogPeople")

    override suspend fun keepPersonSourcePicture(
        personId: String,
        url: String,
    ): String = pages("keepPersonSourcePicture").keepSource(personId, url)

    override suspend fun keepPersonPicture(
        personId: String,
        bytes: ByteArray,
        originUrl: String?,
    ): String = pages("keepPersonPicture").keepPicture(personId, bytes, originUrl)

    override suspend fun setMainPersonPicture(
        personId: String,
        pictureId: String,
    ) = pages("setMainPersonPicture").mainPicture(personId, pictureId)

    override suspend fun removePersonPicture(
        personId: String,
        pictureId: String,
    ) = pages("removePersonPicture").removePicture(personId, pictureId)

    private val workHeadReads = mutableListOf<FakeDetailRead<String, BridgeWorkSummary>>()
    private val removedWorks = ConcurrentHashMap.newKeySet<String>()

    /** Take the work [workId] from the library, as a change on another device does: the open head reads answer none. */
    fun removeWork(workId: String) {
        removedWorks += workId
        synchronized(workHeadReads) { workHeadReads.toList() }.forEach { it.reload() }
    }

    /** The pages of works the library lacks, by their MusicBrainz ids, which a test gives. */
    val lackedWorks = mutableMapOf<String, BridgeLackedWork>()

    override fun subscribeLackedWork(): LackedWorkSubscription =
        FakeLackedWorkSubscription(FakeDetailRead<String, BridgeLackedWork>(line) { lackedWorks[it] })

    override fun subscribeWorkHead(): WorkHeadSubscription {
        val requests = workHeadsRead
        val read =
            FakeDetailRead<String, BridgeWorkSummary>(line) { id -> workHeads[id].takeUnless { id in removedWorks } }
        synchronized(workHeadReads) { workHeadReads += read }
        return FakeWorkHeadSubscription(read) { requests += it }
    }

    // A work with a head has the parts a test gives it, or none.
    override fun subscribeWorkParts(): WorkPartsSubscription =
        FakeWorkPartsSubscription(FakeDetailRead(line) { if (it in workHeads) workParts[it].orEmpty() else null })

    override fun subscribeWorkReleases(): WorkReleasesSubscription = FakeWorkReleasesSubscription(FakeDetailRead(line) { workReleases[it] })

    private val workTrackReads = mutableListOf<FakeDetailRead<String, List<BridgeTrackRow>>>()

    @Volatile private var currentTrack: FakeCurrentTrack? = null

    /** Mark the row of [track] in each work's tracks, as core's read does when playback names it. */
    fun markCurrentTrack(track: FakeCurrentTrack?) {
        currentTrack = track
        synchronized(workTrackReads) { workTrackReads.toList() }.forEach { it.reload() }
    }

    override fun subscribeWorkTracks(): WorkTracksSubscription =
        FakeWorkTracksSubscription(
            FakeDetailRead<String, List<BridgeTrackRow>>(line) { id ->
                workTracks[id]?.map { BridgeTrackRow(track = it, current = currentTrack.markOf(it.trackId)) }
            }.also { synchronized(workTrackReads) { workTrackReads += it } },
        )

    override fun subscribeWorkSections(): WorkSectionsSubscription = FakeWorkSectionsSubscription(FakeDetailRead(line) { workSections[it] })

    override suspend fun readWorkItem(workId: String): BridgeWorkSummary? = null

    override suspend fun mergePeople(
        personId: String,
        otherPersonId: String,
        kept: BridgeKeptName,
    ) {
        pages("mergePeople").merge(personId, otherPersonId, kept)
    }

    private val composerPages = mutableMapOf<String, FakePeoplePages<BridgeComposerDetailRow>>()
    private val workPages = mutableMapOf<String, FakePeoplePages<BridgeWorkChild>>()

    fun composerPages(personId: String): FakePeoplePages<BridgeComposerDetailRow> =
        composerPages.getOrPut(personId) {
            FakeListPaging(composerRows[personId].orEmpty(), { BridgePeopleListRows.ComposerPage(it) }, ::peopleCount, line = line)
        }

    private fun workPages(workId: String): FakePeoplePages<BridgeWorkChild> =
        workPages.getOrPut(workId) {
            FakeListPaging(workChildren[workId].orEmpty(), { BridgePeopleListRows.WorkChildren(it) }, ::peopleCount, line = line)
        }

    private fun pages(list: BridgePeoplePagedList): FakePeoplePages<*> =
        when (list) {
            is BridgePeoplePagedList.ComposerPage -> composerPages(list.personId)
            is BridgePeoplePagedList.WorkChildren -> workPages(list.workId)
        }

    override fun subscribeListPage(
        list: BridgePeoplePagedList,
        offset: ULong,
        limit: ULong,
    ): PeopleListPageSubscription {
        val read = pages(list).openPage(offset, limit)
        return object : PeopleListPageSubscription(NoHandle) {
            override suspend fun next() = read.next()

            override suspend fun cancel() = read.cancel()

            override fun close() = read.cancel()
        }
    }

    override fun subscribeListPageCount(list: BridgePeoplePagedList): PeopleListCountSubscription {
        val read = pages(list).openCount()
        return object : PeopleListCountSubscription(NoHandle) {
            override suspend fun next() = read.next()

            override suspend fun cancel() = read.cancel()

            override fun close() = read.cancel()
        }
    }
}

private fun peopleCount(size: Int): BridgePeopleListCount = BridgePeopleListCount(size.toULong(), size.toULong())

/** A person's page that the app says is open, until the app closes it. */
private class FakeOpenPersonPage(
    private val onClose: () -> Unit,
) : BridgeOpenPersonPage(NoHandle) {
    override fun close() = onClose()
}
