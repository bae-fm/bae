package fm.bae.app.playback

import uniffi.bae_bridge.BridgePersonEdit
import uniffi.bae_bridge.CatalogArtistSearchSubscription
import uniffi.bae_bridge.CatalogPeopleSubscription
import uniffi.bae_bridge.MergePreviewSubscription
import uniffi.bae_bridge.PersonEditTextSubscription
import uniffi.bae_bridge.PersonHeadSubscription
import uniffi.bae_bridge.PersonPictureSubscription
import uniffi.bae_bridge.PersonPicturesSubscription
import uniffi.bae_bridge.PersonSectionsSubscription
import uniffi.bae_bridge.PersonShownTextSubscription
import uniffi.bae_bridge.PersonSourceMenusSubscription
import uniffi.bae_bridge.PersonSourcePicturesSubscription
import uniffi.bae_bridge.SourcePictureKeptSubscription
import uniffi.bae_bridge_shared.BridgeLookupCatalog

/**
 * The person page's calls of the bridge handle the Android tests run against:
 * the reads answer with fakes no test delivers to, and the writes fail as
 * [unfaked] calls do, until a test needs them.
 */
internal abstract class FakePersonPageHandle : SettingsFakeAppHandle() {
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

    override suspend fun setLibraryLanguages(languages: List<String>) = unfaked("setLibraryLanguages")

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
}
