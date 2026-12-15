package fm.bae.app.core

import androidx.compose.ui.input.key.Key
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.text.TextRange
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.CoreAnswered
import fm.bae.app.NewPhoneTestApp
import fm.bae.app.activity.MainActivity
import fm.bae.app.ui.work.Interaction
import fm.bae.app.ui.work.WorkBudgets
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The person of a new phone types the restore code of an S3 library, and the welcome asks for the storage's key. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = NewPhoneTestApp::class, qualifiers = "w411dp-h914dp")
class RestoreCodeEnteredTest {
    @get:Rule
    val folder = TemporaryFolder()

    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theWelcomeAsksForTheS3Key() {
        val app = compose.activity.application as NewPhoneTestApp
        compose.registerIdlingResource(CoreAnswered(checkNotNull(app.coreWaits)))
        OtherDevice(app.diagnostics, folder).use { other ->
            val code = other.restoreCode()
            compose.waitUntilShown("Enter code")
            compose.onNodeWithText("Enter code").performClick()
            val field = compose.onNode(hasSetTextAction())
            field.performClick()
            compose.waitForIdle()
            val prefix = code.substringBefore(' ')
            val afterPrefix = code.substringAfter(' ')
            val separators = type(field, "--")
            compose.onNodeWithText("Continue").assertIsNotEnabled()
            val firstGroup = type(field, prefix)
            val acrossBoundary = type(field, afterPrefix.take(1))
            assertCaretAfterFirstGroup(field, prefix, afterPrefix.first())
            val typing =
                listOf(
                    separators,
                    firstGroup,
                    acrossBoundary,
                    type(field, afterPrefix.drop(1).replace(' ', '-')),
                )

            val counter = compose.counting { compose.onNodeWithText("Continue").performClick() }

            compose.requireShown("Enter your credentials for your S3 storage.")
            val typingOverBudget = typing.flatMap { WorkBudgets.overBudget(Interaction.TYPE_RESTORE_CODE, it) }.distinct()
            assertEquals(emptyList<String>(), typingOverBudget)
            assertEquals(emptyList<String>(), WorkBudgets.overBudget(Interaction.ENTER_RESTORE_CODE, counter))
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
