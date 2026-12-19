package fm.bae.app.shots

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.library.AndroidEditSection
import fm.bae.app.ui.library.AndroidSourceField
import org.junit.Test

/** The component shots of `AndroidEditBody`, one for each row of its preview: the editor's column of fields. */
class AndroidEditBodyShots : BaeBoardShot() {
    @Test
    fun androidComponentEditBodyFields() =
        component("android.component.edit-body.fields") {
            Column(
                modifier = Modifier.width(412.dp).padding(horizontal = ThemeSpace.section).padding(top = ThemeSpace.group),
                verticalArrangement = Arrangement.spacedBy(ThemeSpace.section),
            ) {
                Field("Name", "Juno Vale", "Discogs")
                AndroidEditSection(languages = listOf("English", "Svenska"), selected = 0, onSelect = {})
                Field("Bio", "Juno Vale is a singer and pianist who writes slow, close songs for voice and piano.", "Wikipedia")
            }
        }
}

@Composable
private fun Field(
    label: String,
    value: String,
    source: String,
) = AndroidSourceField(label = label, value = value, source = source, expanded = false, onExpand = {}) {}
