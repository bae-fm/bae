package fm.bae.app.ui.albumpage

import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import fm.bae.app.BaeLogger
import fm.bae.app.DisplayError
import fm.bae.app.ErrorDisplays
import fm.bae.app.OpenLibraryHandle
import fm.bae.app.coreString
import fm.bae.app.data.ConfigStore
import fm.bae.app.data.libraryHome
import fm.bae.app.performBridgeAction
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.rememberScreenScope
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch

private val logger = BaeLogger("bae.ReleaseUnpin")

/**
 * Unpinning a release from the album page: the release whose confirmation is open, whether an unpin
 * is under way, and why the last one failed. Its files leave this phone; the release stays in the cloud.
 */
class ReleaseUnpin(
    private val appHandle: OpenLibraryHandle,
    private val errors: ErrorDisplays,
    private val scope: CoroutineScope,
    /** What an unpin that ran on no release shows. */
    private val nothingChanged: DisplayError,
) {
    /** The release the open confirmation names; null while it is closed. */
    var asking by mutableStateOf<String?>(null)
        private set

    var unpinning by mutableStateOf(false)
        private set

    var error by mutableStateOf<DisplayError?>(null)
        private set

    /** The person chose Unpin on [releaseId]: ask first while [asksBeforeUnpinning], else unpin at once. */
    fun request(
        releaseId: String,
        asksBeforeUnpinning: Boolean,
    ) {
        if (asksBeforeUnpinning) asking = releaseId else unpin(releaseId, stopAsking = false)
    }

    /** Close the confirmation without unpinning. */
    fun dismiss() {
        asking = null
    }

    /** Close the confirmation and unpin [releaseId], which it named, first turning the asking off with [stopAsking]. */
    fun confirm(
        releaseId: String,
        stopAsking: Boolean,
    ) {
        asking = null
        unpin(releaseId, stopAsking)
    }

    /**
     * Unpin [releaseId]. With [stopAsking], first turn "Ask before unpinning" off; if that write
     * fails the release stays pinned and the error is shown.
     */
    fun unpin(
        releaseId: String,
        stopAsking: Boolean,
    ) {
        error = null
        unpinning = true
        scope.launch {
            try {
                performBridgeAction(logger, "unpin release $releaseId", errors, { error = it }) {
                    if (stopAsking) appHandle.settingsArea.setAskBeforeUnpinning(false)
                    if (appHandle.transfersArea.unpinReleases(listOf(releaseId)).isEmpty()) error = nothingChanged
                }
            } finally {
                unpinning = false
            }
        }
    }
}

/** The unpinning the album page holds, run in the screen's scope. */
@Composable
internal fun rememberReleaseUnpin(session: OpenLibrary): ReleaseUnpin {
    val scope = rememberScreenScope()
    val errors = session.errors
    val context = LocalContext.current
    return remember(session, scope) {
        val nothingChanged =
            DisplayError(context.coreString("ui.storage.nothing_changed"), detail = null, offersRetry = false)
        ReleaseUnpin(session.appHandle, errors, scope, nothingChanged)
    }
}

/** Shows why the last unpin failed, and the confirmation while one is open. */
@Composable
fun ReleaseUnpinShown(
    unpin: ReleaseUnpin,
    config: ConfigStore,
) {
    unpin.error?.let {
        AndroidNotice(
            error = it,
            modifier =
                Modifier
                    .padding(horizontal = ThemeSpace.edge, vertical = ThemeSpace.related)
                    .countsLayout("ReleaseUnpinShown"),
        )
    }
    unpin.asking?.let { releaseId ->
        AndroidAlbumUnpin(
            home = config.libraryHome(),
            onConfirm = { stopAsking -> unpin.confirm(releaseId, stopAsking) },
            onDismiss = unpin::dismiss,
        )
    }
}
