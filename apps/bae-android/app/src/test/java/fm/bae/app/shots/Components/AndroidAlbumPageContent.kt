package fm.bae.app.shots

import androidx.compose.foundation.lazy.rememberLazyListState
import fm.bae.app.ui.albumpage.AndroidAlbumPageContent
import fm.bae.app.ui.albumpage.block
import org.junit.Test

/** The component shots of `AndroidAlbumPageContent`, one for each row of its preview. */
class AndroidAlbumPageContentShots : BaeBoardShot() {
    @Test
    fun androidComponentAlbumPageContentResting() =
        component("android.component.album-page-content.resting") {
            AndroidAlbumPageContent(rememberLazyListState()) {
                block { PreviewSlot("The header") }
                block { PreviewSlot("The tracks") }
            }
        }
}
