package fm.bae.app.ui.albumpage

import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import fm.bae.app.data.LiveQueryState
import fm.bae.app.data.answer
import fm.bae.app.heartersText
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.rememberScreenScope
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import uniffi.bae_bridge_albums.BridgeAlbumRating
import uniffi.bae_bridge_albums.BridgeReleaseStorageBand
import uniffi.bae_bridge_settings.BridgeRatingTarget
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
    fun rememberShownRating(saved: BridgeAlbumRating): State<BridgeAlbumRating> {
        val latest = rememberUpdatedState(saved)
        return remember(this) {
            derivedStateOf {
                val rating = latest.value
                val choice = pending
                if (choice != null && rating is BridgeAlbumRating.Heart) rating.copy(hearted = choice) else rating
            }
        }
    }

    fun choose(hearted: Boolean) {
        if (pending != null) return
        pending = hearted
        scope.launch {
            try {
                session.messages.performAndWait("setHearted album", about = albumId) {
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

/** The menu's playback actions for a release, which core offers only for a release this device can play. */
fun playMenuActions(
    offersPlayback: Boolean,
    callbacks: AlbumDetailCallbacks,
): PlayMenuActions? =
    if (offersPlayback) {
        PlayMenuActions(
            onShuffle = callbacks.onShuffleRelease,
            onPlayNext = callbacks.onPlayReleaseNext,
            onAddToQueue = callbacks.onAddReleaseToQueue,
        )
    } else {
        null
    }

/**
 * The album's menu at the end of the page's bar, for the release [releaseId] of the album [albumId]. It offers Pin or
 * Unpin once the release's [storage] has been read; the menu reads [storage] and [unpin] only while it draws its
 * items, so their answers run nothing else. It takes the parts of the page it uses, so an answer that changes none
 * of them leaves it alone.
 */
@Composable
internal fun AlbumBarActions(
    session: OpenLibrary,
    albumId: String,
    releaseId: String,
    offersPlayback: Boolean,
    canBecomePrimary: Boolean,
    callbacks: AlbumDetailCallbacks,
    storage: State<LiveQueryState<BridgeReleaseStorageBand>>,
    unpin: ReleaseUnpin,
    onDelete: () -> Unit,
    shownRating: () -> BridgeAlbumRating,
    onSetHearted: (Boolean) -> Unit,
    onRate: () -> Unit,
) {
    // Kept while the menu offers the same items, so an answer that changes none of them leaves the menu alone.
    val actions =
        remember(
            session,
            albumId,
            releaseId,
            offersPlayback,
            callbacks,
            canBecomePrimary,
            storage,
            unpin,
            onDelete,
            shownRating,
            onSetHearted,
            onRate,
        ) {
            val setPrimary =
                if (canBecomePrimary) {
                    {
                        session.messages.perform("setPrimaryRelease", about = releaseId) {
                            session.appHandle.albumsArea.setPrimaryRelease(albumId, releaseId)
                        }
                    }
                } else {
                    null
                }
            AlbumMenuActions(
                play = playMenuActions(offersPlayback, callbacks),
                rating = { RatingAction(shownRating(), onSetHearted, onRate) },
                pin = { pinMenuItem(session, releaseId, storage.value.answer, unpin) },
                onSetPrimaryRelease = setPrimary,
                onDelete = onDelete,
            )
        }
    AndroidAlbumMenu(actions, modifier = Modifier.countsLayout("AlbumBarActions"))
}

/**
 * The menu's Pin or Unpin item for the release [releaseId], from its [storage]: core lists Pin or Unpin only while it
 * can take it.
 */
private fun pinMenuItem(
    session: OpenLibrary,
    releaseId: String,
    storage: BridgeReleaseStorageBand?,
    unpin: ReleaseUnpin,
): PinMenuItem? {
    val storageActions = storage?.storageActions.orEmpty()
    return when {
        BridgeReleaseStorageAction.PIN in storageActions -> {
            PinMenuItem(pinned = false) {
                session.messages.perform("queue release download") {
                    session.appHandle.transfersArea.queuePinReleases(listOf(releaseId))
                }
            }
        }

        // One being pinned has Cancel on the page.
        BridgeReleaseStorageAction.UNPIN in storageActions && !unpin.unpinning -> {
            PinMenuItem(pinned = true) {
                unpin.request(releaseId, session.configStore.config.value.askBeforeUnpinning)
            }
        }

        else -> {
            null
        }
    }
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
