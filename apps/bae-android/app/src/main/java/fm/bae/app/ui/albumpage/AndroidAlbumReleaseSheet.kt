package fm.bae.app.ui.albumpage

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.text
import fm.bae.app.ui.components.AndroidMenuItem
import fm.bae.app.ui.components.AndroidMenuItemStyle
import fm.bae.app.ui.components.AndroidSheet
import fm.bae.app.ui.components.AndroidSheetHeading
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_albums.BridgeAlbumReleaseChoices

/** The sheet that picks which of the album's releases the page shows: tapping one picks it and closes the sheet. */
@Composable
internal fun AndroidAlbumReleaseSheet(
    choices: BridgeAlbumReleaseChoices,
    onSelect: (String) -> Unit,
    onDismiss: () -> Unit,
) {
    AndroidSheet(
        onDismiss = onDismiss,
        heading = releaseSheetHeading(),
        modifier = Modifier.countsLayout("AndroidAlbumReleaseSheet"),
    ) {
        ReleaseSheetChoices(choices, onSelect = {
            onSelect(it)
            onDismiss()
        })
    }
}

/** The release sheet's title. */
@Composable
fun releaseSheetHeading(): AndroidSheetHeading = AndroidSheetHeading(stringResource(R.string.release_picker_label))

/**
 * What the release sheet holds under its title: the album's releases, the shown one checked. A shot draws it in a
 * sheet's place, because the sheet opens a window.
 */
@Composable
fun ReleaseSheetChoices(
    choices: BridgeAlbumReleaseChoices,
    onSelect: (String) -> Unit,
) {
    val context = LocalContext.current
    Column(modifier = Modifier.verticalScroll(rememberScrollState()).countsLayout("ReleaseSheetChoices")) {
        AndroidMenuItemStyle {
            choices.releases.forEachIndexed { index, release ->
                AndroidMenuItem(
                    label = release.name.text(context),
                    selected = false,
                    check = index == choices.shownReleaseIndex.toInt(),
                    onClick = { onSelect(release.id) },
                )
            }
        }
    }
}
