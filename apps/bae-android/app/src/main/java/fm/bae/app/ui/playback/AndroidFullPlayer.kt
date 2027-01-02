package fm.bae.app.ui.playback

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fm.bae.app.BaeLogger
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.data.receiverWithoutVolume
import fm.bae.app.performBridgeAction
import fm.bae.app.playback.artist
import fm.bae.app.playback.library
import fm.bae.app.playback.title
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.RowsFollowed
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeRadius
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidIconButton
import fm.bae.app.ui.components.AndroidMoreMenu
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidSheet
import fm.bae.app.ui.components.Artwork
import fm.bae.app.ui.components.IconTone
import fm.bae.app.ui.components.TrackMenuActions
import fm.bae.app.ui.components.TrackMenuItems
import fm.bae.app.ui.rememberScreenScope
import fm.bae.app.ui.tracks.nowPlayingMenu
import fm.bae.app.ui.tracks.rememberTrackActions
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.launch
import uniffi.bae_bridge_playback.BridgeRepeatMode

private val logger = BaeLogger("bae.AndroidFullPlayerContainer")

/**
 * Full-screen player in a sheet opened from [AndroidNowPlayingBarContainer], with
 * the upcoming queue below it in the same scroll.
 */
@Composable
fun AndroidFullPlayerContainer(
    session: OpenLibrary,
    onDismiss: () -> Unit,
) {
    val player = session.playback
    val nowPlaying by player.nowPlaying.collectAsState()
    val valuesFailure by player.readFailures.values.collectAsState()
    val track = nowPlaying ?: return

    val listState = rememberLazyListState()
    val queue = rememberReorderableQueue(session, listState)
    // A page a menu item opens is under this sheet, so the sheet closes as the page opens.
    val trackActions = rememberTrackActions(session, afterOpening = onDismiss)
    // Pad past the navigation bar so the last queue row clears it.
    val bottomInset = WindowInsets.navigationBars.asPaddingValues().calculateBottomPadding()
    AndroidSheet(onDismiss = onDismiss, paneTitle = null) { closeSheet ->
        // The player is the one item above the queue, where the queue's own sheet has its now playing item.
        val sheet = QueueSheet(session, queue, trackActions, onSkipped = null)
        val aboveUpcoming: LazyListScope.() -> Boolean = {
            itemsAboveUpcoming(sheet, hasNowPlaying = true) {
                item(key = "player") {
                    ExpandedPlayer(
                        session = session,
                        track = track,
                        menu = trackActions.nowPlayingMenu(track),
                        failure = valuesFailure,
                        onCollapse = closeSheet,
                    )
                }
            }
        }
        val followed = remember { RowsFollowed() }
        FollowUpcomingRows(session, queue, listState, followed, aboveUpcoming)
        LazyColumn(
            state = listState,
            modifier = Modifier.fillMaxWidth().then(followed.modifier).countsLayout("AndroidFullPlayerContainer"),
            // The sheet's own inset, as a sheet body gives it, so the player and the queue rows under
            // it start where the design draws them.
            contentPadding =
                PaddingValues(
                    start = ThemeSpace.related,
                    end = ThemeSpace.related,
                    bottom = bottomInset + ThemeSpace.edge,
                ),
        ) {
            // The player shows the current track, so the queue lists only what
            // is next; tapping a row skips without closing the sheet.
            queueContent(sheet, aboveUpcoming)
        }
    }
}

/** The player wired to [session]. */
@androidx.annotation.OptIn(androidx.media3.common.util.UnstableApi::class)
@Composable
private fun ExpandedPlayer(
    session: OpenLibrary,
    track: fm.bae.app.playback.NowPlaying,
    menu: TrackMenuActions?,
    failure: DisplayError?,
    onCollapse: () -> Unit,
) {
    val player = session.playback
    AndroidFullPlayer(
        track = track,
        menu = menu,
        failure = failure,
        onCollapse = onCollapse,
        seek = { ExpandedSeekSection(session = session, player = player) },
        transport = { ExpandedTransport(player) },
        secondaryControls = { ExpandedRepeat(session) },
        volumeRow = { ExpandedVolume(session) },
        modifier = Modifier.countsLayout("ExpandedPlayer"),
    )
}

/** The transport, which reads whether the player plays and waits on storage where it draws them. */
@androidx.annotation.OptIn(androidx.media3.common.util.UnstableApi::class)
@Composable
private fun ExpandedTransport(player: fm.bae.app.playback.BaeCorePlayer) {
    val isPlaying by player.isPlayingOrLoading.collectAsState()
    val waitsOnStorage by player.waitsOnStorage.collectAsState()
    AndroidTransport(
        isPlaying = isPlaying,
        waitsOnStorage = waitsOnStorage,
        onPrevious = { player.seekToPreviousMediaItem() },
        onPlayPause = { player.togglePlayPause() },
        onNext = { player.seekToNextMediaItem() },
        full = true,
    )
}

/** The repeat button, which reads the repeat mode where it draws it. */
@Composable
private fun ExpandedRepeat(session: OpenLibrary) {
    val repeatMode by session.playback.repeatMode.collectAsState()
    ExpandedSecondaryControls(
        repeatMode = repeatMode,
        onCycleRepeat = { cycleRepeatMode(session, repeatMode) },
    )
}

/** The volume row, which reads the volume, the mute and the cast status where it draws them. */
@Composable
private fun ExpandedVolume(session: OpenLibrary) {
    val volume by session.playback.volume.collectAsState()
    val isMuted by session.playback.isMuted.collectAsState()
    val castStatus by session.castStore.status.collectAsState()
    AndroidVolumeRow(
        volume = volume,
        isMuted = isMuted,
        onSetMuted = { muted ->
            session.messages.perform("setMuted") { session.appHandle.playbackArea.setMuted(muted) }
        },
        onDragVolume = { session.appHandle.playbackArea.setVolumeLive(it) },
        onCancelDrag = { session.appHandle.playbackArea.cancelVolumeDrag() },
        onSetVolume = { level ->
            session.messages.performAndWait("setVolume") { session.appHandle.playbackArea.setVolume(level) }
        },
        receiverWithoutVolume = receiverWithoutVolume(castStatus),
    )
}

/**
 * The player: Collapse and the track's [menu] (More; none while the library no longer holds the track), the track's
 * cover and names over the [seek] row, the [transport], the [secondaryControls] and the [volumeRow]. A failed read of
 * playback shows in place of the track, which is no longer known to be current.
 */
@Composable
fun AndroidFullPlayer(
    track: fm.bae.app.playback.NowPlaying,
    menu: TrackMenuActions?,
    failure: DisplayError?,
    onCollapse: () -> Unit,
    seek: @Composable () -> Unit,
    transport: @Composable () -> Unit,
    secondaryControls: @Composable () -> Unit,
    modifier: Modifier = Modifier,
    volumeRow: @Composable () -> Unit,
) {
    Column(
        modifier =
            modifier
                .fillMaxWidth()
                .padding(
                    horizontal = ThemeSpace.section,
                    vertical = ThemeSpace.related,
                ).countsLayout("AndroidFullPlayer"),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            // Pulled left so the glyph, not the button, sits at the cover's edge.
            AndroidIconButton(
                SymbolIcons.ExpandMore,
                stringResource(R.string.collapse),
                onClick = onCollapse,
                modifier = Modifier.offset(x = -ThemeSpace.group),
            )
            // Pulled right likewise.
            menu?.let {
                AndroidMoreMenu(modifier = Modifier.offset(x = ThemeSpace.group)) { close ->
                    TrackMenuItems(it, close)
                }
            }
        }

        Spacer(modifier = Modifier.height(ThemeSpace.related))

        if (failure != null) {
            AndroidNotice(failure)
        } else {
            Artwork(
                cover = track.display.library?.coverImage,
                cornerRadius = ThemeRadius.cover,
                iconPadding = 64.dp,
                modifier = Modifier.fillMaxWidth().aspectRatio(1f),
            )

            Spacer(modifier = Modifier.height(ThemeSpace.section))

            val context = LocalContext.current
            ExpandedTrackInfo(title = track.display.title(context), artist = track.display.artist(context))
        }

        Spacer(modifier = Modifier.height(ThemeSpace.section))

        seek()

        Spacer(modifier = Modifier.height(ThemeSpace.edge))

        transport()

        Spacer(modifier = Modifier.height(ThemeSpace.edge))

        secondaryControls()

        Spacer(modifier = Modifier.height(ThemeSpace.related))

        volumeRow()
    }
}

@Composable
private fun ExpandedTrackInfo(
    title: String,
    /** Null for a track the library no longer holds. */
    artist: String?,
) {
    Row(verticalAlignment = Alignment.CenterVertically) {
        Text(
            text = title,
            style = ThemeText.hero.style,
            maxLines = 1,
            modifier = Modifier.weight(1f, fill = false),
        )
    }
    if (artist != null) {
        Text(
            text = artist,
            style = ThemeText.heading.style,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            maxLines = 1,
        )
    }
}

/** The seek bar; a failed toggle of its time label shows under it, since this sheet covers the snackbar. */
@androidx.annotation.OptIn(androidx.media3.common.util.UnstableApi::class)
@Composable
private fun ExpandedSeekSection(
    session: OpenLibrary,
    player: fm.bae.app.playback.BaeCorePlayer,
) {
    val scope = rememberScreenScope()
    var failure by remember { mutableStateOf<DisplayError?>(null) }
    AndroidSeekBarContainer(
        session = session,
        player = player,
        modifier = Modifier.fillMaxWidth(),
        look = SeekLineLook.LARGE,
        perform = { operation, action ->
            failure = null
            scope.launch {
                performBridgeAction(logger, operation, session.errors, { failure = it }, action)
            }
        },
    )
    failure?.let { AndroidNotice(it) }
}

@Composable
fun ExpandedSecondaryControls(
    repeatMode: BridgeRepeatMode,
    onCycleRepeat: () -> Unit,
) {
    Row(
        modifier = Modifier.fillMaxWidth().countsLayout("ExpandedSecondaryControls"),
        horizontalArrangement = Arrangement.Center,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        AndroidIconButton(
            icon = if (repeatMode == BridgeRepeatMode.TRACK) SymbolIcons.RepeatOne else SymbolIcons.Repeat,
            contentDescription = stringResource(R.string.repeat_mode),
            onClick = onCycleRepeat,
            tone = if (repeatMode == BridgeRepeatMode.OFF) IconTone.MUTED else IconTone.ACCENT,
        )
    }
}
