package fm.bae.app.core

import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.HANG_GUARD_MS
import fm.bae.app.TEST_ACCESS_KEY
import fm.bae.app.TEST_SECRET_KEY
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.playback.AudioFocus
import fm.bae.app.session.AppSessionHolder
import fm.bae.app.ui.work.Interaction
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.After
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeAppDir
import uniffi.bae_bridge.BridgeHost
import uniffi.bae_bridge.BridgeLibraryOpening
import uniffi.bae_bridge.BridgeLibrarySetup
import uniffi.bae_bridge.BridgeS3Credentials
import uniffi.bae_bridge_shared.BridgeCancellation
import uniffi.bae_bridge_shared.BridgeException
import java.io.File

/**
 * Each interaction with the screen of a restore that stopped partway: a restore over this phone's copy of the library
 * stops as it swaps the new copy in, and opening the library tries to finish it, which stops the same way.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class UnfinishedRestoreInteractionTest : InteractionOnCore() {
    private val app: BaeTestApp get() = compose.activity.application as BaeTestApp

    @After
    fun allowTheSwap() = app.allowSwaps()

    /** Returns the person's restore code. */
    private fun reachRestoreUnfinished(): String {
        openLibrary()
        val library = app.openLibraryListed()
        val store = File(app.storesDirectory, library.id)
        val code = restoreCode()
        compose.reachWelcome()
        stopSwaps(store)
        stopARestore(store, code)
        compose.tapLibrary(checkNotNull(library.name))
        compose.waitThrough("Finish restoring this library")
        compose.waitThrough("Details")
        return code
    }

    private fun restoreCode(): String {
        val session = checkNotNull(AppSessionHolder.currentSession()) { "the app has opened no library" }
        return runBlocking {
            session.appHandle.settingsArea
                .generateRestoreCode()
                .code
        }
    }

    /**
     * Restores the closed library in [store] over this phone's copy with [code], which [stopSwaps] stops. A second
     * host over the app's folder runs the restore: its keychain holds none of the library's keys, so core loads a new
     * copy to swap in, where the app's own host, which holds them, would only open the library.
     */
    private fun stopARestore(
        store: File,
        code: String,
    ) {
        val host =
            BridgeHost(
                app.diagnostics,
                BridgeAppDir(app.filesDir.absolutePath),
                AudioFocus(app),
            )
        val restore =
            runCatching {
                runBlocking {
                    withTimeout(HANG_GUARD_MS) {
                        host.restoreReplacingDevice(
                            store.name,
                            code,
                            BridgeS3Credentials(TEST_ACCESS_KEY, TEST_SECRET_KEY),
                            "Test Phone",
                            BridgeLibrarySetup(host),
                            BridgeLibraryOpening(host),
                            BridgeCancellation(),
                        )
                    }
                }
            }
        host.close()
        assertTrue(restore.toString(), restore.exceptionOrNull() is BridgeException)
    }

    @Test
    fun backLeavesTheRestoreWaiting() {
        reachRestoreUnfinished()

        perform(Interaction.LEAVE_RESTORE_UNFINISHED, ::goBack) {
            compose.requireShown(LIBRARIES_LISTED)
        }
    }

    @Test
    fun restoreCodeFinishesTheRestore() {
        val code = reachRestoreUnfinished()
        app.allowSwaps()
        compose.reachS3KeyDialog(code)
        compose.typeS3Key()

        perform(
            Interaction.FINISH_RESTORE_WITH_CODE,
            {
                compose.onNodeWithText("Restore").performClick()
                compose.waitThrough(TWELVE_DISC_ALBUM)
            },
        ) {
            compose.requireShown(TWELVE_DISC_ALBUM)
        }
    }
}
