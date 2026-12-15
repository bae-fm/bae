package fm.bae.app.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalViewConfiguration
import androidx.compose.ui.platform.ViewConfiguration
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.dismiss
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.rememberScreenScope
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.launch
import androidx.compose.material3.R as MaterialR

data class AndroidSheetHeading(
    val title: String? = null,
    val note: String? = null,
)

/**
 * A bottom sheet that holds [content] as tall as it is, up to near the top of the screen, under
 * the [heading], which can supply a title, a note, or both. Swiping it down or tapping
 * outside it closes it, so it has no Close button. The sheet insets its content by
 * `ThemeSpace.related`, so rows that inset themselves by `ThemeSpace.edge` put their text 24dp in,
 * where the title sits too. A note that arrives after the sheet opens is [laterNote], which only the sheet's body
 * reads, so its answer runs the body and not the sheet's owner.
 */
@Composable
fun AndroidSheet(
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier,
    heading: AndroidSheetHeading = AndroidSheetHeading(),
    laterNote: () -> String? = NO_LATER_NOTE,
    content: @Composable ColumnScope.() -> Unit,
) {
    AndroidSheet(
        onDismiss = onDismiss,
        paneTitle = heading.title,
        modifier = modifier,
    ) {
        AndroidSheetBody(heading, laterNote, content)
    }
}

private val NO_LATER_NOTE: () -> String? = { null }

/** Opens the sheet window. Its content can close it with the same animation as the handle. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun AndroidSheet(
    onDismiss: () -> Unit,
    paneTitle: String?,
    modifier: Modifier = Modifier,
    content: @Composable ColumnScope.(closeSheet: () -> Unit) -> Unit,
) {
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    val scope = rememberScreenScope()
    val closeSheet: () -> Unit = {
        scope.launch { sheetState.hide() }.invokeOnCompletion {
            if (!sheetState.isVisible) onDismiss()
        }
    }
    ModalBottomSheet(
        onDismissRequest = onDismiss,
        modifier = modifier.dialogPane(paneTitle).countsLayout("AndroidSheet"),
        sheetState = sheetState,
        scrimColor = BaeTheme.colors.scrim,
        // Material puts the action on a wrapper that merges its handle and margins.
        dragHandle = null,
    ) {
        AndroidSheetDragHandle(closeSheet)
        content(closeSheet)
    }
}

/** The visible bar has the accessibility actions. The margin also accepts taps to close the sheet. */
@Composable
fun ColumnScope.AndroidSheetDragHandle(closeSheet: () -> Unit) {
    val label = stringResource(MaterialR.string.m3c_bottom_sheet_drag_handle_description)
    val dismissLabel = stringResource(MaterialR.string.m3c_bottom_sheet_dismiss_description)
    val color = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.4f)
    val configuration = LocalViewConfiguration.current
    val handleConfiguration =
        remember(configuration) {
            object : ViewConfiguration by configuration {
                override val minimumTouchTargetSize = DpSize.Zero
            }
        }
    val close by rememberUpdatedState(closeSheet)
    Box(
        modifier =
            Modifier
                .align(Alignment.CenterHorizontally)
                .widthIn(min = configuration.minimumTouchTargetSize.width)
                .pointerInput(Unit) { detectTapGestures { close() } }
                .padding(vertical = ThemeSpace.edge + ThemeSpace.compact)
                .countsLayout("AndroidSheetDragHandle"),
        contentAlignment = Alignment.Center,
    ) {
        // Compose normally includes the minimum touch area in the bounds it gives TalkBack.
        CompositionLocalProvider(LocalViewConfiguration provides handleConfiguration) {
            Box(
                modifier =
                    Modifier
                        .clickable(role = Role.Button, onClickLabel = dismissLabel, onClick = closeSheet)
                        .semantics {
                            contentDescription = label
                            dismiss(dismissLabel) {
                                closeSheet()
                                true
                            }
                        }.size(width = 32.dp, height = 4.dp)
                        .background(color, MaterialTheme.shapes.extraLarge),
            )
        }
    }
}

/**
 * What an [AndroidSheet] holds, with the sheet's insets. It is separate so a shot can draw it: a
 * [ModalBottomSheet] opens a window the shots don't render.
 */
@Composable
fun AndroidSheetBody(
    heading: AndroidSheetHeading,
    laterNote: () -> String? = NO_LATER_NOTE,
    content: @Composable ColumnScope.() -> Unit,
) {
    val bottomInset = WindowInsets.navigationBars.asPaddingValues().calculateBottomPadding()
    Column(
        modifier =
            Modifier
                .padding(
                    start = ThemeSpace.related,
                    end = ThemeSpace.related,
                    bottom = bottomInset + ThemeSpace.section,
                ).countsLayout("AndroidSheetBody"),
    ) {
        heading.title?.let {
            Text(
                text = it,
                style = ThemeText.androidBarTitle.style,
                color = MaterialTheme.colorScheme.onSurface,
                modifier = Modifier.padding(start = ThemeSpace.edge, end = ThemeSpace.edge, bottom = ThemeSpace.group),
            )
        }
        (heading.note ?: laterNote())?.let {
            Text(
                text = it,
                style = ThemeText.body.style,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier =
                    Modifier.padding(
                        start = ThemeSpace.edge,
                        end = ThemeSpace.edge,
                        bottom = ThemeSpace.section,
                    ),
            )
        }
        content()
    }
}
