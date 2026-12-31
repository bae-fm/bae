package fm.bae.app.shots

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import fm.bae.app.BugReports
import fm.bae.app.LocalBugReports
import fm.bae.app.LocalErrorDisplays
import fm.bae.app.NoErrorDisplays
import fm.bae.app.data.LiveValue
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.library.AndroidPersonLightbox
import org.junit.Test
import uniffi.bae_bridge_people.BridgeFetchedSource
import uniffi.bae_bridge_people.BridgePersonGallery
import uniffi.bae_bridge_people.BridgePersonGalleryGroup
import uniffi.bae_bridge_people.BridgePersonGalleryImage
import uniffi.bae_bridge_people.BridgePersonGalleryPicture
import uniffi.bae_bridge_shared.BridgeLibraryImageType

/** The shots of the lightbox a person's photo opens: Juno Vale's pictures, and a person nobody has a picture of. */
class PersonLightboxShots : BaeBoardShot() {
    /** The kept pictures, then Wikimedia Commons'. */
    @Test
    fun androidLibraryPersonLightbox() = shot("android.library.person-lightbox") { Lightbox("Juno Vale", junoGallery(commons(1, 2))) }

    /** Wikimedia Commons still asked: its name over the spinner. */
    @Test
    fun androidLibraryPersonLightboxFetching() =
        shot("android.library.person-lightbox.fetching", enterMillis = SPINNER_ARC_MILLIS) {
            Lightbox("Juno Vale", junoGallery(commons()))
        }

    /** A person with no photo whose sources have none. */
    @Test
    fun androidLibraryPersonLightboxNoPictures() =
        shot("android.library.person-lightbox.no-pictures") { Lightbox("Tomas Brell", BridgePersonGallery.NoPictures) }

    /** No source reachable: the kept pictures alone. */
    @Test
    fun androidLibraryPersonLightboxOffline() = shot("android.library.person-lightbox.offline") { Lightbox("Juno Vale", junoGallery()) }
}

/** The lightbox over the page of the person [name], which shows [gallery]. */
@Composable
private fun Lightbox(
    name: String,
    gallery: BridgePersonGallery,
) = Portraits {
    ScreenScene {
        CompositionLocalProvider(LocalErrorDisplays provides NoErrorDisplays, LocalBugReports provides BugReports()) {
            AndroidPersonLightbox(name = name, gallery = { LiveValue.Current(gallery) }, onRetry = {}, onDismiss = {})
        }
    }
}

/** Juno Vale's two kept pictures, then [sources], open on the main one. */
private fun junoGallery(vararg sources: BridgePersonGalleryGroup): BridgePersonGallery {
    val pictures =
        (1..2).map {
            val image = PreviewData.imageRef("Juno Vale $it").copy(imageType = BridgeLibraryImageType.PERSON_PICTURE)
            picture("$it", BridgePersonGalleryImage.Kept(image))
        }
    val kept = BridgePersonGalleryGroup.Library(pictures)
    return BridgePersonGallery.Pictures(
        groups = listOf(kept) + sources,
        opensOn = pictures.first(),
        showsStrip = true,
        keepsDiscogsLine = false,
    )
}

/** Wikimedia Commons' pictures at [positions] of the board's section; with none, it is still asked. */
private fun commons(vararg positions: Int): BridgePersonGalleryGroup =
    if (positions.isEmpty()) {
        BridgePersonGalleryGroup.Waiting(BridgeFetchedSource.COMMONS)
    } else {
        BridgePersonGalleryGroup.Source(
            BridgeFetchedSource.COMMONS,
            positions.map { position ->
                val address = previewCommonsPicture(position).address
                picture(address, BridgePersonGalleryImage.Source(BridgeFetchedSource.COMMONS, address))
            },
        )
    }

private fun picture(
    id: String,
    image: BridgePersonGalleryImage,
) = BridgePersonGalleryPicture(id = id, image = image, discogsPage = null, neighbours = null)
