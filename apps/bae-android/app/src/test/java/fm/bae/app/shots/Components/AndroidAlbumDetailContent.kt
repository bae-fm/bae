package fm.bae.app.shots

import androidx.compose.foundation.lazy.rememberLazyListState
import fm.bae.app.ui.albumdetail.AndroidAlbumDetailContent
import fm.bae.app.ui.albumdetail.block
import org.junit.Test

/** The component shots of `AndroidAlbumDetailContent`, one for each row of its preview. */
class AndroidAlbumDetailContentShots : BaeBoardShot() {
    @Test
    fun androidComponentAlbumDetailContentResting() =
        component("android.component.album-detail-content.resting") {
            AndroidAlbumDetailContent(rememberLazyListState()) {
                block { PreviewSlot("The header") }
                block { PreviewSlot("The tracks") }
            }
        }
}
