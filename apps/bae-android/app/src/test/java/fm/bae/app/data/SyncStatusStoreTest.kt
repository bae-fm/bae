package fm.bae.app.data

import fm.bae.app.BridgeFixtures
import fm.bae.app.DisplayError
import fm.bae.app.ErrorDisplays
import org.junit.Assert.assertEquals
import org.junit.Test
import uniffi.bae_bridge_playback.BridgePlaybackErrorReason
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeMessage
import uniffi.bae_bridge_shared.BridgePlayOutcome
import uniffi.bae_bridge_shared.BridgeSyncFix
import uniffi.bae_bridge_shared.BridgeSyncShown
import uniffi.bae_bridge_shared.BridgeSyncTone
import uniffi.bae_bridge_sync.BridgeSyncRetryOutcome
import uniffi.bae_bridge_sync.BridgeSyncStatusSnapshot
import uniffi.bae_bridge_sync.BridgeUndoneStorageSetup

class SyncStatusStoreTest {
    private val errors =
        object : ErrorDisplays {
            override fun display(reason: BridgePlaybackErrorReason): DisplayError = error("no playback failure shows here")

            override fun display(error: BridgeException) = DisplayError("line for $error", "detail of $error")

            override fun display(outcome: BridgeSyncRetryOutcome): DisplayError? = null

            override fun display(outcome: BridgePlayOutcome): DisplayError? = null
        }

    private val synced = shownAs("core.sync.synced", BridgeSyncTone.SUCCESS)

    /** The state, its fix and its time are core's, and reach the page as read. */
    @Test
    fun theStateFollowsEachSnapshot() {
        val sync = SyncStatusStore()
        val signedOut =
            BridgeSyncShown(
                status = BridgeMessage("core.sync.status.signed_out_dropbox", emptyList()),
                shortStatus = BridgeMessage("core.sync.status.signed_out", emptyList()),
                tone = BridgeSyncTone.WARNING,
                cause = null,
                fix = BridgeSyncFix.SignIn(uniffi.bae_bridge_shared.BridgeCloudProvider.DROPBOX),
                lastSynced = java.time.Instant.EPOCH,
            )
        assertEquals(SyncLine.Checking, sync.line.value)

        sync.apply(status(synced), errors)
        assertEquals(SyncLine.Read(synced), sync.line.value)

        sync.apply(status(signedOut), errors)
        assertEquals(SyncLine.Read(signedOut), sync.line.value)
    }

    @Test
    fun aFailedReadShowsUnreadableUntilTheNextRead() {
        val sync = SyncStatusStore()

        sync.fail()
        assertEquals(SyncLine.Unreadable, sync.line.value)

        sync.apply(status(synced), errors)
        assertEquals(SyncLine.Read(synced), sync.line.value)
    }

    /** A setup that ended undone shows why with the operation that dismisses it. */
    @Test
    fun anUndoneStorageSetupShowsWhy() {
        val sync = SyncStatusStore()
        val why = BridgeException.Diagnostic(BridgeErrorCategory.StorageSetupUndone, "bae stopped partway")

        sync.apply(status(synced), errors)
        assertEquals(null, sync.undoneSetup.value)

        sync.apply(status(synced).copy(undoneSetup = BridgeUndoneStorageSetup(7, why)), errors)
        assertEquals(UndoneSetup(7, DisplayError("line for $why", "detail of $why")), sync.undoneSetup.value)
    }

    private fun shownAs(
        statusKey: String,
        tone: BridgeSyncTone,
    ) = BridgeSyncShown(
        status = BridgeMessage(statusKey, emptyList()),
        shortStatus = BridgeMessage(statusKey, emptyList()),
        tone = tone,
        cause = null,
        fix = null,
        lastSynced = null,
    )

    private fun status(shown: BridgeSyncShown) =
        BridgeSyncStatusSnapshot(
            shown = shown,
            setupRunning = false,
            cloudHome = BridgeFixtures.recordedCloudHome,
            undoneSetup = null,
        )
}
