package fm.bae.app.core

import fm.bae.app.BugReports
import fm.bae.app.CoreWaits
import fm.bae.app.LocaleErrorDisplays
import fm.bae.app.OpenLibraryHandle
import fm.bae.app.counting
import fm.bae.app.createLibraryOnMemoryStorage
import fm.bae.app.data.LibraryOpenProgress
import fm.bae.app.disposeOnMain
import fm.bae.app.playback.AudioFocus
import fm.bae.app.processTemporaryTables
import fm.bae.app.readsContext
import fm.bae.app.session.OpenLibrary
import fm.bae.app.session.SessionStartSubscriptions
import fm.bae.app.testSession
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.rules.TemporaryFolder
import org.robolectric.RuntimeEnvironment
import uniffi.bae_bridge.BridgeAppDir
import uniffi.bae_bridge.BridgeBugReporter
import uniffi.bae_bridge.BridgeDiagnostics
import uniffi.bae_bridge.BridgeDiagnosticsConfig
import uniffi.bae_bridge.BridgeHost
import uniffi.bae_bridge.BridgeLibraryOpening
import uniffi.bae_bridge.configureDiagnostics
import uniffi.bae_bridge.initAppOnFixture
import uniffi.bae_bridge.setTemporaryDirectory
import java.io.File

/**
 * A library the real core opens for a test: the bridge built for this machine as the phones' build
 * (bae-bridge/build-android-host.sh), its keys in memory and its home in [folder], on [fixture], which core writes
 * into the library before its services start (bae-app-base's `LibraryFixture`). With [waits], the session counts its
 * reads, its calls and its undelivered changes there, as a debug build's session counts them in the app's.
 * [wrapHandle] lets a test make one of the open library's calls fail while the others still run on it.
 *
 * Closing it disposes the session as the app does and closes core, and fails the test when core reported a bug.
 */
internal class LibraryOnCore(
    folder: TemporaryFolder,
    fixture: String,
    waits: CoreWaits? = null,
    wrapHandle: (OpenLibraryHandle) -> OpenLibraryHandle = { it },
) : AutoCloseable {
    /** The bugs core reported, which a test that passes has none of. */
    private val coreBugs = mutableListOf<String>()
    private val diagnostics: BridgeDiagnostics =
        configureDiagnostics(BridgeDiagnosticsConfig.Disabled, RecordingBugReporter(coreBugs))
    private val host: BridgeHost
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate + waits.readsContext)

    /** The open library, as the app's session holds it. */
    val session: OpenLibrary

    init {
        val context = RuntimeEnvironment.getApplication()
        setTemporaryDirectory(processTemporaryTables().absolutePath)
        host = BridgeHost(diagnostics, BridgeAppDir(folder.newFolder("home").absolutePath), AudioFocus(context))
        val libraryId =
            runBlocking {
                createLibraryOnMemoryStorage(host, "Test Person", "Test Phone", "bae-test-library")
            }
        val fixtureFile = File(folder.root, "library.json").apply { writeText(fixture) }
        val bugs = BugReports()
        val handle =
            LibraryOpenProgress(BridgeLibraryOpening(host), scope, bugs).use { progress ->
                initAppOnFixture(libraryId, false, fixtureFile.absolutePath, host, progress.opening)
            }
        val counted = wrapHandle(waits.counting(handle))
        val started = runBlocking { SessionStartSubscriptions.start(counted) }
        session =
            testSession(
                libraryId = libraryId,
                appHandle = counted,
                diagnostics = diagnostics,
                stores = started.stores(),
                scope = scope,
                bugs = bugs,
                errors = LocaleErrorDisplays(context),
            )
        session.wireUp(scope, started)
        awaitSync(handle)
    }

    override fun close() {
        session.disposeOnMain(scope)
        scope.cancel()
        host.close()
        diagnostics.close()
        assertEquals(emptyList<String>(), coreBugs)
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
