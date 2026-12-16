package fm.bae.app.core

import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.fakecore.LifecycleCall
import fm.bae.app.fakecore.RemovalFailure
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeStorageFailure

/** Retry removes the files left after a library left its store. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = TwoLibrariesFakeApp::class, qualifiers = "w411dp-h914dp")
class RemovalIncompleteInteractionTest : LifecycleInteraction() {
    @Test
    fun retryDeletesTheFilesAndOpensTheOtherLibrary() {
        openLibrary()
        compose.reachWelcome()
        val failure = BridgeException.Diagnostic(BridgeErrorCategory.Storage(BridgeStorageFailure.File), "could not delete device files")
        device.removalFailure = RemovalFailure.FilesRemain(failure)
        compose.chooseOnOtherLibrary("Remove…")
        compose.clickText("Remove")
        compose.requireShown("Retry")
        assertEquals(listOf(LifecycleCall.Remove(SECOND_LIBRARY_ID)), device.calls.filterIsInstance<LifecycleCall.Remove>())

        perform(Interaction.RETRY_REMAINING_FILES, { compose.clickText("Retry") }) {
            compose.requireShown(TWELVE_DISC_ALBUM)
            assertEquals(1, device.calls.count { it == LifecycleCall.FinishRemovals })
        }
    }
}
