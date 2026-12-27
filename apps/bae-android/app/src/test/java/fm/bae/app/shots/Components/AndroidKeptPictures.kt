package fm.bae.app.shots

import androidx.compose.runtime.Composable
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.library.AndroidKeptPictures
import org.junit.Test
import uniffi.bae_bridge_people.BridgePersonPicture

class AndroidKeptPicturesShots : BaeBoardShot() {
    @Test
    fun androidComponentKeptPicturesTwoPictures() = component("android.component.kept-pictures.two-pictures") { Kept(main = 1) }

    @Test
    fun androidComponentKeptPicturesSecondIsMain() = component("android.component.kept-pictures.second-is-main") { Kept(main = 2) }
}

@Composable
private fun Kept(main: Int) {
    val pictures =
        (1..2).map { number ->
            BridgePersonPicture(
                "picture-$number",
                PreviewData.imageRef("Juno Vale $number"),
                number == main,
                originUrl = null,
                discogsPage = null,
            )
        }
    Portraits { InScreenColumn(ThemeSpace.section) { AndroidKeptPictures(pictures, onBrowse = {}, onAdd = {}) } }
}
