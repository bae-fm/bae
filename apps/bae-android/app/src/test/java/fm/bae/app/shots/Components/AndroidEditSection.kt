package fm.bae.app.shots

import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.library.AndroidEditSection
import org.junit.Test

class AndroidEditSectionShots : BaeBoardShot() {
    @Test
    fun androidComponentEditSectionSection() = component("android.component.edit-section.section") { AndroidEditSection("Linked to") }

    @Test
    fun androidComponentEditSectionLanguage() =
        component("android.component.edit-section.language") {
            InScreenColumn(ThemeSpace.section) { AndroidEditSection(listOf("English", "Svenska"), selected = 0, onSelect = {}) }
        }
}
