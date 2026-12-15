package fm.bae.app.fakecore

import fm.bae.app.OpenLibraryHandle
import fm.bae.app.session.LibraryOpener
import fm.bae.app.session.OpenedApp
import uniffi.bae_bridge.AppHandleInterface
import uniffi.bae_bridge.BridgeHostInterface
import uniffi.bae_bridge.BridgeLibraryClosing
import uniffi.bae_bridge.BridgeLibraryListing
import uniffi.bae_bridge.BridgeLibraryOpening
import uniffi.bae_bridge.BridgeLibrarySetup
import uniffi.bae_bridge.FastValueStream
import uniffi.bae_bridge.NoHandle
import uniffi.bae_bridge.OpenedLibrary

/**
 * What opens the libraries of a device over a fake core: [device] lists them, [open] gives the handle of the one the
 * app opens, and each suspending call of the host and of that handle owes its answer to [line].
 */
internal class FakeLibraryOpener(
    private val device: FakeBridgeHost,
    private val line: AnswerLine,
    private val open: (libraryId: String) -> OpenLibraryHandle,
) : LibraryOpener {
    override val host: BridgeHostInterface = line.owing(BridgeHostInterface::class.java, device)

    override fun newOpening(): BridgeLibraryOpening = FakeLibraryOpening()

    override fun newClosing(): BridgeLibraryClosing = FakeLibraryClosing()

    override fun newSetup(): BridgeLibrarySetup = FakeLibrarySetup()

    override fun newCancellation() = FakeBridgeCancellation()

    override suspend fun initialLibraries(): BridgeLibraryListing = host.listLibraries()

    override fun open(
        libraryId: String,
        restorePlayback: Boolean,
        opening: BridgeLibraryOpening,
    ): OpenedApp {
        device.openLibraryId = libraryId
        return FakeOpenedApp(open(libraryId), line)
    }

    override fun openToRemove(
        libraryId: String,
        opening: BridgeLibraryOpening,
    ): OpenedApp = open(libraryId, false, opening)

    override fun open(
        library: OpenedLibrary,
        restorePlayback: Boolean,
    ): OpenedApp = unfaked("opening the library of a restore, a join or a reset")
}

private class FakeOpenedApp(
    private val handle: OpenLibraryHandle,
    private val line: AnswerLine,
) : OpenedApp {
    override val raw: AppHandleInterface get() = handle

    override fun forSession(): OpenLibraryHandle = OwingHandle(handle, line)

    override fun close() = handle.close()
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
internal class FakeLibrarySetup : BridgeLibrarySetup(NoHandle) {
    override fun feedSetupSteps(): FastValueStream = FakeFastValueStream()

    override fun close() {}
}
