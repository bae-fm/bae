package fm.bae.app.shots

import android.net.Uri
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import fm.bae.app.data.LiveValue
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidDiscogsDataNotice
import fm.bae.app.ui.components.AndroidMenuItemStyle
import fm.bae.app.ui.library.AndroidSourceField
import fm.bae.app.ui.library.EditField
import fm.bae.app.ui.library.SOURCE_MENU_ELEVATION
import fm.bae.app.ui.library.SOURCE_MENU_PADDING
import fm.bae.app.ui.library.SOURCE_MENU_SHAPE
import fm.bae.app.ui.library.SourcesShown
import fm.bae.app.ui.library.TextMenuItems
import org.junit.Test
import uniffi.bae_bridge_people.BridgeLinkedSourceMenus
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
    fun androidComponentSourceFieldDiscogsNotice() =
        component("android.component.source-field.discogs-notice") {
            InScreenColumn(ThemeSpace.section) {
                Column {
                    AndroidSourceField("Name", "Juno Vale", "Discogs", expanded = false, onExpand = {}) {}
                    AndroidDiscogsDataNotice(
                        words = shotWording.discogsDataNotice(),
                        page = Uri.parse("https://example.test/discogs/284731"),
                        inset = 0.dp,
                    )
                }
            }
        }

    @Test
    fun androidComponentSourceFieldBio() = component("android.component.source-field.bio") { Field("Bio", BIO, "Wikipedia") }

    @Test
    fun androidComponentSourceFieldAskingEachSource() =
        component("android.component.source-field.asking-each-source", enterMillis = SPINNER_ARC_MILLIS) {
            OpenBioMenu(220.dp, linked(askingMenu(musicBrainzBusy = false)))
        }

    @Test
    fun androidComponentSourceFieldAskingWhileMusicbrainzIsBusy() =
        component("android.component.source-field.asking-while-musicbrainz-is-busy", enterMillis = SPINNER_ARC_MILLIS) {
            OpenBioMenu(260.dp, linked(askingMenu(musicBrainzBusy = true)))
        }

    @Test
    fun androidComponentSourceFieldEachSourceAnswered() =
        component("android.component.source-field.each-source-answered") {
            OpenBioMenu(
                280.dp,
                linked(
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
                        musicbrainzBusy = false,
                        discogsPage = Uri.parse("https://example.test/discogs/284731"),
                    ),
                ),
            )
        }

    @Test
    fun androidComponentSourceFieldOffline() =
        component("android.component.source-field.offline") {
            OpenBioMenu(
                150.dp,
                linked(
                    BridgeTextMenu(
                        emptyList(),
                        listOf(BridgePersonSource.WIKIPEDIA, BridgePersonSource.DISCOGS),
                        musicbrainzBusy = false,
                        discogsPage = null,
                    ),
                ),
            )
        }

    @Test
    fun androidComponentSourceFieldNoLinkedRecord() =
        component("android.component.source-field.no-linked-record") {
            // A person who links no record has no source to name.
            OpenBioMenu(110.dp, BridgePersonSourceMenus.NoLinkedRecord, source = null)
        }
}

/** The menus of a person who links a record, whose bio's menu is [bio]. */
private fun linked(bio: BridgeTextMenu) =
    BridgePersonSourceMenus.Linked(
        BridgeLinkedSourceMenus(
            BridgeTextMenu(emptyList(), null, musicbrainzBusy = false, discogsPage = null),
            bio,
            BridgeLinksMenu(emptyList(), null, musicbrainzBusy = false, discogsPage = null),
        ),
    )

/** The bio's menu while both sources ask. */
private fun askingMenu(musicBrainzBusy: Boolean) =
    BridgeTextMenu(
        listOf(
            BridgeTextMenuRow(BridgePersonSource.WIKIPEDIA, BridgeTextRowState.Asking),
            BridgeTextMenuRow(BridgePersonSource.DISCOGS, BridgeTextRowState.Asking),
        ),
        null,
        musicbrainzBusy = musicBrainzBusy,
        discogsPage = null,
    )

/** Where the board hangs a field's menu under the field's top. */
private val MENU_TOP = 24.dp

private const val BIO = "Juno Vale is a singer and pianist who writes slow, close songs for voice and piano."

@Composable
private fun Field(
    label: String,
    value: String,
    source: String,
) {
    InScreenColumn(ThemeSpace.section) { AndroidSourceField(label, value, source, expanded = false, onExpand = {}) {} }
}

/** The render harness omits popup windows, so the shot places the real menu rows beside the field. */
@Composable
private fun OpenBioMenu(
    height: Dp,
    menus: BridgePersonSourceMenus,
    source: String? = "Wikipedia",
) {
    InScreenColumn(ThemeSpace.section) {
        Box(modifier = Modifier.height(height)) {
            AndroidSourceField("Bio", BIO, source, expanded = false, onExpand = {}) {}
            OpenMenu(
                top = MENU_TOP,
                shape = SOURCE_MENU_SHAPE,
                shadowElevation = SOURCE_MENU_ELEVATION,
                verticalPadding = SOURCE_MENU_PADDING,
            ) {
                AndroidMenuItemStyle {
                    TextMenuItems(
                        SourcesShown({ LiveValue.Current(menus) }, shotWording.discogsDataNotice) {},
                        EditField.BIO,
                        { it.bio },
                        BridgePersonSource.WIKIPEDIA,
                    ) { _, _ -> }
                }
            }
        }
    }
}
