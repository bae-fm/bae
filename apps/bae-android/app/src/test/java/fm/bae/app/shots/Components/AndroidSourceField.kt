package fm.bae.app.shots

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import fm.bae.app.data.LiveValue
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidMenuItemStyle
import fm.bae.app.ui.components.androidMenuColor
import fm.bae.app.ui.library.AndroidSourceField
import fm.bae.app.ui.library.EditField
import fm.bae.app.ui.library.SOURCE_MENU_ELEVATION
import fm.bae.app.ui.library.SOURCE_MENU_PADDING
import fm.bae.app.ui.library.SOURCE_MENU_SHAPE
import fm.bae.app.ui.library.SourcesShown
import fm.bae.app.ui.library.TextMenuItems
import org.junit.Test
import uniffi.bae_bridge_people.BridgeLinksMenu
import uniffi.bae_bridge_people.BridgePersonSource
import uniffi.bae_bridge_people.BridgePersonSourceMenus
import uniffi.bae_bridge_people.BridgeTextMenu
import uniffi.bae_bridge_people.BridgeTextMenuRow
import uniffi.bae_bridge_people.BridgeTextRowState

class AndroidSourceFieldShots : BaeBoardShot() {
    @Test
    fun androidComponentSourceFieldName() =
        component("android.component.source-field.name") {
            Field("Name", "Juno Vale", "Discogs")
        }

    @Test
    fun androidComponentSourceFieldBio() = component("android.component.source-field.bio") { Field("Bio", BIO, "Wikipedia") }

    @Test
    fun androidComponentSourceFieldAskingEachSource() =
        component("android.component.source-field.asking-each-source") {
            OpenBioMenu(
                220.dp,
                BridgeTextMenu(
                    listOf(
                        BridgeTextMenuRow(BridgePersonSource.WIKIPEDIA, BridgeTextRowState.Asking),
                        BridgeTextMenuRow(BridgePersonSource.DISCOGS, BridgeTextRowState.Asking),
                    ),
                    null,
                ),
            )
        }

    @Test
    fun androidComponentSourceFieldEachSourceAnswered() =
        component("android.component.source-field.each-source-answered") {
            OpenBioMenu(
                280.dp,
                BridgeTextMenu(
                    listOf(
                        BridgeTextMenuRow(
                            BridgePersonSource.WIKIPEDIA,
                            BridgeTextRowState.Gives("Juno Vale is a singer and pianist from Bergen."),
                        ),
                        BridgeTextMenuRow(BridgePersonSource.DISCOGS, BridgeTextRowState.Gives("Singer and pianist from Bergen.")),
                        BridgeTextMenuRow(BridgePersonSource.MUSIC_BRAINZ, BridgeTextRowState.Nothing),
                    ),
                    null,
                ),
            )
        }

    @Test
    fun androidComponentSourceFieldOffline() =
        component("android.component.source-field.offline") {
            OpenBioMenu(150.dp, BridgeTextMenu(emptyList(), listOf(BridgePersonSource.WIKIPEDIA, BridgePersonSource.DISCOGS)))
        }
}

private const val BIO = "Juno Vale is a singer and pianist who writes slow, close songs for voice and piano."

@Composable
private fun Field(
    label: String,
    value: String,
    source: String,
) {
    InsideScreenEdges { AndroidSourceField(label, value, source, expanded = false, onExpand = {}) {} }
}

/** The render harness omits popup windows, so the shot places the real menu rows beside the field. */
@Composable
private fun OpenBioMenu(
    height: Dp,
    bio: BridgeTextMenu,
) {
    val data = BridgePersonSourceMenus(BridgeTextMenu(emptyList(), null), bio, BridgeLinksMenu(emptyList(), null))
    Box(modifier = Modifier.height(height)) {
        Field("Bio", BIO, "Wikipedia")
        Surface(
            modifier = Modifier.align(Alignment.TopEnd).padding(top = 22.dp, end = ThemeSpace.edge),
            shape = SOURCE_MENU_SHAPE,
            color = androidMenuColor(),
            shadowElevation = SOURCE_MENU_ELEVATION,
        ) {
            Column(modifier = Modifier.padding(vertical = SOURCE_MENU_PADDING)) {
                AndroidMenuItemStyle {
                    TextMenuItems(
                        SourcesShown({ LiveValue.Current(data) }) {},
                        EditField.BIO,
                        { it.bio },
                        BridgePersonSource.WIKIPEDIA,
                    ) { _, _ -> }
                }
            }
        }
    }
}
