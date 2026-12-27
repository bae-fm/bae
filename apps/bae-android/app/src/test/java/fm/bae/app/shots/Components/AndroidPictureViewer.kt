package fm.bae.app.shots

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import fm.bae.app.data.LiveValue
import fm.bae.app.ui.library.AndroidPictureViewer
import fm.bae.app.ui.library.ViewedPicture
import org.junit.Test

/** The component shots of `AndroidPictureViewer`, one for each row of its preview: a picture in a 412 by 874 screen. */
class AndroidPictureViewerShots : BaeBoardShot() {
    @Test
    fun androidComponentPictureViewerSourcePicture() =
        component("android.component.picture-viewer.source-picture") { Viewer(previewDiscogsPicture(1)) }

    @Test
    fun androidComponentPictureViewerCommonsPicture() =
        component("android.component.picture-viewer.commons-picture") { Viewer(previewCommonsPicture()) }

    @Test
    fun androidComponentPictureViewerKeptPicture() =
        component("android.component.picture-viewer.kept-picture") { Viewer(ViewedPicture.Kept(previewKeptDiscogsPicture(2))) }

    @Test
    fun androidComponentPictureViewerMainPicture() =
        component("android.component.picture-viewer.main-picture") { Viewer(ViewedPicture.Kept(previewKeptPicture(1, isMain = true))) }

    @Test
    fun androidComponentPictureViewerCopyAlreadyKept() =
        component("android.component.picture-viewer.copy-already-kept") { Viewer(previewDiscogsPicture(3), copyKept = true) }
}

@Composable
private fun Viewer(
    picture: ViewedPicture,
    copyKept: Boolean = false,
) = Portraits {
    Box(modifier = Modifier.size(412.dp, 874.dp)) {
        AndroidPictureViewer(
            picture,
            kept = { if (picture is ViewedPicture.Source) LiveValue.Current(copyKept) else null },
            onRetryKept = {},
            onClose = {},
            onAct = {},
            discogsDataNotice = shotWording.discogsDataNotice,
        )
    }
}
