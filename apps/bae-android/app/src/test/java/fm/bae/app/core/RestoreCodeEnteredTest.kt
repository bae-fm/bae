package fm.bae.app.core

import androidx.compose.ui.input.key.Key
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.text.TextRange
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.fakecore.WelcomeCall
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The person of a new phone types the restore code of an S3 library, and the welcome asks for the storage's key. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = WelcomeFakeApp::class, qualifiers = "w411dp-h914dp")
class RestoreCodeEnteredTest : WelcomeInteraction() {
    @Test
    fun theCodeFieldGroupsTheCodeAndMovesTheCaret() {
        settleLaunch()
        compose.clickText("Enter code")
        val field = compose.onNode(hasSetTextAction())
        field.performClick()
        compose.waitForIdle()
        val before = device.calls.size
        val prefix = RESTORE_CODE.substringBefore('-')
        val afterPrefix = RESTORE_CODE.substringAfter('-')
        assertWithinBudget(Interaction.TYPE_RESTORE_CODE, type(field, "--"))
        compose.onNodeWithText("Continue").assertIsNotEnabled()
        assertWithinBudget(Interaction.TYPE_RESTORE_CODE, type(field, prefix))
        assertWithinBudget(Interaction.TYPE_RESTORE_CODE, type(field, afterPrefix.take(1)))
        assertCaretAfterFirstGroup(field, prefix, afterPrefix.first())
        val rest = afterPrefix.drop(1).chunked(4).joinToString("-")
        assertWithinBudget(Interaction.TYPE_RESTORE_CODE, type(field, rest))
        assertEquals(emptyList<WelcomeCall>(), device.calls.drop(before))
    }

    @Test
    fun theWelcomeAsksForTheS3Key() {
        settleLaunch()
        compose.typeCode(RESTORE_CODE)
        val before = device.calls.size

        perform(Interaction.ENTER_RESTORE_CODE, { compose.clickText("Continue") }) {
            compose.requireShown("Enter your credentials for your S3 storage.")
            assertEquals(listOf(WelcomeCall.ListSavedCodes), device.calls.drop(before))
        }
    }

    private fun type(
        field: SemanticsNodeInteraction,
        text: String,
    ) = compose.counting { field.performTextInput(text) }

    private fun assertCaretAfterFirstGroup(
        field: SemanticsNodeInteraction,
        prefix: String,
        nextCharacter: Char,
    ) {
        val grouped = "$prefix $nextCharacter"
        val semantics = field.fetchSemanticsNode().config
        assertEquals(grouped, semantics[SemanticsProperties.EditableText].text)
        val inputEnd = semantics[SemanticsProperties.InputText].length
        assertEquals(TextRange(inputEnd), semantics[SemanticsProperties.TextSelectionRange])
        field.performSemanticsAction(SemanticsActions.SetSelection) { select ->
            assertFalse(select(grouped.length, grouped.length, false))
        }
        // Word navigation starts at the displayed caret and stops before the new group's first character.
        field.performKeyInput {
            keyDown(Key.CtrlLeft)
            pressKey(Key.DirectionLeft)
            keyUp(Key.CtrlLeft)
        }
        assertEquals(TextRange(inputEnd - 1), field.fetchSemanticsNode().config[SemanticsProperties.TextSelectionRange])
        field.performSemanticsAction(SemanticsActions.SetSelection) { select ->
            select(grouped.length, grouped.length, false)
        }
    }
}
