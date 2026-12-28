package fm.bae.app.shots

import android.net.Uri
import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.unit.dp
import fm.bae.app.data.LiveValue
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.library.AndroidLibraryPersonEdit
import fm.bae.app.ui.library.AndroidPictureSections
import fm.bae.app.ui.library.AndroidPictureViewer
import fm.bae.app.ui.library.EditField
import fm.bae.app.ui.library.PersonEditActions
import fm.bae.app.ui.library.PersonEditDraft
import fm.bae.app.ui.library.PersonEditShown
import fm.bae.app.ui.library.PersonLinkPage
import fm.bae.app.ui.library.PictureActions
import fm.bae.app.ui.library.SOURCE_MENU_ELEVATION
import fm.bae.app.ui.library.SOURCE_MENU_PADDING
import fm.bae.app.ui.library.SOURCE_MENU_SHAPE
import fm.bae.app.ui.library.SourceSections
import fm.bae.app.ui.library.SourcesShown
import fm.bae.app.ui.library.TextMenuItems
import fm.bae.app.ui.library.ViewedPicture
import org.junit.Test
import uniffi.bae_bridge_people.BridgeAskingSources
import uniffi.bae_bridge_people.BridgeCatalogArtistMatch
import uniffi.bae_bridge_people.BridgeCatalogSays
import uniffi.bae_bridge_people.BridgeCatalogSearchState
import uniffi.bae_bridge_people.BridgeEditLanguage
import uniffi.bae_bridge_people.BridgeFetchedSource
import uniffi.bae_bridge_people.BridgeLinkedRecord
import uniffi.bae_bridge_people.BridgeLinkedSourceMenus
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

    /** The editor of the same person with Svenska picked: the bio in Swedish, the other fields as they were. */
    @Test
    fun androidLibraryPersonEditSvenska() =
        shot("android.library.person-edit.svenska") { Portraits { ScreenScene { Editor(text = svenskaText) } } }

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

    /** The editor with the bio's menu open while a busy MusicBrainz keeps each source asking. */
    @Test
    fun androidLibraryPersonEditMusicbrainzBusy() =
        shot("android.library.person-edit.musicbrainz-busy") {
            Portraits { ScreenScene { EditorWithMenu(sources(asking = true, musicBrainzBusy = true)) } }
        }

    /** The editor with the bio's menu open while no source can be reached. */
    @Test
    fun androidLibraryPersonEditOffline() =
        shot("android.library.person-edit.offline") {
            Portraits { ScreenScene { EditorWithMenu(unreachableMenu()) } }
        }

    /** The pictures screen: the kept pictures and each source's. */
    @Test
    fun androidLibraryPersonPictures() =
        shot("android.library.person-pictures") { Portraits { ScreenScene { Pictures(pictureSources()) } } }

    /** A kept picture open over the pictures screen. */
    @Test
    fun androidLibraryPersonPicturesKeptOpen() =
        shot("android.library.person-pictures.kept-open") {
            Portraits {
                ScreenScene {
                    AndroidPictureViewer(
                        ViewedPicture.Kept(kept(2, isMain = false, discogsPage = DISCOGS_PAGE)),
                        kept = { null },
                        onRetryKept = {},
                        onClose = {},
                        onAct = {},
                        discogsDataNotice = shotWording.discogsDataNotice,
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
                    AndroidPictureViewer(
                        previewDiscogsPicture(1),
                        kept = { LiveValue.Current(false) },
                        onRetryKept = {},
                        onClose = {},
                        onAct = {},
                        discogsDataNotice = shotWording.discogsDataNotice,
                    )
                }
            }
        }

    /** The pictures screen with no source reachable: only the kept pictures show. */
    @Test
    fun androidLibraryPersonPicturesOffline() =
        shot("android.library.person-pictures.offline") {
            Portraits { ScreenScene { Pictures(unreachablePictures()) } }
        }

    /** The screen that links a MusicBrainz record, with the artists the search found. */
    @Test
    fun androidLibraryPersonLink() =
        shot("android.library.person.link") {
            Covers { LinkPage(BridgeCatalogSearchState.Found(found, selectedRecordId = "1", discogsPage = null)) }
        }

    /** The same screen while MusicBrainz is too busy to search. */
    @Test
    fun androidLibraryPersonLinkMusicbrainzBusy() =
        shot("android.library.person.link-musicbrainz-busy") {
            LinkPage(BridgeCatalogSearchState.Searching(musicbrainzBusy = true))
        }
}

/** The screen that links a MusicBrainz record to Juno Vale, at [state]. */
@Composable
private fun LinkPage(state: BridgeCatalogSearchState) {
    ScreenScene {
        PersonLinkPage(
            catalog = BridgeLookupCatalog.MUSIC_BRAINZ,
            name = rememberUpdatedState("Juno Vale"),
            onNameChange = {},
            state = rememberUpdatedState(state),
            failure = rememberUpdatedState(null),
            onRetry = {},
            onBack = {},
            onPick = {},
        )
    }
}

/** Where the bio's menu opens on the editor board, under the bio's label. */
private val BIO_MENU_TOP = 428.dp

private const val ENGLISH_BIO =
    "Juno Vale is a singer and pianist who writes slow, close songs for voice and piano. " +
        "She made her first record in a borrowed church hall and has worked with the same producer since. " +
        "Her songs are recorded live in one room, with the singer and the piano close to the microphones, " +
        "and she has toured the same small halls every autumn for ten years. " +
        "Her second record sold out its first pressing in a week, and she still answers every letter she gets. " +
        "She now writes for other singers as well, and teaches a short course on writing for voice each spring."

/**
 * A source's picture as the board draws it: the portrait in one of the design system's looks, which the address names.
 * The board's tiles run through the looks in a fixed order: Wikimedia Commons' three are 4, 5 and 6 and Discogs' four
 * are 7, 3, 8 and 2.
 */
internal fun sourcePicture(look: Int) = "https://example.test/pictures/$look.jpg"

private val COMMONS_PICTURES = listOf(4, 5, 6).map(::sourcePicture)
private val DISCOGS_PICTURES = listOf(7, 3, 8, 2).map(::sourcePicture)

/** The page the board's Discogs data notices open. */
private val DISCOGS_PAGE get() = Uri.parse("https://example.test/discogs/284731")

/** The picture at [position], counting from one in the board's Discogs section. */
internal fun previewDiscogsPicture(position: Int) =
    ViewedPicture.Source(BridgeFetchedSource.DISCOGS, DISCOGS_PICTURES[position - 1], DISCOGS_PAGE)

/** The first picture of the board's Wikimedia Commons section. */
internal fun previewCommonsPicture() = ViewedPicture.Source(BridgeFetchedSource.COMMONS, COMMONS_PICTURES.first(), discogsPage = null)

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
    discogsPage: Uri? = null,
) = BridgePersonPicture(
    pictureId = "picture-$number",
    image = PreviewData.imageRef("Juno Vale $number"),
    isMain = isMain,
    originUrl = null,
    discogsPage = discogsPage,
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
    musicBrainzBusy: Boolean = false,
) = BridgePersonSourceMenus.Linked(
    BridgeLinkedSourceMenus(
        name = BridgeTextMenu(emptyList(), null, musicbrainzBusy = false, discogsPage = null),
        bio =
            BridgeTextMenu(
                rows,
                unreachable,
                musicbrainzBusy = musicBrainzBusy,
                discogsPage =
                    DISCOGS_PAGE.takeIf {
                        rows.any { it.givesDiscogs() }
                    },
            ),
        links = BridgeLinksMenu(emptyList(), null, musicbrainzBusy = false, discogsPage = null),
    ),
)

private fun BridgeTextMenuRow.givesDiscogs() = source == BridgePersonSource.DISCOGS && state is BridgeTextRowState.Gives

/** The bio menu with each source's answer, or [asking] while none has answered. */
private fun sources(
    asking: Boolean,
    musicBrainzBusy: Boolean = false,
): BridgePersonSourceMenus {
    fun gives(text: String) = if (asking) BridgeTextRowState.Asking else BridgeTextRowState.Gives(text)
    return bioMenu(
        listOf(
            row(BridgePersonSource.WIKIPEDIA, gives(WIKIPEDIA_BIO)),
            row(BridgePersonSource.DISCOGS, gives("Singer and pianist from Bergen. Records for Northlight Recordings.")),
            row(BridgePersonSource.MUSIC_BRAINZ, if (asking) BridgeTextRowState.Asking else BridgeTextRowState.Nothing),
        ),
        musicBrainzBusy = musicBrainzBusy,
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
        discogsPage = DISCOGS_PAGE.takeIf { source == BridgeFetchedSource.DISCOGS },
    ),
)

/** The sources that show pictures, answered: Wikimedia Commons with three, Discogs with four. */
private fun pictureSources() =
    BridgePersonSourcePictures(
        sections =
            listOf(
                section(BridgeFetchedSource.COMMONS, COMMONS_PICTURES),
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
        discogsPage = DISCOGS_PAGE,
    )

private val svenskaText =
    text.copy(
        language = "sv",
        bio =
            BridgePersonBio(
                "Juno Vale är en sångerska och pianist som skriver långsamma, nära sånger för röst och piano.",
                BridgePersonSource.WIKIPEDIA,
            ),
        languages = languages.map { it.copy(selected = it.tag == "sv") },
    )

@Composable
private fun Editor(
    otherNames: List<String> = emptyList(),
    text: BridgePersonEditText = fm.bae.app.shots.text,
) {
    AndroidLibraryPersonEdit(
        shown =
            PersonEditShown(
                head = head(otherNames),
                text = rememberUpdatedState(text),
                pictures = rememberUpdatedState(pictures()),
                menu = rememberUpdatedState(null),
                discogsDataNotice = shotWording.discogsDataNotice,
            ),
        draft = PersonEditDraft(),
        failure = rememberUpdatedState(null),
        onRetry = {},
        actions = PersonEditActions({}, {}, {}, {}, {}, PictureActions({}, {}, {})),
    )
}

/** The editor with the bio's source menu drawn over it, as its window would show it. */
@Composable
private fun EditorWithMenu(sources: BridgePersonSourceMenus) {
    Box {
        Editor()
        OpenMenu(
            top = BIO_MENU_TOP,
            end = ThemeSpace.section,
            shape = SOURCE_MENU_SHAPE,
            shadowElevation = SOURCE_MENU_ELEVATION,
            verticalPadding = SOURCE_MENU_PADDING,
        ) {
            TextMenuItems(
                SourcesShown({ LiveValue.Current(sources) }, shotWording.discogsDataNotice) {},
                EditField.BIO,
                { it.bio },
                BridgePersonSource.WIKIPEDIA,
            ) { _, _ -> }
        }
    }
}

@Composable
private fun Pictures(sources: BridgePersonSourcePictures) {
    AndroidPictureSections(
        pictures = rememberUpdatedState(pictures()),
        failure = { null },
        onRetry = {},
        onClose = {},
        onAdd = {},
        onOpen = {},
        sources = { SourceSections(sources, onOpen = { _, _, _ -> }, discogsDataNotice = shotWording.discogsDataNotice) },
    )
}

// What the picture sections' component shots draw, from this file's fixtures.

/** The kept pictures of Juno Vale: [count] of them, the first the main picture. */
internal fun previewKeptPictures(count: Int) =
    BridgePersonPictures(pictures = (1..count).map { kept(it, isMain = it == 1) }, count = count.toUInt())

/** Wikimedia Commons' and Discogs' pictures, the third of Discogs' four a picture the library holds a copy of. */
internal fun previewPictureSources() = pictureSources()

/** The pictures screen when no source can be reached. */
internal fun previewUnreachablePictures() = unreachablePictures()

/** Both sources still answering. */
internal fun previewFetchingPictures(musicBrainzBusy: Boolean = false) =
    BridgePersonSourcePictures(
        sections = emptyList(),
        asking =
            if (musicBrainzBusy) {
                BridgeAskingSources.MusicBrainzBusy
            } else {
                BridgeAskingSources.Named(listOf(BridgeFetchedSource.COMMONS, BridgeFetchedSource.DISCOGS))
            },
        unreachable = null,
    )

internal fun previewKeptPicture(
    number: Int,
    isMain: Boolean,
) = kept(number, isMain)

/** A kept picture, not the main one, that was copied from Discogs. */
internal fun previewKeptDiscogsPicture(number: Int) = kept(number, isMain = false, discogsPage = DISCOGS_PAGE)
