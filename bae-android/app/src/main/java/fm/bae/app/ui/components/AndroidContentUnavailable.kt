package fm.bae.app.ui.components

import androidx.compose.foundation.layout.Column
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.work.countsLayout

/** The line an empty screen or list says, with its [actions] under it when it has any. The caller centres it. */
@Composable
internal fun AndroidContentUnavailable(
    message: String,
    modifier: Modifier = Modifier,
    actions: (@Composable () -> Unit)? = null,
) {
    Column(
        modifier = modifier.countsLayout("AndroidContentUnavailable"),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Text(
            text = message,
            style = ThemeText.body.style,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
        actions?.invoke()
    }
}
