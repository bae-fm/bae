package fm.bae.app.ui.library

import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.data.ImageContent
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidSpinner
import uniffi.bae_bridge.BridgeFetchedSource
import uniffi.bae_bridge.BridgePersonSourcePictures
import uniffi.bae_bridge.BridgePictureSection
import uniffi.bae_bridge.BridgePictureSectionState
import uniffi.bae_bridge.BridgeSourcePicture

/** The sections of the sources that show pictures, then the one line that names the sources bae cannot reach. */
@Composable
internal fun SourceSections(
    shown: BridgePersonSourcePictures,
    onOpen: (BridgeFetchedSource, BridgeSourcePicture) -> Unit,
) {
    shown.sections.forEach { section ->
        key(section.source) {
            SourcePictures(section) { onOpen(section.source, it) }
        }
    }
    shown.unreachable?.let { unreachable ->
        SourceNote(stringResource(R.string.person_pictures_unreachable, unreachable.map { it.siteName() }.orLine()))
    }
}

/** Whether the library holds a copy of the picture [viewed] opened, as the live sections say. */
internal fun BridgePersonSourcePictures.isKept(viewed: ViewedPicture.Source): Boolean =
    sections
        .firstOrNull { it.source == viewed.source }
        ?.let { it.state as? BridgePictureSectionState.Pictures }
        ?.pictures
        ?.firstOrNull { it.url == viewed.address }
        ?.kept == true

/**
 * One source's section as core hands it: its name and count, then its pictures with the Kept chip on those the
 * library holds a copy of, or the words that say it needs a key.
 */
@Composable
internal fun SourcePictures(
    section: BridgePictureSection,
    onOpen: (BridgeSourcePicture) -> Unit,
) {
    val name = section.source.siteName()
    when (val state = section.state) {
        BridgePictureSectionState.Asking -> {
            AndroidSearchSection(title = name)
            AndroidSpinner(
                text = stringResource(R.string.person_pictures_fetching),
                modifier = Modifier.padding(horizontal = ThemeSpace.edge),
            )
        }

        is BridgePictureSectionState.Pictures -> {
            AndroidSearchSection(title = name, count = state.count.toInt())
            PictureGrid {
                state.pictures.forEach { picture ->
                    PictureTile(
                        content = ImageContent.SourcePicture(picture.url),
                        size = PICTURE_TILE,
                        chip = stringResource(R.string.person_pictures_kept).takeIf { picture.kept },
                        modifier = Modifier.opens { onOpen(picture) },
                    )
                }
            }
        }

        BridgePictureSectionState.NeedsKey -> {
            SourceNote(stringResource(R.string.person_edit_source_needs_key))
        }
    }
}

/** The words that say why a source shows no pictures. */
@Composable
private fun SourceNote(words: String) {
    Text(
        text = words,
        style = ThemeText.body.style,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
        modifier = Modifier.padding(horizontal = ThemeSpace.edge),
    )
}
