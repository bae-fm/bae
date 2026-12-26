package fm.bae.app.shots

import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.components.AndroidLibraryRow
import org.junit.Test

/**
 * The component shots of `AndroidListRow`, a release's row on the Storage screen, which the app
 * draws with `AndroidLibraryRow`.
 */
class AndroidListRowShots : BaeBoardShot() {
    @Test
    fun androidComponentListRowResting() =
        component("android.component.list-row.resting") {
            Covers {
                AndroidLibraryRow(
                    title = "Copper Sky",
                    subtitle = "Odile Fen · 388 MB",
                    trailing = "Pinned",
                    art = PreviewData.imageRef("Copper Sky"),
                )
            }
        }
}
