package fm.bae.app.core

import fm.bae.app.DropboxTokenServer
import fm.bae.app.INVITED_ACCOUNT
import fm.bae.app.TestStorage
import fm.bae.app.playback.AudioFocus
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Deferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.async
import kotlinx.coroutines.cancel
import kotlinx.coroutines.cancelAndJoin
import org.robolectric.RuntimeEnvironment
import uniffi.bae_bridge.BridgeAppDir
import uniffi.bae_bridge.BridgeBootstrapResult
import uniffi.bae_bridge.BridgeDiagnostics
import uniffi.bae_bridge.BridgeHost
import uniffi.bae_bridge.BridgeJoinControl
import uniffi.bae_bridge.BridgeLibrarySetup
import uniffi.bae_bridge_shared.BridgeBootstrapStatus
import uniffi.bae_bridge_shared.BridgeCancellation
import java.io.File

/** The name of the person who joins the app's library from a [JoiningDevice]. */
internal const val SECOND_PERSON = "Second Person"

/** The name of a [JoiningDevice]. */
internal const val SECOND_DEVICE = "Second Phone"

/**
 * A second device in the test's process, with its home in [home], which comes to hold a library: a second person joins
 * on it with an invite, or the library's own person restores on it. Its host is built over the library's
 * [diagnostics], so it reaches the library's [storage]: on Dropbox, a second person signs in to their own account, with
 * tokens from [tokenServer]. It leaves the library closed, so it syncs nothing while a test counts the app's work.
 */
internal class JoiningDevice(
    diagnostics: BridgeDiagnostics,
    home: File,
    private val tokenServer: DropboxTokenServer,
    private val storage: TestStorage = TestStorage.S3,
) : AutoCloseable {
    private val host =
        BridgeHost(
            diagnostics,
            BridgeAppDir(home.absolutePath),
            AudioFocus(RuntimeEnvironment.getApplication()),
        )
    private val setup = BridgeLibrarySetup(host)
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)

    /** Asks to join with [invite] as [SECOND_PERSON], and returns the join once it waits for an answer. */
    fun askToJoin(invite: String): Deferred<BridgeBootstrapResult> {
        storage.signIn(host, tokenServer, INVITED_ACCOUNT)
        val control = BridgeJoinControl()
        // As while its waiting screen shows, the join checks for the answer every few seconds.
        control.setScreenShown(true)
        val join = scope.async { host.joinWithInvite(invite, SECOND_PERSON, SECOND_DEVICE, setup, control) }
        waiting {
            val states = setup.subscribeStates()
            try {
                while (checkNotNull(states.next()).status !is BridgeBootstrapStatus.WaitingForApproval) Unit
            } finally {
                states.cancel()
            }
        }
        return join
    }

    /** Stops waiting for [join]'s answer: its request stays in storage, and this device checks for no answer. */
    fun stopWaiting(join: Deferred<BridgeBootstrapResult>) = waiting { join.cancelAndJoin() }

    /** Waits until [join], which was approved, has brought the library to this device. */
    fun finishJoining(join: Deferred<BridgeBootstrapResult>) = syncOnce(waiting { join.await() })

    /** Restores the library of the person whose restore code is [code]. */
    fun restore(code: String) {
        storage.signIn(host, tokenServer)
        syncOnce(
            waiting {
                host.restoreFromCode(
                    code,
                    storage.restoreCredentials,
                    SECOND_DEVICE,
                    setup,
                    BridgeCancellation(),
                )
            },
        )
    }

    /** Opens the library [result] brought, waits for a sync pass to publish what the open wrote, and closes it. */
    private fun syncOnce(result: BridgeBootstrapResult) {
        check(result is BridgeBootstrapResult.Opened) { "the library did not open: $result" }
        result.library.use { library ->
            val handle = library.open(false)
            try {
                awaitSync(handle)
            } finally {
                handle.closeLibrary(null)
                handle.close()
            }
        }
    }

    override fun close() {
        scope.cancel()
        setup.close()
        host.close()
    }
}
