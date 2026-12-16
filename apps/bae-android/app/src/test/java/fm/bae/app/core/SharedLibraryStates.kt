package fm.bae.app.core

import android.content.Context
import fm.bae.app.HANG_GUARD_MS
import fm.bae.app.createRunLibrary
import fm.bae.app.playback.AudioFocus
import fm.bae.app.smokeFixture
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.Assert.assertEquals
import uniffi.bae_bridge.BridgeAppDir
import uniffi.bae_bridge.BridgeBugReporter
import uniffi.bae_bridge.BridgeDiagnosticsConfig
import uniffi.bae_bridge.BridgeHost
import uniffi.bae_bridge.BridgeLibraryOpening
import uniffi.bae_bridge.BridgeTestState
import uniffi.bae_bridge.configureDiagnostics
import uniffi.bae_bridge.initAppOnFixture
import java.io.File
import java.nio.file.Files

/**
 * The run's library of this test process. The first test builds it, on a device of its own, and every test, the first
 * included, starts from a copy of it: Robolectric gives each test a new app, and Bazel runs each test class in a
 * process of its own.
 */
internal object SharedLibraryStates {
    private var built: BridgeTestState? = null

    private fun <T> waiting(call: suspend () -> T): T = runBlocking { withTimeout(HANG_GUARD_MS) { call() } }

    /** Write a copy of the run's library into [host], which holds no library yet, building it first when no test has. */
    fun restore(
        context: Context,
        host: BridgeHost,
    ) {
        val copy = synchronized(this) { built ?: build(context).also { built = it } }
        waiting { host.restoreTestState(copy) }
    }

    /**
     * Builds the run's library on a device of its own, whose diagnostics are its own, so its storage is too: creates it,
     * opens it on the run's fixture, syncs it and closes it. Fails when core reports a bug while it builds.
     */
    private fun build(context: Context): BridgeTestState {
        val bugs = mutableListOf<String>()
        val diagnostics = configureDiagnostics(BridgeDiagnosticsConfig.Disabled, RecordingBugReporter(bugs))
        val folder = Files.createTempDirectory("bae-shared-state").toFile()
        val built =
            try {
                BridgeHost(diagnostics, BridgeAppDir(File(folder, "home").absolutePath), AudioFocus(context)).use { host ->
                    val libraryId = waiting { createRunLibrary(host) }
                    val fixture = File(folder, "library.json").apply { writeText(smokeFixture().toString()) }
                    val handle = initAppOnFixture(libraryId, false, fixture.absolutePath, host, BridgeLibraryOpening(host))
                    try {
                        awaitSync(handle)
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
}

/** Keeps each bug core reports in [bugs]. */
internal class RecordingBugReporter(
    private val bugs: MutableList<String>,
) : BridgeBugReporter {
    override fun report(
        operation: String,
        detail: String,
    ) {
        synchronized(bugs) { bugs += "$operation: $detail" }
    }
}
