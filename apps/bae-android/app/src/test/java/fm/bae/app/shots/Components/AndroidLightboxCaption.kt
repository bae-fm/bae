package fm.bae.app.shots

import android.net.Uri
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.ui.Modifier
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.albumpage.AndroidLightboxCaption
import fm.bae.app.ui.albumpage.LightboxDiscogsLine
import org.junit.Test

/** The component shot of `AndroidLightboxCaption`, one for each row of its preview. */
class AndroidLightboxCaptionShots : BaeBoardShot() {
    @Test
    fun androidComponentLightboxCaptionName() =
        component("android.component.lightbox-caption.name") {
            Box(modifier = Modifier.fillMaxWidth().background(BaeTheme.colors.backdrop)) {
                AndroidLightboxCaption("front.jpg", discogs = null)
            }
        }

    @Test
    fun androidComponentLightboxCaptionNameAndDiscogsNotice() =
        component("android.component.lightbox-caption.name-and-discogs-notice") {
            Box(modifier = Modifier.fillMaxWidth().background(BaeTheme.colors.backdrop)) {
                AndroidLightboxCaption(
                    "front.jpg",
                    discogs = LightboxDiscogsLine(shotWording.discogsDataNotice(), Uri.parse("https://example.com/discogs")),
                )
            }
        }
}
