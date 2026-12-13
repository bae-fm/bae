package fm.bae.app.playback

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

/**
 * The person page's calls of the bridge handle the Android tests run against:
 * the reads answer with fakes no test delivers to, and the writes fail as
 * [unfaked] calls do, until a test needs them.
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

    override fun subscribeListPage(
        list: BridgePeoplePagedList,
        offset: ULong,
        limit: ULong,
    ): PeopleListPageSubscription {
        val from = offset.toInt()
        val size = limit.toInt()
        val page =
            when (list) {
                is BridgePeoplePagedList.ComposerPage -> {
                    BridgePeopleListRows.ComposerPage(composerRows[list.personId].orEmpty().drop(from).take(size))
                }

                is BridgePeoplePagedList.WorkChildren -> {
                    BridgePeopleListRows.WorkChildren(workChildren[list.workId].orEmpty().drop(from).take(size))
                }
            }
        return object : PeopleListPageSubscription(NoHandle) {
            private val pulls = PullChannel<BridgePeopleListRows>().apply { deliver(page) }

            override suspend fun next(): BridgePeopleListRows = pulls.next()

            override suspend fun cancel() = pulls.cancel()

            override fun close() = pulls.cancel()
        }
    }

    override fun subscribeListPageCount(list: BridgePeoplePagedList): PeopleListCountSubscription {
        val size =
            when (list) {
                is BridgePeoplePagedList.ComposerPage -> composerRows[list.personId].orEmpty().size
                is BridgePeoplePagedList.WorkChildren -> workChildren[list.workId].orEmpty().size
            }.toULong()
        return object : PeopleListCountSubscription(NoHandle) {
            private val pulls = PullChannel<BridgePeopleListCount>().apply { deliver(BridgePeopleListCount(size, size)) }

            override suspend fun next(): BridgePeopleListCount = pulls.next()

            override suspend fun cancel() = pulls.cancel()

            override fun close() = pulls.cancel()
        }
    }
}
