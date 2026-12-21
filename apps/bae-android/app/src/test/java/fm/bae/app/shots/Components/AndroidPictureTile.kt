package fm.bae.app.shots

import androidx.compose.runtime.Composable
import androidx.compose.ui.unit.dp
import fm.bae.app.data.ImageContent
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.library.PictureBadge
import fm.bae.app.ui.library.PictureTile
import org.junit.Test

/** The Android picture tile at the preview's 72 dp size. */
class AndroidPictureTileShots : BaeBoardShot() {
    @Test
    fun androidComponentPictureTileSquare() = component("android.component.picture-tile.square") { Tile() }

    @Test
    fun androidComponentPictureTileRound() = component("android.component.picture-tile.round") { Tile(round = true) }

    @Test
    fun androidComponentPictureTileMain() = component("android.component.picture-tile.main") { Tile(round = true, main = true) }

    @Test
    fun androidComponentPictureTileKeptChip() = component("android.component.picture-tile.kept-chip") { Tile(badge = PictureBadge.KEPT) }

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
    badge: PictureBadge? = null,
) = Portraits {
    PictureTile(
        content = content,
        size = 72.dp,
        round = round,
        badge = badge ?: PictureBadge.MAIN.takeIf { main },
        selected = main,
    )
}
