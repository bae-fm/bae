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

/**
 * The sections of the sources that show pictures, then the one line that names the sources bae cannot reach. [kept]
 * reads which of a section's pictures the library holds a copy of.
 */
@Composable
internal fun SourceSections(
    shown: BridgePersonSourcePictures,
    kept: @Composable (BridgePictureSection) -> List<Boolean>,
    onOpen: (BridgeFetchedSource, String) -> Unit,
) {
    shown.sections.forEach { section ->
        key(section.source) {
            SourcePictures(section, kept(section)) { onOpen(section.source, it) }
        }
    }
    if (shown.unreachable.isNotEmpty()) {
        val names = shown.unreachable.map { it.siteName() }.orLine()
        SourceNote(stringResource(R.string.person_pictures_unreachable, names))
    }
}

/** The addresses of the pictures a source's section shows, in its order. */
internal fun BridgePictureSection.addresses(): List<String> {
    val pictures = state as? BridgePictureSectionState.Pictures
    return pictures?.urls.orEmpty()
}

/**
 * One source's section as core hands it: its name and count, then its pictures with the Kept chip on those the
 * library holds a copy of ([kept], in the order of the pictures), or the words that say it needs a key.
 */
@Composable
internal fun SourcePictures(
    section: BridgePictureSection,
    kept: List<Boolean>,
    onOpen: (String) -> Unit,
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
                state.urls.forEachIndexed { index, address ->
                    PictureTile(
                        content = ImageContent.SourcePicture(address),
                        size = PICTURE_TILE,
                        chip = stringResource(R.string.person_pictures_kept).takeIf { kept.getOrNull(index) == true },
                        modifier = Modifier.opens { onOpen(address) },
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
