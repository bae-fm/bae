package fm.bae.app.playback

import uniffi.bae_bridge.PersonHeadSubscription
import uniffi.bae_bridge.PersonPicturesSubscription
import uniffi.bae_bridge.PersonSectionsSubscription

/**
 * The person page's calls of the bridge handle the Android tests run against:
 * the reads answer with fakes no test delivers to, and the writes fail as
 * [unfaked] calls do, until a test needs them.
 */
internal abstract class FakePersonPageHandle : PlaylistFakeAppHandle() {
    override fun subscribePersonHead(): PersonHeadSubscription = FakePersonHeadSubscription(FakeDetailRead { null })

    override fun subscribePersonPictures(artistId: String): PersonPicturesSubscription = FakePersonPicturesSubscription()

    override fun subscribePersonSections(artistId: String): PersonSectionsSubscription = FakePersonSectionsSubscription()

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
