package fm.bae.app.ui.albumdetail

import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import fm.bae.app.heartersText
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.components.PageDeletion
import fm.bae.app.ui.rememberScreenScope
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import uniffi.bae_bridge_albums.BridgeAlbumRating
import uniffi.bae_bridge_albums.BridgeRelease
import uniffi.bae_bridge_albums.BridgeReleaseStorageBand
import uniffi.bae_bridge_settings.BridgeRatingTarget
import uniffi.bae_bridge_shared.BridgeAlbum
import uniffi.bae_bridge_shared.BridgeReleaseStorageAction

/**
 * The heart the person chose for an album, which the page keeps showing until the write returns.
 * A choice made while a write runs is ignored.
 */
internal class AlbumHeartChoice(
    private val session: OpenLibrary,
    private val albumId: String,
    private val scope: CoroutineScope,
) {
    private var pending by mutableStateOf<Boolean?>(null)

    /** The rating line and the menu observe the same displayed rating. */
    @Composable
    fun rememberShownRating(saved: BridgeAlbumRating): State<BridgeAlbumRating> =
        remember(this, saved) {
            derivedStateOf {
                val choice = pending
                if (choice != null && saved is BridgeAlbumRating.Heart) saved.copy(hearted = choice) else saved
            }
        }

    fun choose(hearted: Boolean) {
        if (pending != null) return
        pending = hearted
        scope.launch {
            try {
                session.messages.performAndWait("setHearted album $albumId") {
                    session.appHandle.settingsArea.setHearted(BridgeRatingTarget.Album(albumId), hearted)
                }
            } finally {
                pending = null
            }
        }
    }
}

@Composable
internal fun rememberAlbumHeart(
    session: OpenLibrary,
    albumId: String,
): AlbumHeartChoice {
    val scope = rememberScreenScope()
    return remember(session, albumId, scope) { AlbumHeartChoice(session, albumId, scope) }
}

/** The menu's playback actions for [release], which core offers only for a release this device can play. */
fun playMenuActions(
    release: BridgeRelease,
    callbacks: AlbumDetailCallbacks,
): PlayMenuActions? =
    if (release.offersPlayback) {
        PlayMenuActions(
            onShuffle = callbacks.onShuffleRelease,
            onPlayNext = callbacks.onPlayReleaseNext,
            onAddToQueue = callbacks.onAddReleaseToQueue,
        )
    } else {
        null
    }

/**
 * The album's menu at the end of the page's bar, for the release in view. It offers Pin or Unpin once the release's
 * [storage] has been read.
 */
@Composable
internal fun AlbumBarActions(
    session: OpenLibrary,
    detail: AlbumPage,
    callbacks: AlbumDetailCallbacks,
    storage: BridgeReleaseStorageBand?,
    deletion: PageDeletion<BridgeAlbum>,
    unpin: ReleaseUnpin,
    shownRating: () -> BridgeAlbumRating,
    onSetHearted: (Boolean) -> Unit,
    onRate: () -> Unit,
) {
    val shown = detail.shownRelease
    val asksBeforeUnpinning =
        session.configStore.config
            .collectAsState()
            .value.askBeforeUnpinning
    val setPrimary =
        if (detail.shownReleaseCanBecomePrimary) {
            {
                session.messages.perform("setPrimaryRelease ${shown.id}") {
                    session.appHandle.albumsArea.setPrimaryRelease(detail.album.id, shown.id)
                }
            }
        } else {
            null
        }
    // Core lists Pin or Unpin only while the release can take it: one being pinned has Cancel on the page.
    val storageActions = storage?.storageActions.orEmpty()
    val pin =
        when {
            BridgeReleaseStorageAction.PIN in storageActions -> {
                PinMenuItem(pinned = false) {
                    session.messages.perform("queue release download") {
                        session.appHandle.transfersArea.queuePinReleases(listOf(shown.id))
                    }
                }
            }

            BridgeReleaseStorageAction.UNPIN in storageActions && !unpin.unpinning -> {
                PinMenuItem(pinned = true) { unpin.request(shown.id, asksBeforeUnpinning) }
            }

            else -> {
                null
            }
        }
    AlbumOptionsMenu(
        AlbumMenuActions(
            play = playMenuActions(shown, callbacks),
            rating = { RatingAction(shownRating(), onSetHearted, onRate) },
            pin = pin,
            onSetPrimaryRelease = setPrimary,
            onDelete = { deletion.ask(detail.album) },
        ),
        modifier = Modifier.countsLayout("AlbumBarActions"),
    )
}

@Composable
private fun RatingAction(
    rating: BridgeAlbumRating,
    onSetHearted: (Boolean) -> Unit,
    onRate: () -> Unit,
): AlbumRatingAction? =
    when (rating) {
        BridgeAlbumRating.Hidden -> {
            null
        }

        is BridgeAlbumRating.Stars -> {
            AlbumRatingAction.Rate(onRate)
        }

        is BridgeAlbumRating.Heart -> {
            AlbumRatingAction.Heart(
                hearters = LocalContext.current.let { context -> rating.hearters?.let(context::heartersText) },
                hearted = rating.hearted,
                onChoose = onSetHearted,
            )
        }
    }
