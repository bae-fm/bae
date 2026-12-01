package fm.bae.app.shots

import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.library.AndroidDetailScreen
import fm.bae.app.ui.library.ArtistDetailContent
import fm.bae.app.ui.library.ArtistOptionsMenu
import org.junit.Test
import uniffi.bae_bridge.BridgeAlbumAppearance
import uniffi.bae_bridge.BridgeArtistCreditName
import uniffi.bae_bridge.BridgeArtistDetail
import uniffi.bae_bridge.BridgeArtistSummary
import uniffi.bae_bridge.BridgeCountLabel
import uniffi.bae_bridge.BridgeCreditName

/** The shot of an artist's page, drawn as its board draws it. */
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
    fun androidLibraryPerson() = shot("android.library.person") { ScreenScene { Page() } }
}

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
