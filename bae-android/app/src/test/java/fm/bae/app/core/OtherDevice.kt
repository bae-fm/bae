package fm.bae.app.core

import fm.bae.app.createLibraryOnMemoryStorage
import fm.bae.app.playback.AudioFocus
import kotlinx.coroutines.runBlocking
import org.junit.rules.TemporaryFolder
import org.robolectric.RuntimeEnvironment
import uniffi.bae_bridge.AppHandle
import uniffi.bae_bridge.BridgeAppDir
import uniffi.bae_bridge.BridgeDiagnostics
import uniffi.bae_bridge.BridgeHost
import uniffi.bae_bridge.BridgeLibraryOpening
import uniffi.bae_bridge.initApp
import uniffi.bae_bridge_settings.BridgeMemberRole

/**
 * Another device in the test's process, with its own host and its library on S3 in memory, which a new phone joins.
 * Its host is built over the app's [diagnostics], so it reaches the storage the app's
 * libraries are in. Each call waits on its subscription's next value.
 *
 * Closing it closes its library and its host, and leaves the diagnostics, which the app owns.
 */
internal class OtherDevice(
    diagnostics: BridgeDiagnostics,
    folder: TemporaryFolder,
) : AutoCloseable {
    private val host: BridgeHost
    private val handle: AppHandle

    init {
        host =
            BridgeHost(
                diagnostics,
                BridgeAppDir(folder.newFolder("other-home").absolutePath),
                AudioFocus(RuntimeEnvironment.getApplication()),
            )
        val libraryId =
            runBlocking { createLibraryOnMemoryStorage(host, "Other Person", "Other Phone", OTHER_BUCKET) }
        handle = initApp(libraryId, false, host, BridgeLibraryOpening(host))
    }

    /** The name of this device's library, which an invite to it shows. */
    fun libraryName(): String =
        waiting {
            val reads = handle.settings().subscribeLibraryName()
            try {
                reads.next()
            } finally {
                reads.cancel()
            }
        }

    /** The code of an invite to this device's library, which carries the S3 key. */
    fun inviteCode(): String = inviteCodeOf(handle.settings(), BridgeMemberRole.MEMBER)

    /** This device's person's restore code to type, which carries no S3 key. */
    fun restoreCode(): String = waiting { handle.settings().generateRestoreCode().code }

    /** Approve the join request the new device has sent for an invite of this device. */
    fun approveJoinRequest() =
        answerJoinRequest(handle.settings(), handle.sync()) { handle.settings().approveJoinRequest(it) }

    /** Decline the join request the new device has sent for an invite of this device. */
    fun declineJoinRequest() =
        answerJoinRequest(handle.settings(), handle.sync()) { handle.settings().declineJoinRequest(it) }

    override fun close() {
        handle.closeLibrary(null)
        handle.close()
        host.close()
    }

    private companion object {
        /** Not the app's bucket: one location holds one store. */
        const val OTHER_BUCKET = "bae-other-device"
    }
}
