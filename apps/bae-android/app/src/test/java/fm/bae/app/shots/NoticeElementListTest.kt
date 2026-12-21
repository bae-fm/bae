package fm.bae.app.shots

import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import builds.shots.ElementList
import builds.shots.ReadingOrder
import fm.bae.app.DisplayError
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.ErrorAction
import fm.bae.app.ui.components.NoticeButtons
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.StatusTone
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class NoticeElementListTest : BaeBoardShot() {
    @Test
    fun listsClickableNoticeTitleAtItsDrawnBoundsAndButtonsSeparately() {
        val title = "Signed out of Dropbox"
        val action = "Open sync settings"
        compose.settleInBaeLook {
            ShotTheme {
                AndroidNotice(
                    error = DisplayError(title, "Dropbox answered 401"),
                    action = ErrorAction(action) {},
                    tone = StatusTone.WARNING,
                    look = NoticeLook.QUIET,
                    onDismiss = {},
                    onOpenDetails = {},
                    buttons = NoticeButtons.BELOW,
                )
            }
        }

        val drawn = compose.onNodeWithText(title, useUnmergedTree = true).fetchSemanticsNode()
        val density = drawn.layoutInfo.density.density
        val elements =
            ElementList
                .of(
                    "android.test.notice",
                    compose.onRoot().fetchSemanticsNode(),
                    embedded = emptyList(),
                    unmerged = compose.onRoot(useUnmergedTree = true).fetchSemanticsNode(),
                    reading = ReadingOrder { null },
                ).getJSONArray("elements")
        val shown = (0 until elements.length()).map(elements::getJSONObject)

        val heading = shown.single { it.optString("label") == title }
        assertEquals("text", heading.getString("role"))
        val textBounds = heading.getJSONObject("bounds")
        val titleTop = textBounds.getDouble("y")
        val titleBottom = titleTop + textBounds.getDouble("height")
        val titleRight = textBounds.getDouble("x") + textBounds.getDouble("width")
        assertEquals("Title starts at the drawn text", (drawn.positionInRoot.x / density).toDouble(), textBounds.getDouble("x"), 0.1)
        assertEquals("Title spans the drawn text", (drawn.size.width / density).toDouble(), textBounds.getDouble("width"), 0.1)
        assertTrue("Title starts inside the text layout", titleTop >= drawn.positionInRoot.y / density - 0.1)
        assertTrue("Title ends inside the text layout", titleBottom <= (drawn.positionInRoot.y + drawn.size.height) / density + 0.1)

        val dismiss = shown.single { it.optString("label") == "Dismiss" }
        val openSettings = shown.single { it.optString("label") == action }
        assertEquals("button", dismiss.getString("role"))
        assertEquals("button", openSettings.getString("role"))
        assertTrue("Dismiss lies beside the title", titleRight <= dismiss.getJSONObject("bounds").getDouble("x"))
        assertTrue("Open sync settings lies below the title", titleBottom <= openSettings.getJSONObject("bounds").getDouble("y"))
    }
}
