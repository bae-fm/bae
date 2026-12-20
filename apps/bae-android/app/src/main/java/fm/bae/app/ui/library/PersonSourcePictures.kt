package fm.bae.app.ui.library

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.data.ImageContent
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidSearchSection
import fm.bae.app.ui.components.AndroidSpinner
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_people.BridgeFetchedSource
import uniffi.bae_bridge_people.BridgePersonSourcePictures
import uniffi.bae_bridge_people.BridgePictureSection
import uniffi.bae_bridge_people.BridgePictureSectionState
import uniffi.bae_bridge_people.BridgeSourcePicture

/**
 * The sections of the sources that show pictures, then the one line with a spinner that names the sources still asked,
 * and the one line that names the sources bae cannot reach.
 */
@Composable
fun SourceSections(
    shown: BridgePersonSourcePictures,
    onOpen: (BridgeFetchedSource, BridgeSourcePicture) -> Unit,
) {
    shown.sections.forEach { section ->
        key(section.source) {
            SourcePictures(section) { onOpen(section.source, it) }
        }
    }
    shown.asking?.let { asking ->
        FetchingNote(stringResource(R.string.person_pictures_fetching_from, asking.map { it.siteName() }.andLine()))
    }
    shown.unreachable?.let { unreachable ->
        SourceNote(stringResource(R.string.person_pictures_unreachable, unreachable.map { it.siteName() }.orLine()))
    }
}

/**
 * One source's section as core hands it: its name and count, then its pictures with the Kept chip on those the
 * library holds a copy of, or the words that say it needs a key. A source still asked has no section: the fetching
 * line after the sections names it.
 */
@Composable
internal fun SourcePictures(
    section: BridgePictureSection,
    onOpen: (BridgeSourcePicture) -> Unit,
) {
    val name = section.source.siteName()
    when (val state = section.state) {
        BridgePictureSectionState.Asking -> {}

        is BridgePictureSectionState.Pictures -> {
            AndroidSearchSection(title = name, count = { state.count.toInt() })
            PictureGrid {
                state.pictures.forEach { picture ->
                    PictureTile(
                        content = ImageContent.SourcePicture(picture.url),
                        size = PICTURE_TILE,
                        badge = PictureBadge.KEPT.takeIf { picture.kept },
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

/** The spinner and the words that name the sources still asked for their pictures. */
@Composable
private fun FetchingNote(words: String) {
    Row(
        modifier = Modifier.padding(ThemeSpace.edge).countsLayout("FetchingNote"),
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.related),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        AndroidSpinner()
        Text(
            text = words,
            style = ThemeText.detail.style,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
    }
}

/** The words that say why a source shows no pictures. */
@Composable
private fun SourceNote(words: String) {
    Text(
        text = words,
        style = ThemeText.detail.style,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
        modifier = Modifier.padding(ThemeSpace.edge).countsLayout("SourceNote"),
    )
}
