package fm.bae.app.shots

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.ui.Modifier
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.albumdetail.AndroidGalleryCaption
import org.junit.Test

/** The component shot of `AndroidGalleryCaption`, one for each row of its preview. */
class AndroidGalleryCaptionShots : BaeBoardShot() {
    @Test
    fun androidComponentGalleryCaptionName() =
        component("android.component.gallery-caption.name") {
            Box(modifier = Modifier.fillMaxWidth().background(BaeTheme.colors.backdrop)) { AndroidGalleryCaption("front.jpg") }
        }
}
