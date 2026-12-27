package fm.bae.app.ui.welcome

import android.app.Application
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.fakecore.FakeSavedRestoreCode
import fm.bae.app.ui.TestTheme
import fm.bae.fastvalues.LatestStream
import fm.bae.fastvalues.only
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeCodeMetadata
import uniffi.bae_bridge.BridgeCodeS3Key
import uniffi.bae_bridge_shared.BridgeBootstrapState
import uniffi.bae_bridge_shared.BridgeBootstrapStatus
import uniffi.bae_bridge_shared.BridgeCloudProvider
import uniffi.bae_bridge_shared.BridgeStorageLocation

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class OnboardingRestoreTextTest {
    @get:Rule
    val compose = createComposeRule()

    private val metadata =
        BridgeCodeMetadata(
            libraryId = "library-1",
            memberId = "member-1",
            provider = BridgeCloudProvider.ONE_DRIVE,
            location =
                BridgeStorageLocation.OneDrive(
                    driveId = "drive-1",
                    folderId = "folder-1",
                    accountLabel = "person@example.com",
                    folderLabel = null,
                ),
            oauthAccess = null,
            s3Key = BridgeCodeS3Key.UNUSED,
        )

    private val restoreOver =
        RestoreOver(
            libraryId = "library-1",
            title = "Restore this library",
            message = "Warning",
            onBack = {},
            start = RestoreOver.Start.CODE,
        )

    private fun restore(entry: CodeEntry) = OnboardingStep.Restore("restore-code", metadata, entry)

    @Test
    fun aRestoreCodeOnANewDeviceAddsThisDevice() {
        compose.setContent { TestTheme { RestoreForm(restore(CodeEntry.NewDevice), null, {}, onBack = {}) } }

        compose.onNodeWithText("Add device").assertIsDisplayed()
        compose.onNodeWithText("Add").assertIsDisplayed()
        compose.onNodeWithText("Restore").assertDoesNotExist()
    }

    @Test
    fun restoringOverThisDevicesCopyStillRestores() {
        compose.setContent { TestTheme { RestoreForm(restore(restoreOver), null, {}, onBack = {}) } }

        compose.onNodeWithText("Restore your library").assertIsDisplayed()
        compose.onNodeWithText("Restore").assertIsDisplayed()
        compose.onNodeWithText("Add").assertDoesNotExist()
    }

    @Test
    fun aSavedRestoreAsksForCredentialsForS3Storage() {
        val info = s3Code(hasS3Credentials = false)
        val saved = SavedRestoreCode(FakeSavedRestoreCode(info), info)
        compose.mainClock.autoAdvance = false
        compose.setContent { TestTheme { SavedRestoreForm(OnboardingStep.RestoreSaved(saved), null, {}, onBack = {}) } }
        compose.mainClock.advanceTimeByFrame()

        compose.onNodeWithText("Enter your credentials for your S3 storage.").assertIsDisplayed()
    }

    @Test
    fun addingThisDeviceHasNoHeadingUnderTheBar() {
        // The spinner animates forever; a frozen clock lets the content settle.
        compose.mainClock.autoAdvance = false
        compose.setContent {
            TestTheme {
                OnboardingProgress(
                    OnboardingStep.Running(
                        restore(CodeEntry.NewDevice),
                        mutableStateOf(BridgeBootstrapState(BridgeBootstrapStatus.Connecting, cancellable = true)),
                        LatestStream.bootstrapSteps().only,
                    ),
                    onCancel = {},
                    onBack = {},
                )
            }
        }

        compose.onNodeWithText("Adding this device").assertDoesNotExist()
    }

    @Test
    fun restoringOverThisDevicesCopySaysRestoringWhileItRuns() {
        compose.mainClock.autoAdvance = false
        compose.setContent {
            TestTheme {
                OnboardingProgress(
                    OnboardingStep.Running(
                        restore(restoreOver),
                        mutableStateOf(BridgeBootstrapState(BridgeBootstrapStatus.Connecting, cancellable = true)),
                        LatestStream.bootstrapSteps().only,
                    ),
                    onCancel = {},
                    onBack = {},
                )
            }
        }

        compose.onNodeWithText("Restoring your library").assertIsDisplayed()
    }
}
