package fm.bae.app.ui.library

import android.net.Uri
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.data.ImageContent
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidDiscogsDataNotice
import fm.bae.app.ui.components.AndroidSearchSection
import fm.bae.app.ui.components.AndroidSpinner
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_people.BridgeAskingSources
import uniffi.bae_bridge_people.BridgeFetchedSource
import uniffi.bae_bridge_people.BridgePersonSourcePictures
import uniffi.bae_bridge_people.BridgePictureSection
import uniffi.bae_bridge_people.BridgePictureSectionState
import uniffi.bae_bridge_people.BridgeSourcePicture
import uniffi.bae_bridge_shared.bridgeDiscogsDataNotice
import uniffi.bae_bridge_shared.bridgeMusicbrainzBusyKey

/**
 * The sections of the sources that show pictures, then the one line with a spinner that names the sources still asked,
 * and the one line that names the sources bae cannot reach. [discogsDataNotice] gives the words of the notice that ends
 * the Discogs section. [onOpen] takes a picture's source and, for one from Discogs, the page its notice opens.
 */
@Composable
fun SourceSections(
    shown: BridgePersonSourcePictures,
    onOpen: (BridgeFetchedSource, BridgeSourcePicture, Uri?) -> Unit,
    discogsDataNotice: () -> String = ::bridgeDiscogsDataNotice,
) {
    shown.sections.forEach { section ->
        key(section.source) {
            SourcePictures(section, discogsDataNotice) { picture, discogsPage ->
                onOpen(section.source, picture, discogsPage)
            }
        }
    }
    shown.asking?.let { asking ->
        SourceNote(
            when (asking) {
                is BridgeAskingSources.Named -> {
                    stringResource(
                        R.string.person_pictures_fetching_from,
                        asking.sources.map { it.siteName() }.andLine(),
                    )
                }

                BridgeAskingSources.MusicBrainzBusy -> {
                    LocalContext.current.coreString(bridgeMusicbrainzBusyKey())
                }
            },
            fetching = true,
        )
    }
    shown.unreachable?.let { unreachable ->
        SourceNote(stringResource(R.string.person_pictures_unreachable, unreachable.map { it.siteName() }.orLine()))
    }
}

/**
 * One source's section as core hands it: its name and count, then its pictures with the Kept chip on those the
 * library holds a copy of, or the words that say it needs a key. A source still asked has no section: the fetching
 * line after the sections names it. Discogs' data notice ends the Discogs section.
 */
@Composable
internal fun SourcePictures(
    section: BridgePictureSection,
    discogsDataNotice: () -> String,
    onOpen: (BridgeSourcePicture, Uri?) -> Unit,
) {
    val name = section.source.siteName()
    when (val state = section.state) {
        is BridgePictureSectionState.Pictures -> {
            AndroidSearchSection(title = name, count = { state.count.toInt() })
            PictureGrid {
                state.pictures.forEach { picture ->
                    PictureTile(
                        content = ImageContent.SourcePicture(picture.url),
                        size = PICTURE_TILE,
                        badge = PictureBadge.KEPT.takeIf { picture.kept },
                        modifier = Modifier.opens { onOpen(picture, state.discogsPage) },
                    )
                }
            }
            state.discogsPage?.let { AndroidDiscogsDataNotice(words = discogsDataNotice(), page = it) }
        }

        BridgePictureSectionState.NeedsKey -> {
            SourceNote(stringResource(R.string.person_edit_source_needs_key))
        }
    }
}

/** The words that say why sources show no pictures, after a spinner while they are [fetching]. */
@Composable
private fun SourceNote(
    words: String,
    fetching: Boolean = false,
) {
    Row(
        modifier = Modifier.padding(ThemeSpace.edge).countsLayout("SourceNote"),
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.related),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (fetching) AndroidSpinner()
        Text(
            text = words,
            style = ThemeText.detail.style,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
    }
}
