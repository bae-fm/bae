package fm.bae.app.ui.components

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import fm.bae.app.somethingWentWrong
import fm.bae.app.ui.work.countsLayout

/** "Something went wrong." where a broken guarantee left nothing to show: the bug is already reported. */
@Composable
fun SomethingWentWrongNotice() {
    AndroidNotice(
        LocalContext.current.somethingWentWrong(),
        modifier = Modifier.countsLayout("SomethingWentWrongNotice"),
    )
}
