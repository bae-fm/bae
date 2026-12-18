package fm.bae.app.shots

import androidx.compose.runtime.Composable
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.library.AndroidOtherNames
import org.junit.Test
import uniffi.bae_bridge_shared.BridgeOtherName

class AndroidOtherNamesShots : BaeBoardShot() {
    @Test
    fun androidComponentOtherNamesNoneYet() = component("android.component.other-names.none-yet") { Names() }

    @Test
    fun androidComponentOtherNamesTwoNames() = component("android.component.other-names.two-names") { Names("M. Quill", "Mara Q.") }

    @Test
    fun androidComponentOtherNamesTyped() = component("android.component.other-names.typed") { Names("M. Quill", adding = "Mara Q.") }
}

@Composable
private fun Names(
    vararg names: String,
    adding: String = "",
) {
    InScreenColumn(ThemeSpace.section) {
        AndroidOtherNames(
            names.map { BridgeOtherName(it, it) },
            onRename = { _, _ -> },
            onRemove = {},
            adding = adding,
            onAddingChange = {},
            onAdd = {},
        )
    }
}
