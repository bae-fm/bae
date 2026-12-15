package fm.bae.app.ui.components

import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.LinkAnnotation
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLinkStyles
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.withLink

/** [text] as one link with no underline, named by [tag], which calls [onClick]. */
internal fun plainLink(
    text: String,
    tag: String,
    onClick: () -> Unit,
): AnnotatedString =
    buildAnnotatedString {
        withLink(
            LinkAnnotation.Clickable(
                tag = tag,
                styles = TextLinkStyles(style = SpanStyle(textDecoration = TextDecoration.None)),
                linkInteractionListener = { onClick() },
            ),
        ) { append(text) }
    }
