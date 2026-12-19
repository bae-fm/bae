package fm.bae.app.shots

import androidx.compose.runtime.Composable
import androidx.compose.ui.unit.dp
import fm.bae.app.data.ImageContent
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.library.PictureBadge
import fm.bae.app.ui.library.PictureTile
import org.junit.Test

/** The component shots of `PictureTile`, one for each row of its preview: Juno Vale's portrait, 72 across. */
class PictureTileShots : BaeBoardShot() {
    @Test
    fun androidComponentPictureTileSquare() = component("android.component.picture-tile.square") { Tile() }

    @Test
    fun androidComponentPictureTileRound() = component("android.component.picture-tile.round") { Tile(round = true) }

    @Test
    fun androidComponentPictureTileMain() = component("android.component.picture-tile.main") { Tile(round = true, main = true) }

    @Test
    fun androidComponentPictureTileKeptChip() =
        component("android.component.picture-tile.kept-chip") {
            Tile(content = ImageContent.SourcePicture(sourcePicture(6)), badge = PictureBadge.KEPT)
        }

    @Test
    fun androidComponentPictureTileSelected() =
        component("android.component.picture-tile.selected") { Tile(content = libraryPicture("Juno Vale 2"), selected = true) }

    /** The preview's button row is the same tile: the Android app opens a tile from a tap on it, which draws nothing more. */
    @Test
    fun androidComponentPictureTileButton() = component("android.component.picture-tile.button") { Tile() }

    @Test
    fun androidComponentPictureTileAnotherPicture() =
        component("android.component.picture-tile.another-picture") { Tile(content = ImageContent.SourcePicture(sourcePicture(9))) }
}

private fun libraryPicture(name: String) = ImageContent.LibraryImage(PreviewData.imageRef(name))

@Composable
private fun Tile(
    content: ImageContent = libraryPicture("Juno Vale"),
    round: Boolean = false,
    main: Boolean = false,
    selected: Boolean = false,
    badge: PictureBadge? = null,
) = Portraits {
    PictureTile(
        content = content,
        size = 72.dp,
        round = round,
        badge = badge ?: PictureBadge.MAIN.takeIf { main },
        selected = selected,
    )
}
