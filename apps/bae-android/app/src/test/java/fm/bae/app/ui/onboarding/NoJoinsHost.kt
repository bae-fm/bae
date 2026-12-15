package fm.bae.app.ui.onboarding

import fm.bae.app.playback.unfaked
import uniffi.bae_bridge.BridgeBootstrapResult
import uniffi.bae_bridge.BridgeDeviceReset
import uniffi.bae_bridge.BridgeJoinControl
import uniffi.bae_bridge.BridgeLibraryClosing
import uniffi.bae_bridge.BridgeLibraryListing
import uniffi.bae_bridge.BridgeLibraryOpening
import uniffi.bae_bridge.BridgeLibraryRemoval
import uniffi.bae_bridge.BridgeLibrarySetup
import uniffi.bae_bridge.BridgeS3Credentials
import uniffi.bae_bridge.BridgeSavedRestoreCode
import uniffi.bae_bridge.BridgeSavedRestoreListing
import uniffi.bae_bridge.BridgeTestState
import uniffi.bae_bridge.BridgeUnfinishedJoin
import uniffi.bae_bridge.BridgeUnfinishedRemoval
import uniffi.bae_bridge.BridgeUnfinishedRestore
import uniffi.bae_bridge.OpenedLibrary
import uniffi.bae_bridge_settings.BridgeSavePreset
import uniffi.bae_bridge_shared.BridgeCancellation
import uniffi.bae_bridge_shared.BridgeLibraryStanding
import uniffi.bae_bridge_shared.BridgeReplacedBy
import uniffi.bae_bridge_shared.BridgeStorageLocation

/**
 * A device with no join or restore under way and no restore codes saved on
 * it; opening the code field and going back call no other core.
 */
internal open class NoJoinsHost : EditionFakeBridgeHost() {
    override suspend fun unfinishedJoins(): List<BridgeUnfinishedJoin> = emptyList()

    override suspend fun unfinishedJoinFor(libraryId: String): BridgeUnfinishedJoin? = null

    override suspend fun unfinishedRestores(): List<BridgeUnfinishedRestore> = emptyList()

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

    override suspend fun finishRemovals(setup: BridgeLibrarySetup) {
        unfaked("finishRemovals")
    }

    override suspend fun flushDiagnostics() {
        unfaked("flushDiagnostics")
    }

    override suspend fun listLibraries(): BridgeLibraryListing = unfaked("listLibraries")

    override suspend fun libraryStanding(libraryId: String): BridgeLibraryStanding = unfaked("libraryStanding")

    override suspend fun removeUnopenableLibrary(
        libraryId: String,
        closing: BridgeLibraryClosing?,
    ): BridgeLibraryRemoval = unfaked("removeUnopenableLibrary")

    override suspend fun finishDeletion(
        libraryId: String,
        closing: BridgeLibraryClosing?,
    ): BridgeLibraryRemoval = unfaked("finishDeletion")

    override suspend fun unfinishedRemoval(): BridgeUnfinishedRemoval? = unfaked("unfinishedRemoval")

    override suspend fun unsentBeforeRemoval(
        libraryId: String,
        opening: BridgeLibraryOpening,
    ): Boolean = unfaked("unsentBeforeRemoval")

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

    override fun prepareDeviceReset(
        libraryId: String,
        deviceName: String,
    ): BridgeDeviceReset = unfaked("prepareDeviceReset")

    override fun newSavePreset(
        existing: List<BridgeSavePreset>,
        zeroDigit: String,
    ): BridgeSavePreset = unfaked("newSavePreset")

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

    override suspend fun resumeReplacement(
        libraryId: String,
        by: BridgeReplacedBy,
        setup: BridgeLibrarySetup,
        cancellation: BridgeCancellation,
    ): BridgeBootstrapResult = unfaked("resumeReplacement")

    override suspend fun finishResetSignedIn(
        libraryId: String,
        setup: BridgeLibrarySetup,
        cancellation: BridgeCancellation,
    ): BridgeBootstrapResult = unfaked("finishResetSignedIn")

    override suspend fun resumeRestore(
        restore: BridgeUnfinishedRestore,
        setup: BridgeLibrarySetup,
        cancellation: BridgeCancellation,
    ): BridgeBootstrapResult = unfaked("resumeRestore")

    override suspend fun copyTestState(): BridgeTestState = unfaked("copyTestState")

    override suspend fun restoreTestState(state: BridgeTestState) {
        unfaked("restoreTestState")
    }

    override fun useTestDropbox(
        tokenEndpoint: String,
        account: String?,
    ): BridgeStorageLocation = unfaked("useTestDropbox")

    override suspend fun setTestDropboxAcceptsWrites(accepts: Boolean) {
        unfaked("setTestDropboxAcceptsWrites")
    }

    override suspend fun resumeJoin(
        join: BridgeUnfinishedJoin,
        setup: BridgeLibrarySetup,
        control: BridgeJoinControl,
    ): BridgeBootstrapResult = unfaked("resumeJoin")
}
