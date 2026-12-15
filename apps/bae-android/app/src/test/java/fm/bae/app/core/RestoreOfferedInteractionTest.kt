package fm.bae.app.core

import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.HANG_GUARD_MS
import fm.bae.app.TEST_ACCESS_KEY
import fm.bae.app.TEST_SECRET_KEY
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.finishOnMain
import fm.bae.app.playback.AudioFocus
import fm.bae.app.session.AppSessionHolder
import fm.bae.app.ui.work.Interaction
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.cancel
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeAppDir
import uniffi.bae_bridge.BridgeBootstrapResult
import uniffi.bae_bridge.BridgeHost
import uniffi.bae_bridge.BridgeLibrarySetup
import uniffi.bae_bridge.BridgeS3Credentials
import uniffi.bae_bridge.replaceMemberKeys
import uniffi.bae_bridge_shared.BridgeCancellation

/**
 * Each interaction with the screen that restores a library over this phone's copy: another of the person's devices
 * restores the library and replaces their keys, and the person chooses *Enter restore code…* on the Sync page.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class RestoreOfferedInteractionTest : InteractionOnCore() {
    @get:Rule
    val folder = TemporaryFolder()

    private val app: BaeTestApp get() = compose.activity.application as BaeTestApp

    /** Returns the person's new restore code. */
    private fun reachRestoreOffered(): String {
        openLibrary()
        val session = checkNotNull(AppSessionHolder.currentSession()) { "the app has opened no library" }
        val newCode =
            replaceKeysOnAnotherDevice(
                runBlocking {
                    session.appHandle.settingsArea
                        .generateRestoreCode()
                        .code
                },
            )
        // A sync pass is how this copy learns that its keys no longer send.
        val scope = MainScope()
        finishOnMain(scope, "a sync pass") { session.appHandle.sync().retryNow() }
        scope.cancel()
        compose.openSettings()
        compose.clickText("Library")
        compose.clickText("Sync")
        compose.waitThrough("Enter restore code…")
        compose.clickText("Enter restore code…")
        compose.waitThrough("Restore this library")
        return newCode
    }

    /**
     * Restores the library from [code] on a second device, which then replaces the person's keys. The device's host
     * is built over the app's diagnostics, so it reaches the storage the app's library is in.
     */
    private fun replaceKeysOnAnotherDevice(code: String): String {
        val host =
            BridgeHost(
                app.diagnostics,
                BridgeAppDir(folder.newFolder("other-home").absolutePath),
                AudioFocus(app),
            )
        try {
            return runBlocking {
                withTimeout(HANG_GUARD_MS) {
                    val restored =
                        host.restoreFromCode(
                            code,
                            BridgeS3Credentials(TEST_ACCESS_KEY, TEST_SECRET_KEY),
                            "Other Phone",
                            BridgeLibrarySetup(host),
                            BridgeCancellation(),
                        )
                    check(restored is BridgeBootstrapResult.Opened) { "the second device restored nothing: $restored" }
                    val handle = restored.library.open(false)
                    try {
                        replaceMemberKeys(handle)
                    } finally {
                        handle.closeLibrary(null)
                        handle.close()
                    }
                }
            }
        } finally {
            host.close()
        }
    }

    @Test
    fun backOpensTheLibraryAgain() {
        reachRestoreOffered()

        perform(
            Interaction.LEAVE_RESTORE_OFFERED,
            {
                goBack()
                compose.waitThrough(TWELVE_DISC_ALBUM)
            },
        ) {
            compose.requireShown(TWELVE_DISC_ALBUM)
        }
    }

    @Test
    fun restoreCodeRestoresTheLibrary() {
        val code = reachRestoreOffered()
        compose.reachS3KeyDialog(code)
        compose.typeS3Key()

        perform(
            Interaction.RESTORE_OVER_COPY,
            {
                compose.onNodeWithText("Restore").performClick()
                compose.waitThrough(TWELVE_DISC_ALBUM)
            },
        ) {
            compose.requireShown(TWELVE_DISC_ALBUM)
        }
    }
}
