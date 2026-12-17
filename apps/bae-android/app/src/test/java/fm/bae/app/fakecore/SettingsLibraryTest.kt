package fm.bae.app.fakecore

import fm.bae.app.BaeRobolectricTestRunner
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_settings.BridgeAdminChangePlace
import uniffi.bae_bridge_settings.BridgeMemberAccess
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class SettingsLibraryTest {
    @Test
    fun dismissingTheSameFinishedChangeTwiceReportsAnInternalError() =
        runTest {
            val line = AnswerLine().also { it.release() }
            val settings = SettingsLibraryReads(line, BridgeMemberAccess.S3AccessKey(SettingsLibrary.ACCESS_KEY))
            val place = BridgeAdminChangePlace.Library
            settings.renameLibrary("First name")
            settings.renameLibrary("Second name")

            settings.subscribeAdminChanges(place).use { changes ->
                val (first, second) = changes.next().changes
                settings.acknowledgeAdminChange(first.operation)
                val remaining = changes.next()
                assertEquals(listOf(second), remaining.changes)

                try {
                    settings.acknowledgeAdminChange(first.operation)
                    error("The fake accepted the second dismissal.")
                } catch (error: BridgeException.Diagnostic) {
                    assertEquals(BridgeErrorCategory.Internal, error.category)
                }

                settings.subscribeAdminChanges(place).use { assertEquals(remaining, it.next()) }
                assertEquals(
                    listOf(
                        SettingsCall.LibraryName("First name"),
                        SettingsCall.LibraryName("Second name"),
                        SettingsCall.Acknowledge(first.operation),
                        SettingsCall.Acknowledge(first.operation),
                    ),
                    settings.calls,
                )
            }
        }
}
