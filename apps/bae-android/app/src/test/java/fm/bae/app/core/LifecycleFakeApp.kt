package fm.bae.app.core

import fm.bae.app.BridgeFixtures
import fm.bae.app.FakeCoreTestApp
import fm.bae.app.RUN_LIBRARY
import fm.bae.app.SECOND_LIBRARY
import fm.bae.app.fakecore.FakeCoreState
import fm.bae.app.fakecore.FakeLibraryLifecycle
import fm.bae.app.fakecore.RunLibrary
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException

internal const val RUN_LIBRARY_ID = "run-library"
internal const val SECOND_LIBRARY_ID = "second-library"

open class LifecycleFakeApp : FakeCoreTestApp() {
    internal lateinit var device: FakeLibraryLifecycle
        private set

    override val core: FakeCoreState
        get() =
            FakeCoreState(listOf(BridgeFixtures.library(RUN_LIBRARY_ID, RUN_LIBRARY))) { _, line ->
                RunLibrary.handle(line)
            }

    internal override fun fakeHost(state: FakeCoreState): FakeLibraryLifecycle =
        FakeLibraryLifecycle(state.libraries, answerLine).also { device = it }
}

open class TwoLibrariesFakeApp : LifecycleFakeApp() {
    internal open val secondHasStorage: Boolean get() = true

    override val core: FakeCoreState
        get() {
            val first = BridgeFixtures.library(RUN_LIBRARY_ID, RUN_LIBRARY).copy(isActive = true)
            val second =
                if (secondHasStorage) {
                    BridgeFixtures.library(SECOND_LIBRARY_ID, SECOND_LIBRARY)
                } else {
                    FakeCoreState.deviceLibrary(SECOND_LIBRARY_ID, SECOND_LIBRARY)
                }
            return FakeCoreState(listOf(first, second)) { id, line ->
                when (id) {
                    RUN_LIBRARY_ID -> RunLibrary.handle(line)
                    SECOND_LIBRARY_ID -> FakeCoreState.openedHandle(line, emptyList(), emptyMap())
                    else -> error("the device has no fixture for $id")
                }
            }
        }
}

class LocalSecondLibraryFakeApp : TwoLibrariesFakeApp() {
    override val secondHasStorage: Boolean get() = false
}

class FailedListingFakeApp : LifecycleFakeApp() {
    override fun fakeHost(state: FakeCoreState): FakeLibraryLifecycle =
        super.fakeHost(state).also {
            it.listingFailure =
                BridgeException.Diagnostic(BridgeErrorCategory.KeyringLocked, "keychain refused the read")
        }
}

abstract class LifecycleInteraction : InteractionOnFake() {
    internal val device get() = (compose.activity.application as LifecycleFakeApp).device
}
