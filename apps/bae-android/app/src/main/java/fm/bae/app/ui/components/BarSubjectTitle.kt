package fm.bae.app.ui.components

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.invisibleToUser
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import fm.bae.app.data.ImageContent
import fm.bae.app.ui.appearance.ThemeRadius
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_playlists.BridgePlaylistCover
import uniffi.bae_bridge_playlists.BridgePlaylistSummary
import uniffi.bae_bridge_shared.BridgeImageRef

/** The tag the bar's title carries, which tests find it by. */
const val BAR_SUBJECT_TAG = "BarSubjectTitle"

/** The side of the small picture the bar shows once the header scrolls under it. */
private val BAR_PICTURE = 28.dp

/** The picture a page's bar draws for its subject, in the shape the page's header draws it. */
sealed interface BarPicture {
    /** A person's round picture, an empty round tile for a person with none. */
    data class Round(
        val picture: BridgeImageRef?,
    ) : BarPicture

    /** An album's or a work's cover, a rounded square. */
    data class Cover(
        val cover: BridgeImageRef?,
    ) : BarPicture

    /** The cover a catalog serves at [url], of an album the library lacks; the plain tile while there is none. */
    data class CatalogCover(
        val url: String?,
    ) : BarPicture

    /** A playlist's picture: its one cover or the four covers as a square. */
    data class Playlist(
        val cover: BridgePlaylistCover,
    ) : BarPicture
}

/** What a page shows in its bar as its header scrolls under it: the subject's [name] and its [picture], if any. */
data class BarSubject(
    val name: String,
    val picture: BarPicture?,
)

/** What a playlist's page shows in its bar: its name and its picture, or its name alone where it has no cover. */
fun BridgePlaylistSummary.barSubject(): BarSubject =
    BarSubject(
        name = card.name,
        picture =
            when (val shown = card.cover) {
                is BridgePlaylistCover.Single -> if (shown.cover == null) null else BarPicture.Playlist(shown)
                is BridgePlaylistCover.Grid -> BarPicture.Playlist(shown)
            },
    )

/** The bar's title for the [subject] the state names, nothing while it names none. Only this reads the state. */
@Composable
internal fun BarSubjectSlot(
    subject: State<BarSubject?>,
    listState: LazyListState,
) {
    subject.value?.let { BarSubjectTitle(it, rememberHeaderGone(listState)) }
}

/**
 * The subject's small picture and name in the bar, at a strength in step with how much of the header is gone: none
 * while the header shows whole, full once the header's picture and name are wholly gone. A subject with no picture
 * shows its name alone.
 */
@OptIn(ExperimentalComposeUiApi::class)
@Composable
fun BarSubjectTitle(
    subject: BarSubject,
    strength: State<Float>,
) {
    // The picture and the name are in the screen only once the header starts to go: the page's own header shows them
    // until then. Reading the strength here recomposes the title only where it passes zero.
    val started by remember(strength) { derivedStateOf { strength.value > 0f } }
    Row(
        modifier =
            Modifier
                .graphicsLayer { alpha = strength.value }
                .testTag(BAR_SUBJECT_TAG)
                // A screen reader reads the title while it shows, as on iOS.
                .semantics { if (strength.value <= 0f) invisibleToUser() }
                .countsLayout("BarSubjectTitle"),
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.group),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (started) {
            when (val picture = subject.picture) {
                is BarPicture.Round -> {
                    PersonPicture(picture = picture.picture, size = BAR_PICTURE, modifier = Modifier.size(BAR_PICTURE))
                }

                is BarPicture.Cover -> {
                    Artwork(
                        cover = picture.cover,
                        cornerRadius = ThemeRadius.artwork,
                        iconPadding = BAR_PICTURE / 4,
                        modifier = Modifier.size(BAR_PICTURE),
                    )
                }

                is BarPicture.CatalogCover -> {
                    ImageSlot(
                        content = picture.url?.let(ImageContent::CatalogCover),
                        cornerRadius = ThemeRadius.artwork,
                        iconPadding = BAR_PICTURE / 4,
                        modifier = Modifier.size(BAR_PICTURE),
                    )
                }

                is BarPicture.Playlist -> {
                    PlaylistPicture(
                        cover = picture.cover,
                        cornerRadius = ThemeRadius.artwork,
                        modifier = Modifier.size(BAR_PICTURE),
                    )
                }

                null -> {}
            }
            Text(
                text = subject.name,
                style = ThemeText.androidBarTitle.style,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}

/** How much of the page's header, its first item, has scrolled out of view: 0 whole, 1 wholly gone. */
@Composable
internal fun rememberHeaderGone(listState: LazyListState): State<Float> =
    remember(listState) {
        derivedStateOf {
            val header = listState.layoutInfo.visibleItemsInfo.firstOrNull()
            when {
                listState.firstVisibleItemIndex > 0 -> 1f
                header == null || header.size <= 0 -> 0f
                else -> (listState.firstVisibleItemScrollOffset.toFloat() / header.size).coerceIn(0f, 1f)
            }
        }
    }
