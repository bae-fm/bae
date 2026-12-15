package fm.bae.app.ui.onboarding

import fm.bae.app.fakecore.NoJoinsHost
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.awaitCancellation
import uniffi.bae_bridge.BridgeBootstrapResult
import uniffi.bae_bridge.BridgeLibrarySetup
import uniffi.bae_bridge.BridgeS3Credentials
import uniffi.bae_bridge.BridgeSavedRestoreCode
import uniffi.bae_bridge.BridgeSavedRestoreCodeInfo
import uniffi.bae_bridge.BridgeSavedRestoreEntry
import uniffi.bae_bridge.BridgeSavedRestoreListing
import uniffi.bae_bridge.BridgeUnreadableSavedCode
import uniffi.bae_bridge.NoHandle
import uniffi.bae_bridge_shared.BridgeCancellation
import uniffi.bae_bridge_shared.BridgeDropboxAccess
import uniffi.bae_bridge_shared.BridgeDropboxLocation
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeOAuthAccess
import uniffi.bae_bridge_shared.BridgeStorageLocation

/** A saved code with no Rust object behind it: it answers [info] itself. */
internal class FakeSavedRestoreCode(
    private val fixture: BridgeSavedRestoreCodeInfo,
) : BridgeSavedRestoreCode(NoHandle) {
    override fun info(): BridgeSavedRestoreCodeInfo = fixture
}

/** A Dropbox library's saved code, which restores after the person signs in. */
internal val dropboxCode =
    BridgeSavedRestoreCodeInfo(
        name = "Home Library",
        libraryId = "saved-dropbox",
        location = BridgeStorageLocation.Dropbox(BridgeDropboxLocation.AppFolder, accountLabel = "ana@example.com", folderLabel = null),
        oauthAccess = BridgeOAuthAccess.Dropbox(BridgeDropboxAccess.APP_FOLDER),
        hasS3Credentials = false,
    )

/** An S3 library's saved code, with its access key saved beside it or not. */
internal fun s3Code(hasS3Credentials: Boolean) =
    BridgeSavedRestoreCodeInfo(
        name = "Home Library",
        libraryId = "saved-s3",
        location =
            BridgeStorageLocation.S3(
                bucket = "music-library",
                region = "us-east-1",
                endpoint = "storage.example.com",
                profile = null,
            ),
        oauthAccess = null,
        hasS3Credentials = hasS3Credentials,
    )

/** An entry saved in a format bae can't read. */
internal const val UNREADABLE_LIBRARY = "6f1c2a9e-4b7d-4e2a-9c3f-2d8e5b1a7c40"

/**
 * This phone's Block Store as onboarding reads, deletes and restores from it:
 * [readable] codes, then [unreadable] entries. A restore from a saved code is
 * recorded and runs until the test ends, unless [savedCodeGone] says the code
 * was deleted since it was listed.
 */
internal class SavedCodesHost(
    readable: List<BridgeSavedRestoreCodeInfo>,
    unreadable: List<String> = emptyList(),
) : NoJoinsHost() {
    private val readable = readable.toMutableList()
    private val unreadable = unreadable.toMutableList()
    val forgotten = mutableListOf<String>()
    val restored = mutableListOf<Pair<String, BridgeS3Credentials?>>()

    /** Refuse reads, as a Block Store Google Play services can't reach would. */
    var refuseReads = false

    /** Refuse deletes, leaving every entry in place. */
    var refuseDeletes = false

    /** Holds each delete until it completes, when set. */
    var deleteGate: CompletableDeferred<Unit>? = null

    /** Answer a restore from a saved code as coven does once the code is gone. */
    var savedCodeGone = false

    override suspend fun savedRestoreCodes(): BridgeSavedRestoreListing {
        if (refuseReads) throw BridgeException.Diagnostic(BridgeErrorCategory.Keyring, "Block Store refused the read")
        val entries =
            readable.map { BridgeSavedRestoreEntry.Readable(FakeSavedRestoreCode(it)) } +
                unreadable.map { BridgeSavedRestoreEntry.Unreadable(it, BridgeUnreadableSavedCode.FORMAT) }
        return BridgeSavedRestoreListing(entries = entries, hasEntries = entries.isNotEmpty())
    }

    override suspend fun forgetSavedRestoreCode(libraryId: String) {
        deleteGate?.await()
        if (refuseDeletes) throw BridgeException.Diagnostic(BridgeErrorCategory.Keyring, "Block Store refused the delete")
        forgotten += libraryId
        readable.removeAll { it.libraryId == libraryId }
        unreadable.remove(libraryId)
    }

    override suspend fun restoreFromSavedCode(
        saved: BridgeSavedRestoreCode,
        credentials: BridgeS3Credentials?,
        deviceName: String,
        setup: BridgeLibrarySetup,
        cancellation: BridgeCancellation,
    ): BridgeBootstrapResult {
        restored += saved.info().libraryId to credentials
        if (savedCodeGone) return BridgeBootstrapResult.SavedCodeRemoved
        awaitCancellation()
    }
}
