package fm.bae.app.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.work.countsLayout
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
 * where the title sits too.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun AndroidSheet(
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier,
    heading: AndroidSheetHeading = AndroidSheetHeading(),
    content: @Composable ColumnScope.() -> Unit,
) {
    ModalBottomSheet(
        onDismissRequest = onDismiss,
        // The sheet, its drag handle included, is named by its title, as a dialog is, so TalkBack says it when the
        // sheet opens.
        modifier = modifier.dialogPane(heading.title).countsLayout("AndroidSheet"),
        sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
        scrimColor = BaeTheme.colors.scrim,
        dragHandle = { AndroidSheetDragHandle() },
    ) {
        AndroidSheetBody(heading, content)
    }
}

/** The bar gives TalkBack the drag handle's name at the visible bar's bounds. */
@Composable
fun AndroidSheetDragHandle() {
    val label = stringResource(MaterialR.string.m3c_bottom_sheet_drag_handle_description)
    val color = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.4f)
    Box(
        modifier =
            Modifier
                .padding(vertical = 22.dp)
                .semantics {
                    role = Role.Button
                    contentDescription = label
                }.size(width = 32.dp, height = 4.dp)
                .background(color, MaterialTheme.shapes.extraLarge)
                .countsLayout("AndroidSheetDragHandle"),
    )
}

/**
 * What an [AndroidSheet] holds, with the sheet's insets. It is separate so a shot can draw it: a
 * [ModalBottomSheet] opens a window the shots don't render.
 */
@Composable
fun AndroidSheetBody(
    heading: AndroidSheetHeading,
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
        heading.note?.let {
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
