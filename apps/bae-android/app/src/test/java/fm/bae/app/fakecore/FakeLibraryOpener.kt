package fm.bae.app.fakecore

import fm.bae.app.LifecycleCallsInFlight
import fm.bae.app.OpenLibraryHandle
import fm.bae.app.session.LibraryOpener
import fm.bae.app.session.OpenedApp
import uniffi.bae_bridge.AppHandleInterface
import uniffi.bae_bridge.BridgeHostInterface
import uniffi.bae_bridge.BridgeJoinControl
import uniffi.bae_bridge.BridgeLibraryClosing
import uniffi.bae_bridge.BridgeLibraryListing
import uniffi.bae_bridge.BridgeLibraryOpening
import uniffi.bae_bridge.BridgeLibraryRemoval
import uniffi.bae_bridge.BridgeLibrarySetup
import uniffi.bae_bridge.FastValueStream
import uniffi.bae_bridge.NoHandle
import uniffi.bae_bridge.OpenedLibrary
import uniffi.bae_bridge.SetupStatesSubscription
import uniffi.bae_bridge_shared.BridgeBootstrapState
import kotlin.coroutines.resume
import kotlin.coroutines.suspendCoroutine

/**
 * What opens the libraries of a device over a fake core: [device] lists them, [open] gives the handle of the one the
 * app opens, and each suspending call of the host and of that handle owes its answer to [line].
 *
 * A close blocks a thread of the app's own and owes [line] nothing, so the test's wait for the app to settle knows of
 * it only from [lifecycle], the app's count of its lifecycle calls. A close that the app doesn't count there fails.
 */
internal class FakeLibraryOpener(
    private val device: FakeBridgeHost,
    private val line: AnswerLine,
    private val lifecycle: LifecycleCallsInFlight,
    private val open: (libraryId: String) -> OpenLibraryHandle,
) : LibraryOpener {
    override val host: BridgeHostInterface =
        object : BridgeHostInterface by line.owing(BridgeHostInterface::class.java, device) {
            // Can throw a bridge error before it returns, which a proxy would wrap: a proxy rethrows only what its
            // interface declares, and the bindings' interface declares nothing.
            override fun prepareDeviceReset(
                libraryId: String,
                deviceName: String,
            ) = device.prepareDeviceReset(libraryId, deviceName)
        }

    override fun newOpening(): BridgeLibraryOpening = FakeLibraryOpening()

    override fun newClosing(): BridgeLibraryClosing = FakeLibraryClosing()

    override fun newSetup(): BridgeLibrarySetup = FakeLibrarySetup(line)

    override fun newCancellation() = FakeBridgeCancellation()

    override fun newJoinControl(): BridgeJoinControl = device.newJoinControl()

    override suspend fun initialLibraries(): BridgeLibraryListing = host.listLibraries()

    override fun open(
        libraryId: String,
        restorePlayback: Boolean,
        opening: BridgeLibraryOpening,
    ): OpenedApp {
        device.opening(libraryId, restorePlayback)
        return session(libraryId)
    }

    override suspend fun removeClosedLibrary(
        libraryId: String,
        opening: BridgeLibraryOpening,
        closing: BridgeLibraryClosing,
    ): BridgeLibraryRemoval =
        line.answerCall("removeClosedLibrary", listOf(libraryId)) {
            device.opening(libraryId, restorePlayback = false)
            device.opened(libraryId)
            device.removeOpenedLibrary(libraryId)
        }

    override fun open(
        library: OpenedLibrary,
        restorePlayback: Boolean,
    ): OpenedApp {
        check(library is FakeOpenedLibrary) { "the fake opener needs a prepared fake library" }
        val libraryId = library.libraryId()
        device.openingPrepared(libraryId, restorePlayback)
        return session(libraryId)
    }

    private fun session(libraryId: String): OpenedApp {
        val handle = open(libraryId)
        val owing = OwingHandle(handle, line)
        val session =
            object : OpenLibraryHandle by owing {
                override fun closeLibrary(closing: BridgeLibraryClosing?) {
                    check(lifecycle.running.isNotEmpty()) {
                        "the app closes $libraryId without counting the close, so a test would not wait for it"
                    }
                    owing.closeLibrary(closing)
                    device.closed(libraryId)
                }

                override fun close() {
                    owing.close()
                    device.released(libraryId)
                }
            }
        device.opened(libraryId)
        return FakeOpenedApp(handle, session)
    }
}

private class FakeOpenedApp(
    override val raw: AppHandleInterface,
    private val session: OpenLibraryHandle,
) : OpenedApp {
    override fun forSession(): OpenLibraryHandle = session
}

/** A bootstrap result whose open uses the fake's handle for this library. */
internal class FakeOpenedLibrary(
    private val id: String,
) : OpenedLibrary(NoHandle) {
    override fun libraryId(): String = id
}

/** An open that writes its steps nowhere. */
internal class FakeLibraryOpening : BridgeLibraryOpening(NoHandle) {
    override fun feedOpenSteps(): FastValueStream = FakeFastValueStream()

    override fun close() {}
}

/** A close that writes its steps nowhere. */
internal class FakeLibraryClosing : BridgeLibraryClosing(NoHandle) {
    override fun feedClosingSteps(): FastValueStream = FakeFastValueStream()

    override fun close() {}
}

/** A setup with no Rust object behind it, which writes its steps nowhere; a test that follows its states fakes them. */
internal class FakeLibrarySetup(
    private val line: AnswerLine? = null,
) : BridgeLibrarySetup(NoHandle) {
    val states = PullChannel<BridgeBootstrapState>(line)

    override fun subscribeStates(): SetupStatesSubscription =
        object : SetupStatesSubscription(NoHandle) {
            override suspend fun next(): BridgeBootstrapState = states.next()

            override suspend fun cancel() {
                states.cancel()
                line?.let { answers ->
                    suspendCoroutine { caller ->
                        answers.owedByCall("cancelSetupStates", emptyList()) { caller.resume(Unit) }
                    }
                }
            }
        }

    override fun feedSetupSteps(): FastValueStream = FakeFastValueStream()

    override fun close() {}
}
