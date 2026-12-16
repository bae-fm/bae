package fm.bae.app

import android.os.Looper
import fm.bae.app.data.CastStore
import fm.bae.app.data.ConfigStore
import fm.bae.app.data.DownloadStore
import fm.bae.app.data.OpenLibraryStores
import fm.bae.app.data.SessionMessages
import fm.bae.app.data.SyncActivityStore
import fm.bae.app.data.SyncStatusStore
import fm.bae.app.fakecore.FakeAppHandle
import fm.bae.app.fakecore.FakeBridgeCancellation
import fm.bae.app.fakecore.FakeDiagnostics
import fm.bae.app.playback.AudioFocus
import fm.bae.app.playback.BaeCorePlayer
import fm.bae.app.playback.PlaybackSystem
import fm.bae.app.session.LibraryImageDispatchers
import fm.bae.app.session.OpenLibrary
import fm.bae.app.session.OpenLibraryRuntime
import fm.bae.app.session.PlaybackService
import fm.bae.app.session.SessionStartSubscriptions
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.async
import kotlinx.coroutines.runBlocking
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf
import uniffi.bae_bridge.BridgeDiagnosticsInterface

/**
 * A library opened over [handle] with fresh stores, as a Robolectric test reads it; [syncStatus] and [syncActivity] are its
 * sync stores. With [waits], the session counts its reads and its calls there, as a debug build's session counts them
 * in the app's.
 */
internal fun openTestLibrary(
    handle: FakeAppHandle,
    syncStatus: SyncStatusStore = SyncStatusStore(),
    syncActivity: SyncActivityStore = SyncActivityStore(),
    waits: CoreWaits? = null,
): OpenLibrary =
    testSession(
        libraryId = "lib-1",
        appHandle = waits?.calls?.counting(handle) ?: handle,
        diagnostics = FakeDiagnostics(),
        stores =
            OpenLibraryStores(
                config = ConfigStore(BridgeFixtures.config(), BridgeFixtures.recordedStorage()),
                syncStatus = syncStatus,
                syncActivity = syncActivity,
                downloads = DownloadStore(BridgeFixtures.downloadCounts(), initialUnmeteredOnly = false),
                cast = CastStore(),
            ),
        scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate + waits.readsContext),
    )

/**
 * The open library [libraryId] over [appHandle] and [stores], as the app builds it, with its work in [scope] and its
 * bugs in [bugs]. Its playback holds the test application's audio focus, and the app is never in the foreground.
 */
internal fun testSession(
    libraryId: String,
    appHandle: OpenLibraryHandle,
    diagnostics: BridgeDiagnosticsInterface,
    stores: OpenLibraryStores,
    scope: CoroutineScope,
    bugs: BugReports = BugReports(),
    errors: ErrorDisplays = NoErrorDisplays,
): OpenLibrary {
    val context = RuntimeEnvironment.getApplication()
    return OpenLibrary(
        libraryId = libraryId,
        appHandle = appHandle,
        diagnostics = diagnostics,
        stores = stores,
        runtime =
            OpenLibraryRuntime(
                playback =
                    BaeCorePlayer(
                        applicationLooper = Looper.getMainLooper(),
                        appHandle = appHandle,
                        system = PlaybackSystem(context, AudioFocus(context), PlaybackService::class.java, { false }),
                        creditLineText = ::plainCreditText,
                        scope = scope,
                    ),
                scope = scope,
                messages = SessionMessages(scope, errors),
                bugs = bugs,
                errors = errors,
                newCancellation = ::FakeBridgeCancellation,
                imageDispatchers = LibraryImageDispatchers(Dispatchers.Main.immediate, Dispatchers.Main.immediate),
            ),
        appContext = context,
    )
}

/**
 * [handle]'s starting subscriptions with the fixtures' values as their first, as the open of [openTestLibrary]'s
 * fresh stores takes them.
 */
internal fun testStartSubscriptions(handle: FakeAppHandle): SessionStartSubscriptions {
    handle.settings.config.deliver(BridgeFixtures.config())
    handle.settings.recordedStorage.deliver(BridgeFixtures.recordedStorage())
    handle.downloadCounts.pulls.deliver(BridgeFixtures.downloadCounts())
    handle.unmeteredOnly.pulls.deliver(false)
    return runBlocking { SessionStartSubscriptions.start(handle) }
}

/**
 * Dispose this library as the app does, on the main thread with its looper running, and return once it has finished.
 * Disposing hands work back to the main thread (the player's close, the widget job's redraw).
 */
internal fun OpenLibrary.disposeOnMain(scope: CoroutineScope) {
    finishOnMain(scope, "dispose") { dispose(null) }
}

/**
 * Run [work] in [scope] with the main thread's looper running, and return once it has finished, failing the test when
 * it outlasts the hang guard. Work that hands steps back to the main thread waits forever in a test that holds the main
 * thread in `runBlocking`, since only that thread's looper could run them; [what] names the work in the failure.
 */
internal fun <T> finishOnMain(
    scope: CoroutineScope,
    what: String,
    work: suspend CoroutineScope.() -> T,
): T {
    val running = scope.async(block = work)
    val deadline = System.nanoTime() + HANG_GUARD_MS * 1_000_000
    while (!running.isCompleted) {
        check(System.nanoTime() < deadline) { "$what did not finish within the hang guard" }
        shadowOf(Looper.getMainLooper()).idle()
    }
    return runBlocking { running.await() }
}
