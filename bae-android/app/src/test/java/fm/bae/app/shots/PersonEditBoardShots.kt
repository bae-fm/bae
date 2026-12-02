package fm.bae.app.shots

import androidx.compose.runtime.Composable
import androidx.compose.ui.unit.dp
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.library.PersonEditActions
import fm.bae.app.ui.library.PersonEditDraft
import fm.bae.app.ui.library.PersonEditPage
import fm.bae.app.ui.library.PersonEditShown
import fm.bae.app.ui.library.PersonPictureViewer
import fm.bae.app.ui.library.PersonPicturesPage
import org.junit.Test
import uniffi.bae_bridge.BridgeLibraryLanguage
import uniffi.bae_bridge.BridgeLinkSite
import uniffi.bae_bridge.BridgeLinkedRecord
import uniffi.bae_bridge.BridgeLookupCatalog
import uniffi.bae_bridge.BridgePersonBio
import uniffi.bae_bridge.BridgePersonEditText
import uniffi.bae_bridge.BridgePersonHead
import uniffi.bae_bridge.BridgePersonPicture
import uniffi.bae_bridge.BridgePersonSource
import uniffi.bae_bridge.BridgeWebLink

/** The shots of a person's editor and pictures screen, drawn as their boards draw them. */
class PersonEditBoardShots : BaeBoardShot() {
    /** The editor of a person with two kept pictures, a bio, links and a linked record. */
    @Test
    fun androidLibraryPersonEdit() = shot("android.library.person.edit", EDIT_BOARD) { Covers { ScreenScene { Editor() } } }

    /** The pictures screen: the kept pictures. */
    @Test
    fun androidLibraryPersonPictures() = shot("android.library.person.pictures", EDIT_BOARD) { Covers { ScreenScene { Pictures() } } }
}

private val EDIT_BOARD = 916.dp

private const val ENGLISH_BIO =
    "Juno Vale is a singer and pianist who writes slow, close songs for voice and piano. She made her first record in a borrowed church hall and has worked with the same producer since."

private val languages = listOf(BridgeLibraryLanguage("en", "English"), BridgeLibraryLanguage("sv", "Svenska"))

private val linkSites =
    listOf(
        BridgeLinkSite.WIKIPEDIA,
        BridgeLinkSite.WEBSITE,
        BridgeLinkSite.BANDCAMP,
        BridgeLinkSite.DISCOGS,
        BridgeLinkSite.MUSIC_BRAINZ,
        BridgeLinkSite.YOU_TUBE,
        BridgeLinkSite.INSTAGRAM,
        BridgeLinkSite.SOUND_CLOUD,
        BridgeLinkSite.ALL_MUSIC,
        BridgeLinkSite.WIKIDATA,
        BridgeLinkSite.FACEBOOK,
    )

private fun kept(
    number: Int,
    isMain: Boolean,
) = BridgePersonPicture(
    pictureId = "picture-$number",
    image = PreviewData.imageRef("Juno Vale $number"),
    isMain = isMain,
    originUrl = null,
)

private fun pictures() = listOf(kept(1, isMain = true), kept(2, isMain = false))

@Composable
private fun Editor() {
    val head =
        BridgePersonHead(
            artistId = "juno-vale",
            name = "Juno Vale",
            picture = PreviewData.imageRef("Juno Vale 1"),
            alsoCreditedAs = null,
            linked = listOf(BridgeLinkedRecord(BridgeLookupCatalog.DISCOGS, "284731", "https://example.test/discogs/284731")),
        )
    val text =
        BridgePersonEditText(
            language = "en",
            bio = BridgePersonBio(ENGLISH_BIO, BridgePersonSource.WIKIPEDIA),
            links = linkSites.map { BridgeWebLink("https://example.test/${it.name}", it, opensAtOnce = true) },
        )
    PersonEditPage(
        shown = PersonEditShown(head, text, languages, pictures()),
        draft = PersonEditDraft(),
        failure = null,
        onRetry = {},
        actions = PersonEditActions({}, {}, {}, {}, {}, {}),
    )
}

@Composable
private fun Pictures() {
    PersonPicturesPage(pictures = pictures(), failure = null, onRetry = {}, onClose = {}, onAdd = {}, onOpen = {})
}
