package fm.bae.app.ui.albumdetail

import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import fm.bae.app.BaeLogger
import fm.bae.app.ErrorDisplays
import fm.bae.app.OpenLibrary
import fm.bae.app.data.LiveValue
import fm.bae.app.ui.rememberScreenScope
import fm.bae.screensubscription.ScreenSubscription
import fm.bae.screensubscription.pulled
import kotlinx.coroutines.CoroutineScope
import uniffi.bae_bridge.AppHandleInterface
import uniffi.bae_bridge.BridgeCoverKey
import uniffi.bae_bridge.BridgeReleaseGallery
import uniffi.bae_bridge.BridgeReleaseGallerySnapshot
import uniffi.bae_bridge.ReleaseGallerySubscription

private val logger = BaeLogger("bae.ReleaseGalleryModel")

/**
 * What the gallery draws and does: [read] is the latest value core delivered (null once the library holds no such
 * release), or that the last read failed, as a function so only the drawing that reads it follows each value; [focus]
 * tells core which picture the person turned to.
 */
internal class GalleryAccess(
    val read: () -> LiveValue<BridgeReleaseGallery?>?,
    val focus: (BridgeCoverKey) -> Unit,
)

/**
 * A release's pictures as core hands them to a phone, which downloads no catalog picture: the latest gallery, or
 * that the last read failed. Null before the first value. A failure replaces the value, and the next value replaces
 * the failure.
 */
internal class ReleaseGalleryModel(
    private val appHandle: AppHandleInterface,
    private val errors: ErrorDisplays,
    private val scope: CoroutineScope,
) {
    var read by mutableStateOf<LiveValue<BridgeReleaseGallery?>?>(null)
        private set

    /** What the gallery's drawing reads and does. */
    val access = GalleryAccess(read = { read }, focus = ::focus)

    /** The gallery being followed: its release, the subscription's pulls and the screen's reading of them. */
    private class Watch(
        val releaseId: String,
        val pulls: ReleaseGallerySubscription,
        val subscription: ScreenSubscription<BridgeReleaseGallerySnapshot>,
    )

    private var watching: Watch? = null

    /** Follow the gallery of [releaseId], shown on the release's cover. */
    fun watch(releaseId: String) {
        stop()
        val pulls = appHandle.subscribeReleaseGallery()
        val subscription =
            ScreenSubscription(
                pulled(pulls::next, pulls::cancel),
                scope,
                onValue = { snapshot ->
                    // A value that answers another release has no part in this one.
                    if (snapshot.request.releaseId == releaseId) read = LiveValue.Current(snapshot.gallery)
                },
                onError = { error ->
                    logger.error("reading the gallery of release $releaseId failed", error)
                    // A cancelled read shows nothing and leaves the value as it was.
                    errors.display(error)?.let { read = LiveValue.Failed(it) }
                },
            )
        watching = Watch(releaseId, pulls, subscription)
        focus(null)
    }

    /** Show the picture [key] names, or the cover for none: what the person turned to. */
    private fun focus(key: BridgeCoverKey?) {
        val watch = watching
        if (watch == null) {
            logger.warning("a picture was turned to while no gallery is followed")
            return
        }
        watch.pulls.setRelease(watch.releaseId, key, DOWNLOADS_CATALOGS)
    }

    fun stop() {
        watching?.subscription?.stop()
        watching = null
    }

    private companion object {
        /** A phone downloads no catalog picture, so core gives it none. */
        const val DOWNLOADS_CATALOGS = false
    }
}

/** A [ReleaseGalleryModel] following [releaseId]'s gallery while the caller shows. */
@Composable
internal fun rememberReleaseGalleryModel(
    session: OpenLibrary,
    releaseId: String,
): ReleaseGalleryModel {
    val scope = rememberScreenScope()
    val model = remember(session, releaseId) { ReleaseGalleryModel(session.appHandle, session.errors, scope) }
    DisposableEffect(model) {
        model.watch(releaseId)
        onDispose { model.stop() }
    }
    return model
}
