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
import uniffi.bae_bridge.BridgeCreditName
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
    fun androidLibraryPersonEdit() = shot("android.library.person-edit", EDIT_BOARD) { Covers { ScreenScene { Editor() } } }

    /** The pictures screen: the kept pictures. */
    @Test
    fun androidLibraryPersonPictures() = shot("android.library.person-pictures", EDIT_BOARD) { Covers { ScreenScene { Pictures() } } }

    /** A kept picture open over the pictures screen. */
    @Test
    fun androidLibraryPersonPicturesKeptOpen() =
        shot("android.library.person-pictures.kept-open", EDIT_BOARD) {
            Covers {
                ScreenScene {
                    Pictures()
                    PersonPictureViewer(picture = kept(2, isMain = false), onClose = {}, onUseAsMain = {}, onRemove = {})
                }
            }
        }

    /** The editor of a person with two other names. */
    @Test
    fun androidLibraryPersonEditOtherNames() =
        shot("android.library.person-edit.other-names", EDIT_BOARD) {
            Covers { ScreenScene { Editor(otherNames = listOf("J. Vale", "Juno V.")) } }
        }
}

private val EDIT_BOARD = 916.dp

private const val ENGLISH_BIO =
    "Juno Vale is a singer and pianist who writes slow, close songs for voice and piano. She made her first record in a borrowed church hall and has worked with the same producer since."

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
private fun Editor(otherNames: List<String> = emptyList()) {
    val head =
        BridgePersonHead(
            artistId = "juno-vale",
            name = "Juno Vale",
            picture = PreviewData.imageRef("Juno Vale 1"),
            alsoCreditedAs = otherNames.takeIf { it.isNotEmpty() }?.map { BridgeCreditName(it, it) },
            linked = listOf(BridgeLinkedRecord(BridgeLookupCatalog.DISCOGS, "284731", "https://example.test/discogs/284731")),
            unlinked = listOf(BridgeLookupCatalog.MUSIC_BRAINZ),
        )
    val text =
        BridgePersonEditText(
            nameSource = BridgePersonSource.DISCOGS,
            linksSource = BridgePersonSource.DISCOGS,
            language = "en",
            bio = BridgePersonBio(ENGLISH_BIO, BridgePersonSource.WIKIPEDIA),
            links = linkSites.map { BridgeWebLink("https://example.test/${it.name}", it, opensAtOnce = true) },
        )
    PersonEditPage(
        shown = PersonEditShown(head, text, pictures()),
        draft = PersonEditDraft(),
        failure = null,
        onRetry = {},
        actions = PersonEditActions({}, {}, {}, {}, {}),
    )
}

@Composable
private fun Pictures() {
    PersonPicturesPage(pictures = pictures(), failure = null, onRetry = {}, onClose = {}, onAdd = {}, onOpen = {})
}
