package fm.bae.app.core

import fm.bae.app.BridgeFixtures
import fm.bae.app.FakeCoreTestApp
import fm.bae.app.RUN_LIBRARY
import fm.bae.app.fakecore.AnswerLine
import fm.bae.app.fakecore.FakeAppHandle
import fm.bae.app.fakecore.FakeCoreState
import fm.bae.app.fakecore.FakeWelcomeHost
import fm.bae.app.fakecore.RunLibrary
import uniffi.bae_bridge.BridgeCodeS3Key
import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeLibraryState
import uniffi.bae_bridge.BridgeSavedRestoreCodeInfo
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeReplacedBy
import uniffi.bae_bridge_shared.BridgeStorageFailure
import uniffi.bae_bridge_shared.BridgeStorageLocation

private val codeStorage = BridgeStorageLocation.S3("bucket", "region", null, null)

open class WelcomeFakeApp : FakeCoreTestApp() {
    internal lateinit var device: FakeWelcomeHost
        private set

    internal open val bootstrapped: BridgeLibrary get() =
        BridgeFixtures
            .library(
                CODE_LIBRARY_ID,
                INVITED_LIBRARY,
            ).copy(state = BridgeLibraryState.Openable(codeStorage))
    internal open val installed: List<BridgeLibrary> get() = emptyList()
    internal open val saved: List<BridgeSavedRestoreCodeInfo> get() = emptyList()
    internal open val unfinishedRestore: BridgeException? get() = null

    override val core: FakeCoreState get() =
        FakeCoreState(installed) { id, line ->
            check(id == bootstrapped.id) { "the device has no fixture for $id" }
            opened(line)
        }

    internal open fun opened(line: AnswerLine): FakeAppHandle = FakeCoreState.openedHandle(line, emptyList(), emptyMap())

    override fun fakeHost(state: FakeCoreState): FakeWelcomeHost =
        FakeWelcomeHost(state.libraries, bootstrapped, saved, unfinishedRestore).also { device = it }
}

class SavedCodeFakeApp : WelcomeFakeApp() {
    override val bootstrapped get() = super.bootstrapped.copy(name = RUN_LIBRARY)

    override val saved: List<BridgeSavedRestoreCodeInfo>
        get() =
            listOf(
                BridgeSavedRestoreCodeInfo(
                    name = RUN_LIBRARY,
                    libraryId = CODE_LIBRARY_ID,
                    location = codeStorage,
                    oauthAccess = null,
                    s3Key = BridgeCodeS3Key.HELD,
                ),
            )

    override fun opened(line: AnswerLine): FakeAppHandle = RunLibrary.handle(line)
}

class UnfinishedRestoreFakeApp : WelcomeFakeApp() {
    override val bootstrapped get() = super.bootstrapped.copy(name = RUN_LIBRARY)

    override val installed: List<BridgeLibrary>
        get() =
            listOf(
                bootstrapped.copy(
                    state = BridgeLibraryState.ReplacementUnfinished(BridgeReplacedBy.RESTORE, "core.error.replacement_unfinished.restore"),
                ),
            )

    override val unfinishedRestore =
        BridgeException.Diagnostic(BridgeErrorCategory.Storage(BridgeStorageFailure.File), "could not replace library files")

    override fun opened(line: AnswerLine): FakeAppHandle = RunLibrary.handle(line)
}

abstract class WelcomeInteraction : InteractionOnFake() {
    internal val device get() = (compose.activity.application as WelcomeFakeApp).device
}
