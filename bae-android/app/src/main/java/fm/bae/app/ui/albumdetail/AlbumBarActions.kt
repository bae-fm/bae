package fm.bae.app.ui.albumdetail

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
    // Core lists Pin or Unpin only while the release can take it: one being pinned has Cancel on the page.
    val storageActions = storage?.storageActions.orEmpty()
    val offersPin = BridgeReleaseStorageAction.PIN in storageActions
    val offersUnpin = BridgeReleaseStorageAction.UNPIN in storageActions && !unpin.unpinning
    val canBecomePrimary = detail.shownReleaseCanBecomePrimary
    // Kept while the menu offers the same items, so an answer that changes none of them leaves the menu alone.
    val actions =
        remember(
            session,
            shown,
            detail.album,
            callbacks,
            canBecomePrimary,
            offersPin,
            offersUnpin,
            deletion,
            unpin,
            shownRating,
            onSetHearted,
            onRate,
        ) {
            val setPrimary =
                if (canBecomePrimary) {
                    {
                        session.messages.perform("setPrimaryRelease ${shown.id}") {
                            session.appHandle.albumsArea.setPrimaryRelease(detail.album.id, shown.id)
                        }
                    }
                } else {
                    null
                }
            val pin =
                when {
                    offersPin -> {
                        PinMenuItem(pinned = false) {
                            session.messages.perform("queue release download") {
                                session.appHandle.transfersArea.queuePinReleases(listOf(shown.id))
                            }
                        }
                    }

                    offersUnpin -> {
                        PinMenuItem(pinned = true) {
                            unpin.request(shown.id, session.configStore.config.value.askBeforeUnpinning)
                        }
                    }

                    else -> {
                        null
                    }
                }
            AlbumMenuActions(
                play = playMenuActions(shown, callbacks),
                rating = { RatingAction(shownRating(), onSetHearted, onRate) },
                pin = pin,
                onSetPrimaryRelease = setPrimary,
                onDelete = { deletion.ask(detail.album) },
            )
        }
    AlbumOptionsMenu(actions, modifier = Modifier.countsLayout("AlbumBarActions"))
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
