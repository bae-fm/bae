package fm.bae.app.ui.components

import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.input.OffsetMapping
import androidx.compose.ui.text.input.TransformedText
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.unit.sp
import uniffi.bae_bridge.BridgeCodeEditorText
import uniffi.bae_bridge.bridgeCodeEditorText

/** The extra room the design leaves after each space of a code, so its groups read apart. */
private val WORD_GAP = 4.sp

/** This text with [WORD_GAP] after each space: Compose has no word spacing, so the spaces carry letter spacing. */
fun String.withWordGap(): AnnotatedString =
    buildAnnotatedString {
        append(this@withWordGap)
        this@withWordGap.forEachIndexed { index, char ->
            if (char == ' ') addStyle(SpanStyle(letterSpacing = WORD_GAP), index, index + 1)
        }
    }

/** Draw the code and map the editor's cursor using the text and positions core supplies. */
object CodeGroupTransformation : VisualTransformation {
    override fun filter(text: AnnotatedString): TransformedText {
        val shown = bridgeCodeEditorText(text.text)
        return TransformedText(shown.text.withWordGap(), CodeGroupOffsets(shown))
    }
}

private class CodeGroupOffsets(
    private val shown: BridgeCodeEditorText,
) : OffsetMapping {
    override fun originalToTransformed(offset: Int): Int = shown.originalToDisplay[offset].toInt()

    override fun transformedToOriginal(offset: Int): Int = shown.displayToOriginal[offset].toInt()
}
