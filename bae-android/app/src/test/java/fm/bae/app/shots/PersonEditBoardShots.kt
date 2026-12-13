package fm.bae.app.shots

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.graphics.ColorMatrix
import android.graphics.ColorMatrixColorFilter
import android.graphics.Paint
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.MenuDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.unit.dp
import builds.shots.WindowOverScreen
import builds.shots.windowOverScreen
import fm.bae.app.data.ImageStore
import fm.bae.app.data.LiveValue
import fm.bae.app.data.LocalImageStore
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.appearance.ThemeRadius
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.library.EditField
import fm.bae.app.ui.library.PersonEditActions
import fm.bae.app.ui.library.PersonEditDraft
import fm.bae.app.ui.library.PersonEditPage
import fm.bae.app.ui.library.PersonEditShown
import fm.bae.app.ui.library.PersonLinkPage
import fm.bae.app.ui.library.PersonPictureViewer
import fm.bae.app.ui.library.PersonPicturesPage
import fm.bae.app.ui.library.PictureActions
import fm.bae.app.ui.library.SourceSections
import fm.bae.app.ui.library.SourcesShown
import fm.bae.app.ui.library.TextMenuItems
import fm.bae.app.ui.library.ViewedPicture
import kotlinx.coroutines.Dispatchers
import org.junit.Test
import uniffi.bae_bridge_people.BridgeCatalogArtistMatch
import uniffi.bae_bridge_people.BridgeCatalogSays
import uniffi.bae_bridge_people.BridgeCatalogSearchState
import uniffi.bae_bridge_people.BridgeEditLanguage
import uniffi.bae_bridge_people.BridgeFetchedSource
import uniffi.bae_bridge_people.BridgeLinkedRecord
import uniffi.bae_bridge_people.BridgeLinksMenu
import uniffi.bae_bridge_people.BridgePersonBio
import uniffi.bae_bridge_people.BridgePersonEditText
import uniffi.bae_bridge_people.BridgePersonHead
import uniffi.bae_bridge_people.BridgePersonPicture
import uniffi.bae_bridge_people.BridgePersonPictures
import uniffi.bae_bridge_people.BridgePersonSource
import uniffi.bae_bridge_people.BridgePersonSourceMenus
import uniffi.bae_bridge_people.BridgePersonSourcePictures
import uniffi.bae_bridge_people.BridgePictureSection
import uniffi.bae_bridge_people.BridgePictureSectionState
import uniffi.bae_bridge_people.BridgeSourcePicture
import uniffi.bae_bridge_people.BridgeTextMenu
import uniffi.bae_bridge_people.BridgeTextMenuRow
import uniffi.bae_bridge_people.BridgeTextRowState
import uniffi.bae_bridge_people.BridgeWebLink
import uniffi.bae_bridge_shared.BridgeLinkSite
import uniffi.bae_bridge_shared.BridgeLookupCatalog
import uniffi.bae_bridge_shared.BridgeOtherName
import java.io.ByteArrayOutputStream

/** The shots of a person's editor and pictures screen, drawn as their boards draw them. */
class PersonEditBoardShots : BaeBoardShot() {
    /** The editor of a person with two kept pictures, a bio, links and a linked record. */
    @Test
    fun androidLibraryPersonEdit() = shot("android.library.person-edit") { Portraits { ScreenScene { Editor() } } }

    /** The editor of a person with two other names. */
    @Test
    fun androidLibraryPersonEditOtherNames() =
        shot("android.library.person-edit.other-names") {
            Portraits { ScreenScene { Editor(otherNames = listOf("J. Vale", "Juno V.")) } }
        }

    /** The editor with the bio's menu open on every source's answer. */
    @Test
    fun androidLibraryPersonEditSources() =
        shot("android.library.person-edit.sources") {
            Portraits { ScreenScene { EditorWithMenu(sources(asking = false)) } }
        }

    /** The editor with the bio's menu open while each source is still answering. */
    @Test
    fun androidLibraryPersonEditLoading() =
        shot("android.library.person-edit.loading") {
            Portraits { ScreenScene { EditorWithMenu(sources(asking = true)) } }
        }

    /** The editor with the bio's menu open while no source can be reached. */
    @Test
    fun androidLibraryPersonEditOffline() =
        shot("android.library.person-edit.offline") {
            Portraits { ScreenScene { EditorWithMenu(unreachableMenu()) } }
        }

    /** The pictures screen: the kept pictures and each source's. */
    @Test
    fun androidLibraryPersonPictures() = shot("android.library.person-pictures") { Covers { ScreenScene { Pictures(pictureSources()) } } }

    /** A kept picture open over the pictures screen. */
    @Test
    fun androidLibraryPersonPicturesKeptOpen() =
        shot("android.library.person-pictures.kept-open") {
            Portraits {
                ScreenScene {
                    PersonPictureViewer(
                        ViewedPicture.Kept(kept(2, isMain = false)),
                        kept = { null },
                        onRetryKept = {},
                        onClose = {},
                        onAct = {},
                    )
                }
            }
        }

    /** A source's picture open over the pictures screen, with Keep. */
    @Test
    fun androidLibraryPersonPicturesSourceOpen() =
        shot("android.library.person-pictures.source-open") {
            Portraits {
                ScreenScene {
                    PersonPictureViewer(
                        ViewedPicture.Source(BridgeFetchedSource.DISCOGS, DISCOGS_PICTURES[0]),
                        kept = { LiveValue.Current(false) },
                        onRetryKept = {},
                        onClose = {},
                        onAct = {},
                    )
                }
            }
        }

    /** The pictures screen with no source reachable: only the kept pictures show. */
    @Test
    fun androidLibraryPersonPicturesOffline() =
        shot("android.library.person-pictures.offline") {
            Covers { ScreenScene { Pictures(unreachablePictures()) } }
        }

    /** The screen that links a MusicBrainz record, with the artists the search found. */
    @Test
    fun androidLibraryPersonLink() =
        shot("android.library.person.link") {
            Covers {
                ScreenScene {
                    PersonLinkPage(
                        catalog = BridgeLookupCatalog.MUSIC_BRAINZ,
                        name = "Juno Vale",
                        onNameChange = {},
                        state = BridgeCatalogSearchState.Found(found, selectedRecordId = "1"),
                        failure = null,
                        onRetry = {},
                        onBack = {},
                        onPick = {},
                    )
                }
            }
        }
}

/** Where the bio's menu opens on the editor board, under the bio's label. */
private val BIO_MENU_TOP = 428.dp
private val BIO_MENU_MAX_WIDTH = 300.dp

private const val ENGLISH_BIO =
    "Juno Vale is a singer and pianist who writes slow, close songs for voice and piano. " +
        "She made her first record in a borrowed church hall and has worked with the same producer since. " +
        "Her songs are recorded live in one room, with the singer and the piano close to the microphones, " +
        "and she has toured the same small halls every autumn for ten years. " +
        "Her second record sold out its first pressing in a week, and she still answers every letter she gets. " +
        "She now writes for other singers as well, and teaches a short course on writing for voice each spring."

private val DISCOGS_PICTURES = listOf("1", "2", "3", "4").map { "https://example.test/discogs/$it.jpg" }

private val languages =
    listOf(BridgeEditLanguage("en", "English", selected = true), BridgeEditLanguage("sv", "Svenska", selected = false))

private val found =
    listOf(
        match("1", "Juno Vale", "Norwegian singer and pianist, born 1974", null, null),
        match("2", "Juno Vale", "Drummer from Leeds", null, null),
        match("3", "Juno Vale & the Low Hours", "Band", "2012", "2016"),
    )

private fun match(
    id: String,
    name: String,
    note: String,
    begin: String?,
    end: String?,
) = BridgeCatalogArtistMatch(
    recordId = id,
    name = name,
    says = BridgeCatalogSays.MusicBrainz(note, null, null, begin, end),
)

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

private fun pictures() = BridgePersonPictures(pictures = listOf(kept(1, isMain = true), kept(2, isMain = false)), count = 2u)

private const val WIKIPEDIA_BIO =
    "Juno Vale is a singer and pianist from Bergen who writes slow, close songs for voice and piano. " +
        "Her fourth record came out in 2009."

private fun row(
    source: BridgePersonSource,
    state: BridgeTextRowState,
) = BridgeTextMenuRow(source, state)

private fun bioMenu(
    rows: List<BridgeTextMenuRow>,
    unreachable: List<BridgePersonSource>? = null,
) = BridgePersonSourceMenus(
    name = BridgeTextMenu(emptyList(), null),
    bio = BridgeTextMenu(rows, unreachable),
    links = BridgeLinksMenu(emptyList(), null),
)

/** The bio menu with each source's answer, or [asking] while none has answered. */
private fun sources(asking: Boolean): BridgePersonSourceMenus {
    fun gives(text: String) = if (asking) BridgeTextRowState.Asking else BridgeTextRowState.Gives(text)
    return bioMenu(
        listOf(
            row(BridgePersonSource.WIKIPEDIA, gives(WIKIPEDIA_BIO)),
            row(BridgePersonSource.DISCOGS, gives("Singer and pianist from Bergen. Records for Northlight Recordings.")),
            row(BridgePersonSource.MUSIC_BRAINZ, if (asking) BridgeTextRowState.Asking else BridgeTextRowState.Nothing),
        ),
    )
}

/** The bio menu when Wikipedia and Discogs cannot be reached: the one line that names them, and no row. */
private fun unreachableMenu() = bioMenu(emptyList(), listOf(BridgePersonSource.WIKIPEDIA, BridgePersonSource.DISCOGS))

/** A source's section of [urls], the one at [keptIndex] a picture the library holds a copy of. */
private fun section(
    source: BridgeFetchedSource,
    urls: List<String>,
    keptIndex: Int? = null,
) = BridgePictureSection(
    source,
    BridgePictureSectionState.Pictures(
        urls.mapIndexed { index, url -> BridgeSourcePicture(url, kept = index == keptIndex) },
        urls.size.toUInt(),
    ),
)

/** The sources that show pictures, answered: Wikimedia Commons with three, Discogs with four. */
private fun pictureSources() =
    BridgePersonSourcePictures(
        sections =
            listOf(
                section(BridgeFetchedSource.COMMONS, DISCOGS_PICTURES.take(3)),
                section(BridgeFetchedSource.DISCOGS, DISCOGS_PICTURES, keptIndex = 2),
            ),
        asking = null,
        unreachable = null,
    )

/** The pictures screen when Wikimedia Commons and Discogs cannot be reached. */
private fun unreachablePictures() =
    BridgePersonSourcePictures(
        sections = emptyList(),
        asking = null,
        unreachable = listOf(BridgeFetchedSource.COMMONS, BridgeFetchedSource.DISCOGS),
    )

private fun head(otherNames: List<String>) =
    BridgePersonHead(
        personId = "juno-vale",
        name = "Juno Vale",
        picture = PreviewData.imageRef("Juno Vale 1"),
        alsoKnownAs = otherNames.takeIf { it.isNotEmpty() }?.map { BridgeOtherName(it, it) },
        linked = listOf(BridgeLinkedRecord(BridgeLookupCatalog.DISCOGS, "284731", "https://example.test/discogs/284731")),
        unlinked = listOf(BridgeLookupCatalog.MUSIC_BRAINZ),
    )

private val text =
    BridgePersonEditText(
        nameSource = BridgePersonSource.DISCOGS,
        linksSource = BridgePersonSource.DISCOGS,
        language = "en",
        bio = BridgePersonBio(ENGLISH_BIO, BridgePersonSource.WIKIPEDIA),
        links = linkSites.map { BridgeWebLink("https://example.test/${it.name}", it, opensAtOnce = true) },
        languages = languages,
    )

@Composable
private fun Editor(otherNames: List<String> = emptyList()) {
    PersonEditPage(
        shown =
            PersonEditShown(
                head = head(otherNames),
                text = text,
                pictures = pictures(),
                menu = null,
            ),
        draft = PersonEditDraft(),
        failure = null,
        onRetry = {},
        actions = PersonEditActions({}, {}, {}, {}, {}, PictureActions({}, {}, {})),
    )
}

/** The editor with the bio's source menu drawn over it, as its window would show it. */
@Composable
private fun EditorWithMenu(sources: BridgePersonSourceMenus) {
    Box {
        Editor()
        WindowOverScreen {
            Column(
                modifier =
                    Modifier
                        .align(Alignment.TopEnd)
                        .offset(y = BIO_MENU_TOP)
                        .padding(end = ThemeSpace.section)
                        .widthIn(max = BIO_MENU_MAX_WIDTH)
                        .width(IntrinsicSize.Max)
                        .windowOverScreen()
                        .shadow(MenuDefaults.ShadowElevation, RoundedCornerShape(ThemeRadius.card))
                        .background(MaterialTheme.colorScheme.surfaceContainerHigh)
                        .padding(ThemeSpace.compact),
            ) {
                TextMenuItems(
                    SourcesShown({ LiveValue.Current(sources) }) {},
                    EditField.BIO,
                    { it.bio },
                    BridgePersonSource.WIKIPEDIA,
                ) { _, _ -> }
            }
        }
    }
}

/** The editor and viewer boards show one portrait, with a grayscale copy as the second picture. */
@Composable
private fun Portraits(content: @Composable () -> Unit) =
    CompositionLocalProvider(
        LocalImageStore provides
            ImageStore(
                fetchLibraryImageBytes = { image, _ ->
                    val portrait = boardArtwork("Juno Vale")
                    if (image.id == "Juno Vale 2") monochrome(portrait) else portrait
                },
                fetchSourcePictureBytes = { monochrome(boardArtwork("Juno Vale")) },
                dispatcher = Dispatchers.Unconfined,
            ),
        content = content,
    )

private fun monochrome(bytes: ByteArray): ByteArray {
    val color = checkNotNull(BitmapFactory.decodeByteArray(bytes, 0, bytes.size))
    val gray = Bitmap.createBitmap(color.width, color.height, Bitmap.Config.ARGB_8888)
    val contrast = 1.1f
    val offset = 127.5f * (1f - contrast)
    val filter =
        ColorMatrix().apply {
            setSaturation(0f)
            postConcat(
                ColorMatrix(
                    floatArrayOf(
                        contrast,
                        0f,
                        0f,
                        0f,
                        offset,
                        0f,
                        contrast,
                        0f,
                        0f,
                        offset,
                        0f,
                        0f,
                        contrast,
                        0f,
                        offset,
                        0f,
                        0f,
                        0f,
                        1f,
                        0f,
                    ),
                ),
            )
        }
    val paint = Paint().apply { colorFilter = ColorMatrixColorFilter(filter) }
    Canvas(gray).drawBitmap(color, 0f, 0f, paint)
    return ByteArrayOutputStream().use { output ->
        check(gray.compress(Bitmap.CompressFormat.PNG, 100, output))
        output.toByteArray()
    }
}

@Composable
private fun Pictures(sources: BridgePersonSourcePictures) {
    PersonPicturesPage(
        pictures = pictures(),
        failure = { null },
        onRetry = {},
        onClose = {},
        onAdd = {},
        onOpen = {},
        sources = { SourceSections(sources, onOpen = { _, _ -> }) },
    )
}
