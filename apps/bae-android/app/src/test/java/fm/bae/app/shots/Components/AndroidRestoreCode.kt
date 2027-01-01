package fm.bae.app.shots

import androidx.compose.runtime.Composable
import fm.bae.app.data.LibraryHome
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.settings.AndroidRestoreCode
import fm.bae.app.ui.settings.RestoreCodeState
import org.junit.Test

/** The component shots of `AndroidRestoreCode`, one for each row of its preview. */
class AndroidRestoreCodeShots : BaeBoardShot() {
    @Test
    fun androidComponentRestoreCodeHidden() =
        component("android.component.restore-code.hidden") { RestoreCode(RestoreCodeState.Masked(RESTORE_CODE), s3 = false) }

    @Test
    fun androidComponentRestoreCodeShown() =
        component("android.component.restore-code.shown") {
            RestoreCode(RestoreCodeState.Shown(SHOWN_RESTORE_CODE), s3 = false)
        }

    @Test
    fun androidComponentRestoreCodeS3() =
        component("android.component.restore-code.s3") { RestoreCode(RestoreCodeState.Masked(RESTORE_CODE), s3 = true) }

    @Test
    fun androidComponentRestoreCodeKeptOnAComputer() =
        component("android.component.restore-code.kept-on-a-computer") {
            RestoreCode(RestoreCodeState.Masked(RESTORE_CODE), s3 = false, home = KeptLibrary.home)
        }
}

@Composable
private fun RestoreCode(
    state: RestoreCodeState,
    s3: Boolean,
    home: LibraryHome = LibraryHome.Cloud,
) = InsideScreenEdges(top = ThemeSpace.related) {
    AndroidRestoreCode(home = home, needsS3Key = s3, state = state, onShow = {}, onHide = {}, onPrint = {})
}
