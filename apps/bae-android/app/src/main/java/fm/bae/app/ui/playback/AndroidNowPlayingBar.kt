package fm.bae.app.ui.playback

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.playback.NowPlaying
import fm.bae.app.playback.artist
import fm.bae.app.playback.library
import fm.bae.app.playback.title
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeRadius
import fm.bae.app.ui.appearance.ThemeSize
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidDivider
import fm.bae.app.ui.components.AndroidErrorLine
import fm.bae.app.ui.components.AndroidIconButton
import fm.bae.app.ui.components.Artwork
import fm.bae.app.ui.components.ICON_BUTTON_BAR_BOX
import fm.bae.app.ui.components.IconTone
import fm.bae.app.ui.components.color
import fm.bae.app.ui.components.liftsSnackbar
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_playback.BridgeRepeatMode

/**
 * The bar itself: the track, or the failed read in its place, beside the
 * [transport], over the seek row ([progress]) and why a cast ended.
 */
@Composable
fun AndroidNowPlayingBar(
    track: NowPlaying?,
    failure: DisplayError?,
    onExpand: () -> Unit,
    transport: @Composable () -> Unit,
    progress: @Composable () -> Unit,
    modifier: Modifier = Modifier,
    castEnded: @Composable () -> Unit,
) {
    Surface(
        modifier = modifier.liftsSnackbar().countsLayout("AndroidNowPlayingBar"),
        color = MaterialTheme.colorScheme.surface,
        tonalElevation = 3.dp,
    ) {
        Box {
            Column(
                modifier =
                    Modifier
                        .fillMaxWidth()
                        .padding(horizontal = ThemeSpace.group, vertical = ThemeSpace.related),
            ) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    if (failure != null) {
                        AndroidErrorLine(message = failure.line, maxLines = 2, modifier = Modifier.weight(1f))
                    } else if (track != null) {
                        AndroidNowPlayingTrack(
                            track = track,
                            onExpand = onExpand,
                            modifier = Modifier.weight(1f),
                        )
                    }
                    transport()
                }
                progress()
                castEnded()
            }
            // A hairline along the top edge, drawn over the padding, so what scrolls above doesn't run
            // straight into the bar.
            AndroidDivider(color = BaeTheme.colors.hairline)
        }
    }
}

/** The playing track: its cover, title and artists, which open the full player as one TalkBack element. */
@Composable
fun AndroidNowPlayingTrack(
    track: NowPlaying,
    onExpand: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val context = LocalContext.current
    val title = track.display.title(context)
    // The bar names a track to TalkBack by its title and artists, and a track with no artist line by its title alone.
    val artist = track.display.artist(context)
    val nowPlayingDescription =
        if (artist == null) title else stringResource(R.string.now_playing_track_by_artist, title, artist)
    Row(
        modifier =
            modifier
                .clickable(role = Role.Button, onClick = onExpand)
                // One TalkBack element named for the track, instead of an
                // unnamed button and loose text.
                .semantics(mergeDescendants = true) { contentDescription = nowPlayingDescription }
                .countsLayout("AndroidNowPlayingTrack"),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Artwork(
            cover = track.display.library?.coverImage,
            cornerRadius = ThemeRadius.artwork,
            iconPadding = ThemeSpace.group,
            modifier = Modifier.size(ThemeSize.barArtwork),
        )
        Spacer(modifier = Modifier.width(ThemeSpace.group))
        Column(modifier = Modifier.weight(1f)) {
            Text(
                text = title,
                style = ThemeText.rowTitle.style,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f, fill = false),
            )
            if (artist != null) {
                Text(
                    text = artist,
                    style = ThemeText.detail.style,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
    }
}

/** The bar's controls: the [AndroidTransport], cast, the queue and repeat. */
@Composable
fun NowPlayingBarControls(
    isPlaying: Boolean,
    waitsOnStorage: Boolean,
    repeatMode: BridgeRepeatMode,
    onPrevious: () -> Unit,
    onPlayPause: () -> Unit,
    onNext: () -> Unit,
    castButton: @Composable () -> Unit,
    onOpenQueue: () -> Unit,
    onCycleRepeat: () -> Unit,
) {
    AndroidTransport(
        isPlaying = isPlaying,
        waitsOnStorage = waitsOnStorage,
        onPrevious = onPrevious,
        onPlayPause = onPlayPause,
        onNext = onNext,
    )
    castButton()
    AndroidIconButton(
        SymbolIcons.List,
        stringResource(R.string.queue),
        onClick = onOpenQueue,
        box = ICON_BUTTON_BAR_BOX,
    )
    AndroidIconButton(
        icon = if (repeatMode == BridgeRepeatMode.TRACK) SymbolIcons.RepeatOne else SymbolIcons.Repeat,
        contentDescription = stringResource(R.string.player_repeat),
        onClick = onCycleRepeat,
        tone = if (repeatMode == BridgeRepeatMode.OFF) IconTone.MUTED else IconTone.ACCENT,
        box = ICON_BUTTON_BAR_BOX,
    )
}
