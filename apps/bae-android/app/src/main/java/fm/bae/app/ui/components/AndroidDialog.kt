package fm.bae.app.ui.components

import android.view.WindowManager
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material3.AlertDialogDefaults
import androidx.compose.material3.BasicAlertDialog
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ProvideTextStyle
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.LineBreak
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.DialogProperties
import androidx.compose.ui.window.DialogWindowProvider
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.work.countsLayout

/**
 * A dialog's title with its [message] under it, 8 apart: the supporting text
 * Material sets under a headline, not content a section-step below. It draws
 * its own text styles, so a screenshot can draw it outside a dialog's window.
 */
@Composable
fun DialogHead(
    title: String?,
    message: String?,
) {
    Column(
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.related),
        modifier = Modifier.countsLayout("DialogHead"),
    ) {
        title?.let {
            Text(text = it, style = ThemeText.androidDialogTitle.style, color = MaterialTheme.colorScheme.onSurface)
        }
        message?.let {
            Text(
                text = it,
                style = ThemeText.body.style.copy(lineBreak = LineBreak.Paragraph),
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
    }
}

/**
 * Names a dialog's pane by its [title], as the board labels its dialog: TalkBack announces the title when the dialog
 * opens. A dialog with no title has no name.
 */
fun Modifier.dialogPane(title: String?): Modifier = title?.let { semantics { paneTitle = it } } ?: this

/** The width, padding included, that the design system gives a dialog whose board states none. */
private val DIALOG_WIDTH = 312.dp

/** The width, padding included, that the boards give most dialogs that state one. */
val WIDE_DIALOG_WIDTH = 340.dp

/** The width, padding included, that the boards of a device removal and a device reset give their dialogs. */
val NARROW_DIALOG_WIDTH = 320.dp

/**
 * One button of a dialog's last row: its [label], what a tap does, and whether it takes a tap now. An
 * action is [destructive] when it loses something, and [filled] when it is what the dialog is for, such as
 * Play after a side ends. Two actions that say and do the same are equal to Compose, so a dialog whose parts
 * are equal is skipped. An [enabled] that reads states runs only the button again when its answer changes.
 */
data class DialogAction(
    val label: String,
    val onClick: () -> Unit,
    val enabled: () -> Boolean = { true },
    val destructive: Boolean = false,
    val filled: Boolean = false,
)

/**
 * A dialog's last row, at its right: [dismiss] (Cancel) first, then the [action], in the accent, in the
 * danger colour when destructive, or as the accent's filled button when filled. Beside an action, Cancel is
 * in the text colour, so two coloured buttons never sit side by side; alone, as under a list of choices, it
 * keeps the accent.
 */
@Composable
fun AndroidDialogActions(
    action: DialogAction?,
    dismiss: DialogAction?,
) {
    Row(
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.related, Alignment.End),
        modifier = Modifier.countsLayout("AndroidDialogActions"),
    ) {
        dismiss?.let {
            DialogActionButton(
                action = it,
                kind = ButtonKind.TEXT,
                tone = if (action != null) ButtonTone.NEUTRAL else ButtonTone.DEFAULT,
            )
        }
        action?.let {
            DialogActionButton(
                action = it,
                kind = if (it.filled) ButtonKind.FILLED else ButtonKind.TEXT,
                tone = if (it.destructive) ButtonTone.DESTRUCTIVE else ButtonTone.DEFAULT,
            )
        }
    }
}

/** The button reads its own availability where it draws. */
@Composable
private fun DialogActionButton(
    action: DialogAction,
    kind: ButtonKind,
    tone: ButtonTone,
) {
    // Derived, so that a state [DialogAction.enabled] reads runs the button again only when its answer changes.
    val enabled by remember(action) { derivedStateOf(action.enabled) }
    AndroidButton(
        kind = kind,
        tone = tone,
        onClick = action.onClick,
        enabled = enabled,
        modifier = Modifier.countsLayout("DialogActionButton"),
    ) {
        Text(action.label)
    }
}

/**
 * What a dialog says and offers: its [title], [message] and [content], its [action] and [dismiss] buttons,
 * and the [width] it holds.
 */
data class DialogParts(
    val action: DialogAction? = null,
    val dismiss: DialogAction? = null,
    val title: String? = null,
    val message: String? = null,
    val content: @Composable (() -> Unit)? = null,
    val width: Dp = DIALOG_WIDTH,
)

/**
 * A dialog with the line under the title set as its
 * [message] (see [DialogHead]); [content] is whatever follows it, and [AndroidDialogActions] ends it. A
 * dialog is [width] wide, padding included, which is 312 unless a board draws it otherwise.
 */
@Composable
fun AndroidDialog(
    onDismissRequest: () -> Unit,
    action: DialogAction? = null,
    dismiss: DialogAction? = null,
    title: String? = null,
    message: String? = null,
    content: @Composable (() -> Unit)? = null,
    width: Dp = DIALOG_WIDTH,
    modifier: Modifier = Modifier,
) {
    AndroidDialog(
        onDismissRequest,
        DialogParts(action, dismiss, title, message, content, width),
        modifier,
    )
}

/** The dialog [parts] in a window of their own. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun AndroidDialog(
    onDismissRequest: () -> Unit,
    parts: DialogParts,
    modifier: Modifier = Modifier,
) {
    BasicAlertDialog(
        onDismissRequest = onDismissRequest,
        modifier = modifier.dialogPane(parts.title).countsLayout("AndroidDialog"),
        // The dialog takes its width from [parts]. At the platform's default width, a window wider than it that has
        // a text field lays out again on every frame for as long as it shows.
        properties = DialogProperties(usePlatformDefaultWidth = false),
    ) {
        DialogScrim(BaeTheme.colors.scrim)
        AndroidDialogContent(parts)
    }
}

/** The dialog's surface and content, which a shot can also draw over its screen. */
@Composable
fun AndroidDialogContent(
    parts: DialogParts,
    modifier: Modifier = Modifier,
) {
    Surface(
        modifier = modifier.width(parts.width).countsLayout("AndroidDialogContent"),
        shape = AlertDialogDefaults.shape,
        color = AlertDialogDefaults.containerColor,
        tonalElevation = AlertDialogDefaults.TonalElevation,
    ) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(ThemeSpace.section),
            verticalArrangement = Arrangement.spacedBy(ThemeSpace.edge),
        ) {
            if (parts.title != null || parts.message != null) DialogHead(parts.title, parts.message)
            parts.content?.let { content ->
                Box(modifier = Modifier.weight(1f, fill = false)) {
                    CompositionLocalProvider(LocalContentColor provides AlertDialogDefaults.textContentColor) {
                        ProvideTextStyle(MaterialTheme.typography.bodyMedium) { content() }
                    }
                }
            }
            Box(
                modifier = Modifier.fillMaxWidth().padding(top = ThemeSpace.related),
                contentAlignment = Alignment.CenterEnd,
            ) {
                AndroidDialogActions(parts.action, parts.dismiss)
            }
        }
    }
}

/**
 * Dims the screen behind the dialog window with the design system's scrim. The window dims with black at the scrim's
 * opacity, which is the scrim colour laid over the screen. DialogScrim draws nothing itself and runs inside the
 * dialog's window.
 */
@Composable
private fun DialogScrim(scrim: Color) {
    val window = (LocalView.current.parent as DialogWindowProvider).window
    SideEffect {
        window.addFlags(WindowManager.LayoutParams.FLAG_DIM_BEHIND)
        window.setDimAmount(scrim.alpha)
    }
}
