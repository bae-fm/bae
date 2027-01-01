package fm.bae.app.activity

import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.runtime.CompositionLocalProvider
import androidx.lifecycle.lifecycleScope
import fm.bae.app.BaeLogger
import fm.bae.app.ForegroundActivity
import fm.bae.app.LocalCoreWaits
import fm.bae.app.ScreenFailure
import fm.bae.app.displayError
import fm.bae.app.performBridgeAction
import fm.bae.app.session.AppSessionHolder
import fm.bae.app.session.BaeApp
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.LocalNowMs
import fm.bae.app.ui.appearance.AppearanceStore
import fm.bae.app.ui.appearance.appearanceFile
import fm.bae.app.ui.components.LocalPickedImageDispatcher
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.receiveAsFlow
import kotlinx.coroutines.launch

private const val TAG = "bae.MainActivity"
private val logger = BaeLogger(TAG)

class MainActivity : ComponentActivity() {
    // The app shortcut (res/xml/shortcuts.xml) that launched or re-entered this
    // Activity, if any. Each tap is one command, sent on this channel and received
    // once by the open library, so a repeated tap is never lost and a later library
    // switch doesn't replay it. singleTop (manifest) routes a warm shortcut tap to
    // onNewIntent, so both entry points send here.
    private val shortcuts = Channel<ShortcutAction>(Channel.UNLIMITED)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        shortcutActionFromIntent(intent)?.let(shortcuts::trySend)
        val app = application as BaeApp
        val startupFailure = app.startupError?.let { (step, error) -> ScreenFailure(step, displayError(error)) }
        val appearance =
            AppearanceStore.fromFile(
                appearanceFile(this),
                app.appearanceIoDispatcher,
                app.coreWaits?.reads,
            )
        setContent {
            BaeTheme(appearance) {
                ActivityAppearance()
                CompositionLocalProvider(
                    LocalCoreWaits provides app.coreWaits,
                    LocalNowMs provides app.nowMs,
                    LocalPickedImageDispatcher provides app.pickedImageDispatcher,
                ) {
                    ContentView(
                        oauthProviders = app.oauthProviders,
                        oauthProvidersError = app.oauthProvidersError,
                        startupFailure = startupFailure,
                        bugs = app.bugs,
                        closeFailures = app.closeFailures,
                        shortcuts = shortcuts.receiveAsFlow(),
                    )
                }
            }
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        // A relaunch without a shortcut extra (e.g. the launcher icon) sends nothing.
        shortcutActionFromIntent(intent)?.let(shortcuts::trySend)
    }

    override fun onResume() {
        super.onResume()
        ForegroundActivity.resumed(this)
        val app = application as BaeApp
        // Core looks for the computer that keeps the library again, for an open library and for a join, a restore or
        // a pairing that runs with none. A launch that failed has no host.
        if (app.startupError == null) app.host.cameToFront()
    }

    override fun onPause() {
        super.onPause()
        ForegroundActivity.paused(this)
    }

    override fun onStop() {
        super.onStop()
        // Persist playback so the queue, current track, and position survive
        // process death while backgrounded. We can't shut core down (that would
        // stop the background audio), so this is the save point on Android.
        val session = AppSessionHolder.currentSession() ?: return
        lifecycleScope.launch((application as BaeApp).bugs.handler) {
            // No screen asked for the save, so its failure shows as a snackbar when the library is next on screen.
            performBridgeAction(
                logger = logger,
                operation = "save playback state",
                errors = session.errors,
                showError = session.messages::show,
            ) {
                session.appHandle.playbackArea.savePlaybackState()
            }
        }
    }
}
