package fm.bae.app.ui.library

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidIconButton
import fm.bae.app.ui.components.AndroidInlineIconButton
import fm.bae.app.ui.work.countsLayout

/**
 * The search field's height; its pill shape is half of it. The field's own box has it, as the board's field does,
 * not only its decoration.
 */
private val SEARCH_FIELD_HEIGHT = 56.dp

@Composable
fun AndroidSearchBar(
    query: String,
    onQueryChange: (String) -> Unit,
    onClose: () -> Unit,
) {
    val focusRequester = remember { FocusRequester() }
    LaunchedEffect(Unit) { focusRequester.requestFocus() }
    val (field, edit) = rememberFieldValue(query, onQueryChange)
    Surface(color = MaterialTheme.colorScheme.surface, modifier = Modifier.countsLayout("AndroidSearchBar")) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(ThemeSpace.related),
            horizontalArrangement = Arrangement.spacedBy(ThemeSpace.inline),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            AndroidIconButton(
                SymbolIcons.ArrowBack,
                stringResource(R.string.close_search),
                onClick = onClose,
            )
            BasicTextField(
                value = field,
                onValueChange = edit,
                modifier = Modifier.weight(1f).height(SEARCH_FIELD_HEIGHT).focusRequester(focusRequester),
                textStyle = ThemeText.androidBodyLarge.style.copy(color = MaterialTheme.colorScheme.onSurface),
                singleLine = true,
                cursorBrush = SolidColor(MaterialTheme.colorScheme.primary),
                decorationBox = { input ->
                    Row(
                        modifier =
                            Modifier
                                .fillMaxSize()
                                .background(BaeTheme.surfaces.elevated, CircleShape)
                                .padding(horizontal = ThemeSpace.edge),
                        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.edge),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Box(modifier = Modifier.weight(1f)) {
                            if (query.isEmpty()) {
                                Text(
                                    stringResource(R.string.search_placeholder),
                                    style = ThemeText.androidBodyLarge.style,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                            }
                            input()
                        }
                        if (query.isNotEmpty()) {
                            AndroidInlineIconButton(
                                icon = SymbolIcons.Close,
                                contentDescription = stringResource(R.string.clear_search),
                                onClick = { onQueryChange("") },
                            )
                        }
                    }
                },
            )
        }
    }
}

/**
 * The field's text, cursor and selection for [query], with the cursor after a query it did not type itself, such as
 * the one it opens with, and the field's edit of them, which tells [onQueryChange] a changed text.
 */
@Composable
private fun rememberFieldValue(
    query: String,
    onQueryChange: (String) -> Unit,
): Pair<TextFieldValue, (TextFieldValue) -> Unit> {
    var field by remember { mutableStateOf(TextFieldValue(query, TextRange(query.length))) }
    if (field.text != query) field = TextFieldValue(query, TextRange(query.length))
    return field to { edited ->
        field = edited
        if (edited.text != query) onQueryChange(edited.text)
    }
}
