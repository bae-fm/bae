package fm.bae.app.ui.components

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonColors
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.layout.layout
import androidx.compose.ui.unit.dp
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.LocalPrimaryFill
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeIcon
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.work.countsLayout

/** How loud a button is: [FILLED] is the action a screen is for, [OUTLINED] sits beside it, [TONAL] stands alone. */
enum class ButtonKind { FILLED, TONAL, OUTLINED, TEXT }

/**
 * [DESTRUCTIVE] is in the danger colour; [NEUTRAL] is in the screen's text colour, beside a destructive one;
 * [INVERSE] is a text button on the inverse surface, as a snackbar's Retry, in Material's inverse primary.
 */
enum class ButtonTone { DEFAULT, DESTRUCTIVE, NEUTRAL, INVERSE }

/**
 * Where a [ButtonKind.TEXT] button on its own line lines its words up: [TEXT] flush with the plain text
 * above it, [FIELD] with the text inside the field above it, 16dp in.
 */
enum class ButtonAlign { TEXT, FIELD }

/**
 * Material's button of the [kind] given, with the shared primary fill for a filled one and no added
 * elevation. A [ButtonTone.DESTRUCTIVE] button is the danger colour, and a [ButtonTone.NEUTRAL] one
 * beside another button (Cancel, Keep, a notice's Details) the screen's text colour, so only one button
 * of a row has colour. [icon] leads the words, as the album page's pin control draws it. [large] is the welcome
 * screen's size. [alignTo] moves a text button's words over the text or field above it, cancelling the
 * button's own 12dp side padding. A [small] button is 32dp tall with 12dp beside its words; a [menu]
 * button opens a menu, which its down arrow after the words says, 8dp from the button's end. A text
 * button keeps its own 12dp. A [stage] button sits on the gallery's backdrop, which is dark in both
 * modes: a tonal one draws dark mode's tile under white words, and a text one dark mode's accent or
 * the stage's text colour for a neutral action.
 */
@Composable
fun AndroidButton(
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    kind: ButtonKind = ButtonKind.FILLED,
    tone: ButtonTone = ButtonTone.DEFAULT,
    large: Boolean = false,
    alignTo: ButtonAlign? = null,
    enabled: Boolean = true,
    icon: ImageVector? = null,
    stage: Boolean = false,
    small: Boolean = false,
    menu: Boolean = false,
    content: @Composable RowScope.() -> Unit,
) {
    val sized = modifier.sizedFor(alignTo, large, small)
    val labelled = withMenuArrow(menu, withIcon(icon, content))
    val padding =
        when {
            // The down arrow has room of its own, so it sits nearer the edge than words do.
            small && menu -> PaddingValues(start = ThemeSpace.group, end = ThemeSpace.related)

            small -> PaddingValues(horizontal = ThemeSpace.group)

            menu -> PaddingValues(start = ThemeSpace.section, end = ThemeSpace.related)

            else -> ButtonDefaults.ContentPadding
        }
    val toneColor = tone.color(MaterialTheme.colorScheme)
    when (kind) {
        ButtonKind.FILLED -> {
            Button(
                onClick = onClick,
                modifier = sized.countsLayout("AndroidButton"),
                enabled = enabled,
                colors = filledColors(tone),
                elevation = null,
                contentPadding = padding,
                content = labelled,
            )
        }

        ButtonKind.TONAL -> {
            FilledTonalButton(
                onClick = onClick,
                modifier = sized.countsLayout("AndroidButton"),
                enabled = enabled,
                colors = if (stage) stageTonalColors() else tonalColors(),
                contentPadding = padding,
                content = labelled,
            )
        }

        ButtonKind.OUTLINED -> {
            if (toneColor == null) {
                PlainOutlinedButton(onClick, sized.countsLayout("AndroidButton"), enabled, padding, labelled)
            } else {
                OutlinedButton(
                    onClick = onClick,
                    modifier = sized.countsLayout("AndroidButton"),
                    enabled = enabled,
                    colors = outlinedColors(toneColor),
                    border = BorderStroke(1.dp, toneColor),
                    contentPadding = padding,
                    content = labelled,
                )
            }
        }

        ButtonKind.TEXT -> {
            TextButton(
                onClick = onClick,
                modifier = sized.countsLayout("AndroidButton"),
                enabled = enabled,
                colors = if (stage) stageTextColors(tone) else textColors(toneColor),
                content = labelled,
            )
        }
    }
}

@Composable
private fun filledColors(tone: ButtonTone): ButtonColors =
    if (tone == ButtonTone.DESTRUCTIVE) {
        ButtonDefaults.buttonColors(
            containerColor = MaterialTheme.colorScheme.error,
            contentColor = MaterialTheme.colorScheme.background,
            disabledContainerColor = disabledContainer(),
            disabledContentColor = disabledContent(),
        )
    } else {
        ButtonDefaults.buttonColors(
            containerColor = LocalPrimaryFill.current,
            contentColor = BaeTheme.colors.onFill,
            disabledContainerColor = disabledContainer(),
            disabledContentColor = disabledContent(),
        )
    }

/** The tone's text colour, or null where the button's own is kept. */
internal fun ButtonTone.color(scheme: ColorScheme): Color? =
    when (this) {
        ButtonTone.DEFAULT -> null
        ButtonTone.DESTRUCTIVE -> scheme.error
        ButtonTone.NEUTRAL -> scheme.onSurface
        ButtonTone.INVERSE -> scheme.inversePrimary
    }

/** The button's label [content], with a down arrow after it when [menu]. */
private fun withMenuArrow(
    menu: Boolean,
    content: @Composable RowScope.() -> Unit,
): @Composable RowScope.() -> Unit =
    if (!menu) {
        content
    } else {
        {
            content()
            Spacer(modifier = Modifier.width(ThemeSpace.inline))
            Icon(SymbolIcons.ExpandMore, contentDescription = null, modifier = Modifier.size(ThemeIcon.medium))
        }
    }

/** The button's label [content], after the [icon] and a gap when there is one. */
private fun withIcon(
    icon: ImageVector?,
    content: @Composable RowScope.() -> Unit,
): @Composable RowScope.() -> Unit =
    if (icon == null) {
        content
    } else {
        {
            Icon(icon, contentDescription = null, modifier = Modifier.size(ThemeIcon.medium))
            Spacer(modifier = Modifier.width(ThemeSpace.related))
            content()
        }
    }

/** This modifier with the button's offset for [alignTo] and its height for [large] or [small], at no least width. */
private fun Modifier.sizedFor(
    alignTo: ButtonAlign?,
    large: Boolean,
    small: Boolean,
): Modifier {
    val aligned =
        when (alignTo) {
            null -> this
            ButtonAlign.TEXT -> offset(x = -TEXT_BUTTON_PADDING)
            ButtonAlign.FIELD -> offset(x = FIELD_TEXT_INSET - TEXT_BUTTON_PADDING)
        }
    val height =
        when {
            large -> aligned.height(LARGE_HEIGHT)
            small -> aligned.height(SMALL_HEIGHT)
            else -> aligned
        }
    return height.withoutMinimumWidth()
}

/** An outlined button in no tone: its words in the text colour, inside a 1dp edge in the secondary one. */
@Composable
private fun PlainOutlinedButton(
    onClick: () -> Unit,
    modifier: Modifier,
    enabled: Boolean,
    padding: PaddingValues,
    content: @Composable RowScope.() -> Unit,
) {
    OutlinedButton(
        onClick = onClick,
        modifier = modifier.countsLayout("PlainOutlinedButton"),
        enabled = enabled,
        colors = outlinedColors(MaterialTheme.colorScheme.onSurface),
        border = BorderStroke(1.dp, outlineColor(enabled)),
        contentPadding = padding,
        content = content,
    )
}

/** The outline of a plain outlined button: the secondary text colour, and Material's 12% of the text's when off. */
@Composable
private fun outlineColor(enabled: Boolean): Color =
    if (enabled) {
        MaterialTheme.colorScheme.onSurfaceVariant
    } else {
        disabledContainer()
    }

/**
 * Material gives each button a 58dp minimum width, which makes a short label such as Save or Pair wider than
 * its padding and words (the board draws no minimum). Material applies its minimum only while the incoming
 * minimum width is 0, so this asks the button for at least 1px, which leaves every real width unchanged.
 */
private fun Modifier.withoutMinimumWidth(): Modifier =
    layout { measurable, constraints ->
        val placeable = measurable.measure(constraints.copy(minWidth = maxOf(constraints.minWidth, 1)))
        layout(placeable.width, placeable.height) { placeable.place(0, 0) }
    }

private val LARGE_HEIGHT = 48.dp
private val SMALL_HEIGHT = 32.dp

/** Material's text button pads its words 12dp from each side. */
internal val TEXT_BUTTON_PADDING = 12.dp

/** A text field's text sits 16dp in from its edge. */
private val FIELD_TEXT_INSET = 16.dp
