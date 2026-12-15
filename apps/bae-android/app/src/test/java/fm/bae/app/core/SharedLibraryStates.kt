package fm.bae.app.core

import android.content.Context
import fm.bae.app.DropboxTokenServer
import fm.bae.app.SharedLibraryState
import fm.bae.app.StartingLibraries
import fm.bae.app.TestStorage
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
import uniffi.bae_bridge_settings.BridgeInviteAccess
import uniffi.bae_bridge_settings.BridgeMemberRole
import java.io.File
import java.nio.file.Files

/**
 * The [SharedLibraryState]s of this test process. The first test that starts in a state builds it, on a device of its
 * own, and every test that starts in it, the first included, starts from a copy of it: Robolectric gives each test a
 * new app, and Bazel runs each test class in a process of its own.
 */
internal object SharedLibraryStates {
    private val built = mutableMapOf<StartingLibraries.CopyOf, BridgeTestState>()

    /**
     * Write a copy of [libraries] into [host], which holds no library yet, building them first when no test has, and
     * sign [host] in to their storage, with tokens from [tokenServer].
     */
    fun restore(
        context: Context,
        host: BridgeHost,
        libraries: StartingLibraries.CopyOf,
        tokenServer: DropboxTokenServer,
    ) {
        val copy = synchronized(built) { built.getOrPut(libraries) { build(context, libraries) } }
        waiting { host.restoreTestState(copy) }
        libraries.storage.signIn(host, tokenServer)
    }

    /**
     * Builds [libraries] on a device of its own, whose diagnostics are its own, so its storage is too, with a token server
     * of its own: creates the run's library, opens it on the run's fixture, syncs it, and adds what [state] holds beside
     * it. Fails when core reports a bug while it builds.
     */
    private fun build(
        context: Context,
        libraries: StartingLibraries.CopyOf,
    ): BridgeTestState {
        val bugs = mutableListOf<String>()
        val diagnostics = configureDiagnostics(BridgeDiagnosticsConfig.Disabled, RecordingBugReporter(bugs))
        val folder = Files.createTempDirectory("bae-shared-state").toFile()
        val built =
            try {
                DropboxTokenServer().use { tokenServer ->
                    BridgeHost(diagnostics, BridgeAppDir(File(folder, "home").absolutePath), AudioFocus(context)).use { host ->
                        val libraryId = waiting { libraries.storage.createRunLibrary(host, tokenServer) }
                        buildOn(host, diagnostics, tokenServer, folder, libraryId, libraries.state, libraries.storage)
                        waiting { host.copyTestState() }
                    }
                }
            } finally {
                diagnostics.close()
                folder.deleteRecursively()
            }
        assertEquals(emptyList<String>(), bugs)
        return built
    }

    /** Opens the run's library [libraryId] of [host] on its fixture, syncs it, adds what [state] holds, and closes it. */
    private fun buildOn(
        host: BridgeHost,
        diagnostics: BridgeDiagnostics,
        tokenServer: DropboxTokenServer,
        folder: File,
        libraryId: String,
        state: SharedLibraryState,
        storage: TestStorage,
    ) {
        val fixture = File(folder, "library.json").apply { writeText(runFixture().toString()) }
        val handle = initAppOnFixture(libraryId, false, fixture.absolutePath, host, BridgeLibraryOpening(host))
        val joining = { JoiningDevice(diagnostics, File(folder, "joining-home"), tokenServer, storage) }
        try {
            awaitSync(handle)
            when (state) {
                SharedLibraryState.RunLibrary -> {
                    Unit
                }

                is SharedLibraryState.WithSecondPerson -> {
                    joining().use { addPerson(handle, it, storage.inviteAccess, state.role) }
                }

                SharedLibraryState.WithSecondDevice -> {
                    joining().use { addOwnDevice(handle, it) }
                }
            }
        } finally {
            handle.closeLibrary(null)
            handle.close()
        }
    }

    /**
     * [SECOND_PERSON] joins [handle]'s library in [role] on [device], and the library has synced them. The approval's
     * finished change is dismissed, so no page shows it.
     */
    private fun addPerson(
        handle: AppHandle,
        device: JoiningDevice,
        access: BridgeInviteAccess,
        role: BridgeMemberRole,
    ) {
        val settings = handle.settings()
        val join = device.askToJoin(inviteCodeOf(settings, role, access))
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
