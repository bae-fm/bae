package fm.bae.app.shots

import androidx.compose.runtime.Composable
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.components.AndroidListRow
import org.junit.Test

/** The component shots of `AndroidListRow`, one for each row of its preview. */
class AndroidListRowShots : BaeBoardShot() {
    @Test
    fun androidComponentListRowResting() = component("android.component.list-row.resting") { Entry() }
}

@Composable
private fun Entry() =
    Covers {
        AndroidListRow(
            title = "Copper Sky",
            subtitle = "Odile Fen · 388 MB",
            trailing = "Pinned",
            art = PreviewData.imageRef("Copper Sky"),
            onClick = {},
        )
    }
