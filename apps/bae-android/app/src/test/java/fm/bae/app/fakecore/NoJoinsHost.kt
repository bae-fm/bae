package fm.bae.app.fakecore

import uniffi.bae_bridge.BridgeBeforeRemoval
import uniffi.bae_bridge.BridgeBootstrapResult
import uniffi.bae_bridge.BridgeJoinControl
import uniffi.bae_bridge.BridgeLibraryClosing
import uniffi.bae_bridge.BridgeLibraryListing
import uniffi.bae_bridge.BridgeLibraryLoading
import uniffi.bae_bridge.BridgeLibraryOpening
import uniffi.bae_bridge.BridgeLibraryRemoval
import uniffi.bae_bridge.BridgeLibrarySetup
import uniffi.bae_bridge.BridgeOpened
import uniffi.bae_bridge.BridgePreparedLibrary
import uniffi.bae_bridge.BridgeS3Credentials
import uniffi.bae_bridge.BridgeSavedRestoreCode
import uniffi.bae_bridge.BridgeSavedRestoreListing
import uniffi.bae_bridge.BridgeStartup
import uniffi.bae_bridge.BridgeTestLaunch
import uniffi.bae_bridge.BridgeTestState
import uniffi.bae_bridge.BridgeUnfinishedJoin
import uniffi.bae_bridge.BridgeUnfinishedRestore
import uniffi.bae_bridge.BridgeUnfinishedSetup
import uniffi.bae_bridge.LocalNetworkRefusedSubscription
import uniffi.bae_bridge.OpenedLibrary
import uniffi.bae_bridge_shared.BridgeCancellation
import uniffi.bae_bridge_shared.BridgeLibraryStanding

/**
 * A device with no join or restore under way and no restore codes saved on
 * it; opening the code field and going back call no other core.
 */
internal open class NoJoinsHost : EditionFakeBridgeHost() {
    override fun cameToFront() {
        unfaked("cameToFront")
    }

    override fun subscribeLocalNetworkRefused(): LocalNetworkRefusedSubscription = unfaked("subscribeLocalNetworkRefused")

    override suspend fun unfinishedSetup(libraryId: String?): BridgeUnfinishedSetup? = null

    override suspend fun unfinishedJoinFor(libraryId: String): BridgeUnfinishedJoin? = null

    override suspend fun discardUnfinishedInstallation(libraryId: String) {
        unfaked("discardUnfinishedInstallation")
    }

    override suspend fun savedRestoreCodes(): BridgeSavedRestoreListing =
        BridgeSavedRestoreListing(entries = emptyList(), hasEntries = false)

    override suspend fun createLibrary(
        name: String?,
        creatorName: String,
        deviceName: String,
        setup: BridgeLibrarySetup,
    ): OpenedLibrary = unfaked("createLibrary")

    override suspend fun finishRemovals(setup: BridgeLibrarySetup): BridgeLibraryRemoval = unfaked("finishRemovals")

    override suspend fun listLibraries(): BridgeLibraryListing = unfaked("listLibraries")

    override suspend fun libraryStanding(libraryId: String): BridgeLibraryStanding = unfaked("libraryStanding")

    override suspend fun removeClosedLibrary(
        libraryId: String,
        opening: BridgeLibraryOpening,
        closing: BridgeLibraryClosing,
    ): BridgeLibraryRemoval = unfaked("removeClosedLibrary")

    override suspend fun removeUnopenableLibrary(
        libraryId: String,
        closing: BridgeLibraryClosing?,
    ): BridgeLibraryRemoval = unfaked("removeUnopenableLibrary")

    override suspend fun finishDeletion(
        libraryId: String,
        closing: BridgeLibraryClosing?,
    ): BridgeLibraryRemoval = unfaked("finishDeletion")

    override suspend fun beforeRemoval(
        libraryId: String,
        opening: BridgeLibraryOpening,
    ): BridgeBeforeRemoval = unfaked("beforeRemoval")

    override suspend fun forgetSavedRestoreCode(libraryId: String) {
        unfaked("forgetSavedRestoreCode")
    }

    override suspend fun joinWithInvite(
        code: String,
        name: String,
        deviceName: String,
        setup: BridgeLibrarySetup,
        control: BridgeJoinControl,
    ): BridgeBootstrapResult = unfaked("joinWithInvite")

    override suspend fun joinWithPairing(
        code: String,
        credentials: BridgeS3Credentials?,
        deviceName: String,
        setup: BridgeLibrarySetup,
        control: BridgeJoinControl,
    ): BridgeBootstrapResult = unfaked("joinWithPairing")

    override suspend fun resetDevice(
        libraryId: String,
        deviceName: String,
        setup: BridgeLibrarySetup,
    ): BridgePreparedLibrary = unfaked("resetDevice")

    override suspend fun resetDeviceSignedIn(
        libraryId: String,
        deviceName: String,
        setup: BridgeLibrarySetup,
        cancellation: BridgeCancellation,
    ): BridgePreparedLibrary = unfaked("resetDeviceSignedIn")

    override suspend fun restoreFromCode(
        code: String,
        credentials: BridgeS3Credentials?,
        deviceName: String,
        setup: BridgeLibrarySetup,
        cancellation: BridgeCancellation,
    ): BridgeBootstrapResult = unfaked("restoreFromCode")

    override suspend fun restoreFromSavedCode(
        saved: BridgeSavedRestoreCode,
        credentials: BridgeS3Credentials?,
        deviceName: String,
        setup: BridgeLibrarySetup,
        cancellation: BridgeCancellation,
    ): BridgeBootstrapResult = unfaked("restoreFromSavedCode")

    override suspend fun restoreReplacingDevice(
        libraryId: String,
        code: String,
        credentials: BridgeS3Credentials?,
        deviceName: String,
        setup: BridgeLibrarySetup,
        opening: BridgeLibraryOpening,
        cancellation: BridgeCancellation,
    ): BridgeBootstrapResult = unfaked("restoreReplacingDevice")

    override suspend fun startApp(
        restorePlayback: Boolean,
        loading: BridgeLibraryLoading,
        cancellation: BridgeCancellation,
    ): BridgeStartup = unfaked("startApp")

    override suspend fun openLibrary(
        libraryId: String,
        restorePlayback: Boolean,
        loading: BridgeLibraryLoading,
        cancellation: BridgeCancellation,
    ): BridgeOpened = unfaked("openLibrary")

    override suspend fun finishResetSignedIn(
        libraryId: String,
        restorePlayback: Boolean,
        loading: BridgeLibraryLoading,
        cancellation: BridgeCancellation,
    ): BridgeOpened = unfaked("finishResetSignedIn")

    override suspend fun resumeRestore(
        restore: BridgeUnfinishedRestore,
        setup: BridgeLibrarySetup,
        cancellation: BridgeCancellation,
    ): BridgeBootstrapResult = unfaked("resumeRestore")

    override fun setTestLaunch(launch: BridgeTestLaunch) {
        unfaked("setTestLaunch")
    }

    override suspend fun copyTestState(): BridgeTestState = unfaked("copyTestState")

    override suspend fun restoreTestState(state: BridgeTestState) {
        unfaked("restoreTestState")
    }

    override suspend fun resumeJoin(
        join: BridgeUnfinishedJoin,
        setup: BridgeLibrarySetup,
        control: BridgeJoinControl,
    ): BridgeBootstrapResult = unfaked("resumeJoin")
}
