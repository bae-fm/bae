package fm.bae.app.core

import android.content.Context
import fm.bae.app.SharedLibraryState
import fm.bae.app.createRunLibrary
import fm.bae.app.playback.AudioFocus
import fm.bae.app.runFixture
import org.junit.Assert.assertEquals
import uniffi.bae_bridge.AppHandle
import uniffi.bae_bridge.BridgeAppDir
import uniffi.bae_bridge.BridgeDiagnostics
import uniffi.bae_bridge.BridgeDiagnosticsConfig
import uniffi.bae_bridge.BridgeHost
import uniffi.bae_bridge.BridgeLibraryOpening
import uniffi.bae_bridge.BridgeTestState
import uniffi.bae_bridge.configureDiagnostics
import uniffi.bae_bridge.initAppOnFixture
import uniffi.bae_bridge_settings.BridgeAdminChangePlace
import uniffi.bae_bridge_settings.BridgeAdminChangeState
import uniffi.bae_bridge_settings.BridgeMemberRole
import java.io.File
import java.nio.file.Files

/**
 * The [SharedLibraryState]s of this test process. The first test that starts in a state builds it, on a device of its
 * own, and every test that starts in it, the first included, starts from a copy of it: Robolectric gives each test a
 * new app, and Bazel runs each test class in a process of its own.
 */
internal object SharedLibraryStates {
    private val built = mutableMapOf<SharedLibraryState, BridgeTestState>()

    /** Write a copy of [state] into [host], which holds no library yet, building [state] first when no test has. */
    fun restore(
        context: Context,
        host: BridgeHost,
        state: SharedLibraryState,
    ) {
        val copy = synchronized(built) { built.getOrPut(state) { build(context, state) } }
        waiting { host.restoreTestState(copy) }
    }

    /**
     * Builds [state] on a device of its own, whose diagnostics are its own, so its storage is too: creates the run's
     * library, opens it on the run's fixture, syncs it, and adds what [state] holds beside it. Fails when core reports
     * a bug while it builds.
     */
    private fun build(
        context: Context,
        state: SharedLibraryState,
    ): BridgeTestState {
        val bugs = mutableListOf<String>()
        val diagnostics = configureDiagnostics(BridgeDiagnosticsConfig.Disabled, RecordingBugReporter(bugs))
        val folder = Files.createTempDirectory("bae-shared-state").toFile()
        val built =
            try {
                BridgeHost(diagnostics, BridgeAppDir(File(folder, "home").absolutePath), AudioFocus(context)).use { host ->
                    val libraryId = waiting { createRunLibrary(host) }
                    val fixture = File(folder, "library.json").apply { writeText(runFixture().toString()) }
                    val handle =
                        initAppOnFixture(libraryId, false, fixture.absolutePath, host, BridgeLibraryOpening(host))
                    try {
                        awaitSync(handle)
                        when (state) {
                            SharedLibraryState.RunLibrary -> {
                                Unit
                            }

                            is SharedLibraryState.WithSecondPerson -> {
                                withJoiningDevice(diagnostics, folder) { addPerson(handle, it, state.role) }
                            }

                            SharedLibraryState.WithSecondDevice -> {
                                withJoiningDevice(diagnostics, folder) { addOwnDevice(handle, it) }
                            }
                        }
                    } finally {
                        handle.closeLibrary(null)
                        handle.close()
                    }
                    waiting { host.copyTestState() }
                }
            } finally {
                diagnostics.close()
                folder.deleteRecursively()
            }
        assertEquals(emptyList<String>(), bugs)
        return built
    }

    private fun withJoiningDevice(
        diagnostics: BridgeDiagnostics,
        folder: File,
        add: (JoiningDevice) -> Unit,
    ) = JoiningDevice(diagnostics, File(folder, "joining-home")).use(add)

    /**
     * [SECOND_PERSON] joins [handle]'s library in [role] on [device], and the library has synced them. The approval's
     * finished change is dismissed, so no page shows it.
     */
    private fun addPerson(
        handle: AppHandle,
        device: JoiningDevice,
        role: BridgeMemberRole,
    ) {
        val settings = handle.settings()
        val join = device.askToJoin(inviteCodeOf(settings, role))
        answerJoinRequest(settings, handle.sync()) { settings.approveJoinRequest(it) }
        device.finishJoining(join)
        awaitSync(handle)
        waiting {
            val reads = settings.subscribeAdminChanges(BridgeAdminChangePlace.Members)
            try {
                var changes = checkNotNull(reads.next()).changes
                while (changes.any { it.state == BridgeAdminChangeState.Waiting }) {
                    changes = checkNotNull(reads.next()).changes
                }
                changes.forEach { settings.acknowledgeAdminChange(it.operation) }
            } finally {
                reads.cancel()
            }
        }
    }

    /** The person of [handle]'s library restores it on [device], and the library has synced that device. */
    private fun addOwnDevice(
        handle: AppHandle,
        device: JoiningDevice,
    ) {
        device.restore(waiting { handle.settings().generateRestoreCode().code })
        awaitSync(handle)
    }
}
