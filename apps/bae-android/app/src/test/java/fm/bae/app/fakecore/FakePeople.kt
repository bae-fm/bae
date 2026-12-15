package fm.bae.app.fakecore

import uniffi.bae_bridge_people.BridgeComposerDetailRow
import uniffi.bae_bridge_people.BridgeKeptName
import uniffi.bae_bridge_people.BridgePeople
import uniffi.bae_bridge_people.BridgePeopleListCount
import uniffi.bae_bridge_people.BridgePeopleListRows
import uniffi.bae_bridge_people.BridgePeoplePagedList
import uniffi.bae_bridge_people.BridgePersonEdit
import uniffi.bae_bridge_people.BridgeWorkChild
import uniffi.bae_bridge_people.CatalogArtistSearchSubscription
import uniffi.bae_bridge_people.CatalogPeopleSubscription
import uniffi.bae_bridge_people.MergePreviewSubscription
import uniffi.bae_bridge_people.NoHandle
import uniffi.bae_bridge_people.PeopleListCountSubscription
import uniffi.bae_bridge_people.PeopleListPageSubscription
import uniffi.bae_bridge_people.PersonEditTextSubscription
import uniffi.bae_bridge_people.PersonHeadSubscription
import uniffi.bae_bridge_people.PersonPictureSubscription
import uniffi.bae_bridge_people.PersonPicturesSubscription
import uniffi.bae_bridge_people.PersonSectionsSubscription
import uniffi.bae_bridge_people.PersonShownTextSubscription
import uniffi.bae_bridge_people.PersonSourceMenusSubscription
import uniffi.bae_bridge_people.PersonSourcePicturesSubscription
import uniffi.bae_bridge_people.SourcePictureKeptSubscription
import uniffi.bae_bridge_people.WorkHeadSubscription
import uniffi.bae_bridge_people.WorkPartsSubscription
import uniffi.bae_bridge_people.WorkReleasesSubscription
import uniffi.bae_bridge_people.WorkSectionsSubscription
import uniffi.bae_bridge_people.WorkTracksSubscription
import uniffi.bae_bridge_shared.BridgeLookupCatalog
import uniffi.bae_bridge_shared.BridgeWorkSummary

internal typealias FakePeoplePages<Row> = FakeListPaging<Row, BridgePeopleListRows, BridgePeopleListCount>

/**
 * The people calls of the test library. Media browser tests supply composer and work rows through live pages and
 * counts. Person-page reads return empty details or wait for a value. [unfaked] fails calls that have no fixture.
 */
internal class FakePeople(
    private val composerRows: Map<String, List<BridgeComposerDetailRow>>,
    private val workChildren: Map<String, List<BridgeWorkChild>>,
) : BridgePeople(NoHandle) {
    override fun subscribePersonHead(): PersonHeadSubscription = FakePersonHeadSubscription(FakeDetailRead { null })

    override fun subscribePersonPictures(personId: String): PersonPicturesSubscription = FakePersonPicturesSubscription()

    override fun subscribePersonPicture(
        personId: String,
        pictureId: String,
    ): PersonPictureSubscription = FakePersonPictureSubscription()

    override fun subscribeMergePreview(
        firstId: String,
        secondId: String,
    ): MergePreviewSubscription = FakeMergePreviewSubscription()

    override fun subscribePersonEditText(): PersonEditTextSubscription = FakePersonEditTextSubscription(FakeDetailRead { null })

    override fun subscribePersonShownText(
        personId: String,
        deviceLanguage: String,
    ): PersonShownTextSubscription = FakePersonShownTextSubscription()

    override suspend fun linkPersonCatalogRecord(
        personId: String,
        catalog: BridgeLookupCatalog,
        recordId: String,
    ) = unfaked("linkPersonCatalogRecord")

    override suspend fun editPerson(
        personId: String,
        edit: BridgePersonEdit,
    ) = unfaked("editPerson")

    override fun subscribePersonSections(
        personId: String,
        tilesPerRow: ULong,
    ): PersonSectionsSubscription = FakePersonSectionsSubscription()

    override suspend fun subscribePersonSourceMenus(
        personId: String,
        language: String?,
    ): PersonSourceMenusSubscription = FakePersonSourceMenusSubscription()

    override suspend fun subscribePersonSourcePictures(personId: String): PersonSourcePicturesSubscription =
        FakePersonSourcePicturesSubscription()

    override suspend fun sourcePictureBytes(url: String): ByteArray = unfaked("sourcePictureBytes")

    override fun subscribeSourcePictureKept(
        personId: String,
        url: String,
    ): SourcePictureKeptSubscription = FakeSourcePictureKeptSubscription()

    override suspend fun subscribeCatalogArtistSearch(
        catalog: BridgeLookupCatalog,
        name: String,
    ): CatalogArtistSearchSubscription = FakeCatalogArtistSearchSubscription()

    override suspend fun subscribeCatalogPeople(name: String): CatalogPeopleSubscription = unfaked("subscribeCatalogPeople")

    override suspend fun keepPersonSourcePicture(
        personId: String,
        url: String,
    ): String = unfaked("keepPersonSourcePicture")

    override suspend fun keepPersonPicture(
        personId: String,
        bytes: ByteArray,
        originUrl: String?,
    ): String = unfaked("keepPersonPicture")

    override suspend fun setMainPersonPicture(
        personId: String,
        pictureId: String,
    ) = unfaked("setMainPersonPicture")

    override suspend fun removePersonPicture(
        personId: String,
        pictureId: String,
    ) = unfaked("removePersonPicture")

    override fun subscribeWorkHead(): WorkHeadSubscription = FakeWorkHeadSubscription(FakeDetailRead { null })

    override fun subscribeWorkParts(): WorkPartsSubscription = FakeWorkPartsSubscription(FakeDetailRead { null })

    override fun subscribeWorkReleases(): WorkReleasesSubscription = FakeWorkReleasesSubscription(FakeDetailRead { null })

    override fun subscribeWorkTracks(): WorkTracksSubscription = FakeWorkTracksSubscription(FakeDetailRead { null })

    override fun subscribeWorkSections(): WorkSectionsSubscription = FakeWorkSectionsSubscription(FakeDetailRead { null })

    override suspend fun readWorkItem(workId: String): BridgeWorkSummary? = null

    override suspend fun mergePeople(
        personId: String,
        otherPersonId: String,
        kept: BridgeKeptName,
    ) {
        unfaked("mergePeople")
    }

    private val composerPages = mutableMapOf<String, FakePeoplePages<BridgeComposerDetailRow>>()
    private val workPages = mutableMapOf<String, FakePeoplePages<BridgeWorkChild>>()

    fun composerPages(personId: String): FakePeoplePages<BridgeComposerDetailRow> =
        composerPages.getOrPut(personId) {
            FakeListPaging(composerRows[personId].orEmpty(), { BridgePeopleListRows.ComposerPage(it) }, ::peopleCount)
        }

    private fun workPages(workId: String): FakePeoplePages<BridgeWorkChild> =
        workPages.getOrPut(workId) {
            FakeListPaging(workChildren[workId].orEmpty(), { BridgePeopleListRows.WorkChildren(it) }, ::peopleCount)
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
