package fm.bae.app.shots

import android.net.Uri
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import fm.bae.app.ui.components.AndroidDiscogsDataNotice
import org.junit.Test

/** The component shots of `AndroidDiscogsDataNotice`, one for each row of its preview. */
class AndroidDiscogsDataNoticeShots : BaeBoardShot() {
    @Test
    fun androidComponentDiscogsDataNoticeOneLine() = component("android.component.discogs-data-notice.one-line") { Notice(300.dp) }

    @Test
    fun androidComponentDiscogsDataNoticeWrapped() = component("android.component.discogs-data-notice.wrapped") { Notice(100.dp) }
}

@Composable
private fun Notice(width: Dp) =
    Box(Modifier.width(width)) {
        AndroidDiscogsDataNotice(words = shotWording.discogsDataNotice(), page = Uri.parse("https://example.com/discogs"))
    }
