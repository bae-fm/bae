package fm.bae.app.playback

import uniffi.bae_bridge.BridgeLookupCatalog
import uniffi.bae_bridge.BridgePersonEdit
import uniffi.bae_bridge.CatalogArtistSearchSubscription
import uniffi.bae_bridge.LibraryLanguagesSubscription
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

/**
 * The person page's calls of the bridge handle the Android tests run against:
 * the reads answer with fakes no test delivers to, and the writes fail as
 * [unfaked] calls do, until a test needs them.
 */
internal abstract class FakePersonPageHandle : PlaylistFakeAppHandle() {
    override fun subscribePersonHead(): PersonHeadSubscription = FakePersonHeadSubscription(FakeDetailRead { null })

    override fun subscribePersonPictures(artistId: String): PersonPicturesSubscription = FakePersonPicturesSubscription()

    override fun subscribePersonPicture(
        artistId: String,
        pictureId: String,
    ): PersonPictureSubscription = FakePersonPictureSubscription()

    override fun subscribeMergePreview(
        firstId: String,
        secondId: String,
    ): MergePreviewSubscription = FakeMergePreviewSubscription()

    override fun subscribePersonEditText(): PersonEditTextSubscription = FakePersonEditTextSubscription(FakeDetailRead { null })

    override fun subscribePersonShownText(
        artistId: String,
        deviceLanguage: String,
    ): PersonShownTextSubscription = FakePersonShownTextSubscription()

    override fun subscribeLibraryLanguages(): LibraryLanguagesSubscription = FakeLibraryLanguagesSubscription()

    override suspend fun setLibraryLanguages(languages: List<String>) = unfaked("setLibraryLanguages")

    override suspend fun linkPersonCatalogRecord(
        artistId: String,
        catalog: BridgeLookupCatalog,
        recordId: String,
    ) = unfaked("linkPersonCatalogRecord")

    override suspend fun editPerson(
        artistId: String,
        edit: BridgePersonEdit,
    ) = unfaked("editPerson")

    override fun subscribePersonSections(
        artistId: String,
        tilesPerRow: ULong,
    ): PersonSectionsSubscription = FakePersonSectionsSubscription()

    override suspend fun subscribePersonSourceMenus(
        artistId: String,
        language: String?,
    ): PersonSourceMenusSubscription = FakePersonSourceMenusSubscription()

    override suspend fun subscribePersonSourcePictures(artistId: String): PersonSourcePicturesSubscription =
        FakePersonSourcePicturesSubscription()

    override suspend fun sourcePictureBytes(url: String): ByteArray = unfaked("sourcePictureBytes")

    override fun subscribeSourcePictureKept(
        artistId: String,
        url: String,
    ): SourcePictureKeptSubscription = FakeSourcePictureKeptSubscription()

    override suspend fun subscribeCatalogArtistSearch(
        catalog: BridgeLookupCatalog,
        name: String,
    ): CatalogArtistSearchSubscription = FakeCatalogArtistSearchSubscription()

    override suspend fun keepPersonSourcePicture(
        artistId: String,
        url: String,
    ): String = unfaked("keepPersonSourcePicture")

    override suspend fun keepPersonPicture(
        artistId: String,
        bytes: ByteArray,
        originUrl: String?,
    ): String = unfaked("keepPersonPicture")

    override suspend fun setMainPersonPicture(
        artistId: String,
        pictureId: String,
    ) = unfaked("setMainPersonPicture")

    override suspend fun removePersonPicture(
        artistId: String,
        pictureId: String,
    ) = unfaked("removePersonPicture")
}
