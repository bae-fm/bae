package fm.bae.app.shots

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidMenuItemStyle
import fm.bae.app.ui.library.AndroidDetailScreen
import fm.bae.app.ui.library.ArtistDetailContent
import fm.bae.app.ui.library.ArtistMenuItems
import fm.bae.app.ui.library.ArtistMergePage
import fm.bae.app.ui.library.ArtistOptionsMenu
import fm.bae.app.ui.library.MergeCandidateRows
import fm.bae.app.ui.library.PictureChoice
import fm.bae.app.ui.library.artistEditParts
import fm.bae.app.ui.library.artistMergeParts
import org.junit.Test
import uniffi.bae_bridge.BridgeAlbumAppearance
import uniffi.bae_bridge.BridgeArtistCreditName
import uniffi.bae_bridge.BridgeArtistDetail
import uniffi.bae_bridge.BridgeArtistSummary
import uniffi.bae_bridge.BridgeCountLabel
import uniffi.bae_bridge.BridgeCreditName
import uniffi.bae_bridge.BridgeKeptName

/** The shots of an artist's page, its menu, and the edit and merge it opens, drawn as the boards draw them. */
class ArtistBoardShots : BaeBoardShot() {
    /** The artist page, with the track the boards play in its bar. */
    @Composable
    private fun Page(detail: BridgeArtistDetail = maraQuill) {
        Covers {
            AndroidDetailScreen(
                onBack = {},
                backLabel = stringResource(R.string.back_to_library),
                nowPlayingBar = { Bar(playingLowTideHours) },
                actions = { ArtistOptionsMenu(onEdit = {}, onMerge = {}) },
            ) {
                ArtistDetailContent(detail = detail, onSelectAlbum = {})
            }
        }
    }

    /** An artist's page: the artist's row, then its albums. */
    @Test
    fun androidLibraryArtist() = shot("android.library.artist") { ScreenScene { Page() } }

    /** The page's ⋮ menu: Edit artist and Merge artist. */
    @Test
    fun androidLibraryArtistMenu() =
        shot("android.library.artist.menu") {
            ScreenScene {
                Box(modifier = Modifier.fillMaxSize()) {
                    Page()
                    OpenMenu(top = MENU_TOP, end = ThemeSpace.related) {
                        AndroidMenuItemStyle { ArtistMenuItems(onEdit = {}, onMerge = {}, close = {}) }
                    }
                }
            }
        }

    /** The Edit artist dialog over the page: the artist's picture with its two buttons, and its name. */
    @Test
    fun androidLibraryArtistEdit() =
        shot("android.library.artist.edit") {
            // The dialog's picture reads the artist's image from the store the boards' artwork fills.
            Covers {
                InPlaceDialogScene(behind = { Page() }) {
                    artistEditParts(
                        name = "Mara Quill",
                        onNameChange = {},
                        picture = PictureChoice.Kept,
                        current = maraQuill.artist.image,
                        onChangePicture = {},
                        onRemovePicture = {},
                        onSave = {},
                        onDismiss = {},
                    )
                }
            }
        }

    /** The merge screen, its field finding the two other artists whose names hold what it says. */
    @Test
    fun androidLibraryArtistMerge() =
        shot("android.library.artist.merge") {
            KeyboardScene {
                Covers {
                    ArtistMergePage(artistName = "Mara Quill", text = "Mara", onTextChange = {}, onBack = {}) {
                        MergeCandidateRows(
                            count = mergeCandidates.size,
                            rowAt = mergeCandidates::getOrNull,
                            listState = rememberLazyListState(),
                            onPick = {},
                        )
                    }
                }
            }
        }

    /** The dialog that asks which name the merge keeps, the page's artist's checked. */
    @Test
    fun androidLibraryArtistMergeConfirm() =
        shot("android.library.artist.merge-confirm") {
            InPlaceDialogScene(behind = { Page() }) {
                artistMergeParts(
                    artistName = "Mara Quill",
                    otherName = "Mara Quil",
                    kept = BridgeKeptName.THIS,
                    onKeep = {},
                    onMerge = {},
                    onDismiss = {},
                )
            }
        }

    /** A page whose artist's tracks credit them by other names, which it lists under the artist's row. */
    @Test
    fun androidLibraryArtistOtherNames() = shot("android.library.artist.other-names") { ScreenScene { Page(coldAssassins) } }
}

/** Where the open menu's top sits: under the ⋮ button it opens from, as the album page's menu sits. */
private val MENU_TOP = 48.dp

private fun artist(
    name: String,
    albums: Int,
): BridgeArtistSummary =
    BridgeArtistSummary(
        artistId = name,
        name = name,
        countLine = BridgeCountLabel(key = "core.library.album_count", count = albums.toULong()),
        image = PreviewData.imageRef(name),
    )

private fun artistPage(
    artist: BridgeArtistSummary,
    otherNames: List<String>,
    albums: List<Pair<String, Int>>,
): BridgeArtistDetail =
    BridgeArtistDetail(
        artist = artist,
        creditNames =
            otherNames.map { name ->
                BridgeArtistCreditName(artistId = artist.artistId, credit = BridgeCreditName(key = name, name = name))
            },
        albums =
            albums.mapIndexed { index, (title, year) ->
                val album = PreviewData.album(id = "a$index", title = title, year = year, cover = PreviewData.imageRef(title))
                BridgeAlbumAppearance(album, false, album.artistLine)
            },
        creditNameCount = otherNames.size.toULong(),
        albumCount = albums.size.toULong(),
    )

/** The artist the boards' page shows, with no other names. */
private val maraQuill =
    artistPage(
        artist("Mara Quill", 4),
        otherNames = emptyList(),
        albums = listOf("Driftwood" to 1972, "Northbound" to 1974, "Field Recordings" to 1979, "Low Tide Hours" to 1992),
    )

/** The artist the other-names board shows, whose tracks credit them by two other names. */
private val coldAssassins =
    artistPage(
        artist("The Cold Assassins", 3),
        otherNames = listOf("Cold Assassins", "The Cold Assassins Band"),
        albums = listOf("Paper Lanterns" to 1971, "Late Arrivals" to 1974, "Long Weekend" to 1976),
    )

/** The artists the merge board's field finds for "Mara". */
private val mergeCandidates = listOf(artist("Mara Quil", 1), artist("Mara Quill Quartet", 2))
