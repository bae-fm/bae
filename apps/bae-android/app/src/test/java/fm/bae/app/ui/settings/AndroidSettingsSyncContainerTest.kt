package fm.bae.app.ui.settings

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasScrollAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTextInput
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BridgeFixtures
import fm.bae.app.LocalBugReports
import fm.bae.app.NoErrorDisplays
import fm.bae.app.data.SyncLine
import fm.bae.app.data.SyncStatusStore
import fm.bae.app.fakecore.FakeAppHandle
import fm.bae.app.fakecore.FakeSettings
import fm.bae.app.openTestLibrary
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.LocalNowMs
import fm.bae.app.ui.SessionActions
import fm.bae.app.ui.TestTheme
import fm.bae.app.ui.work.WorkCounter
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeLibraryClosing
import uniffi.bae_bridge_settings.BridgeRestoreCodeShare
import uniffi.bae_bridge_shared.BridgeCloudProvider
import uniffi.bae_bridge_shared.BridgeCountdown
import uniffi.bae_bridge_shared.BridgeMessage
import uniffi.bae_bridge_shared.BridgeMessageArg
import uniffi.bae_bridge_shared.BridgeStoredAt
import uniffi.bae_bridge_shared.BridgeSyncCause
import uniffi.bae_bridge_shared.BridgeSyncFix
import uniffi.bae_bridge_shared.BridgeSyncRemoval
import uniffi.bae_bridge_shared.BridgeSyncResetCause
import uniffi.bae_bridge_shared.BridgeSyncShown
import uniffi.bae_bridge_shared.BridgeSyncTone
import uniffi.bae_bridge_sync.BridgeSyncStatusSnapshot
import java.time.Instant

/** The Sync page runs its status's fix as the library's storage takes it. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class AndroidSettingsSyncContainerTest {
    @get:Rule
    val compose = createComposeRule()

    @After
    fun stopCounting() {
        WorkCounter.stop()
    }

    /** Signed out of S3 says the changes stay on the device, and Sign in to S3 opens the S3 key dialog. */
    @Test
    fun signInToS3OpensTheKeyDialog() {
        val session = s3Session(keyNotAccepted)
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(LocalBugReports provides session.bugs) {
                    AndroidSettingsSyncContainer(session = session, actions = actions(), onBack = {})
                }
            }
        }

        compose.onNodeWithText("Your changes stay on this device.").assertExists()
        compose.onNodeWithText("Sign in to S3").performClick()
        compose.onNodeWithText(KEY_MESSAGE).assertExists()
    }

    /** A refused key keeps what the person typed and asks them to check both fields. */
    @Test
    fun aRefusedKeyKeepsWhatThePersonTyped() {
        var sheet by mutableStateOf<S3KeyReplacement.Sheet>(S3KeyReplacement.Sheet.Fields(null))
        compose.setContent { TestTheme { S3KeyDialog(sheet = { sheet }, onSave = { _, _ -> }, onCancel = {}) } }
        compose.onNode(hasSetTextAction() and hasText("Access key ID")).performTextInput("AKIA4EXAMPLENEW")

        sheet = S3KeyReplacement.Sheet.Checking
        compose.onNodeWithText("Checking the key…").assertExists()
        sheet = S3KeyReplacement.Sheet.Fields(S3KeyReplacement.Failure.Refused)

        compose.onNodeWithText("Could not use this key").assertExists()
        compose.onNodeWithText("Check the access key ID and secret access key.").assertExists()
        compose.onNodeWithText("AKIA4EXAMPLENEW").assertExists()
    }

    /** A library on S3 storage whose sync shows [shown], over a handle that only makes its restore code. */
    private fun s3Session(shown: BridgeSyncShown): OpenLibrary {
        val handle =
            object : FakeAppHandle(
                settings =
                    object : FakeSettings() {
                        override suspend fun generateRestoreCode() = restoreCodeShare
                    },
            ) {
                override fun closeLibrary(closing: BridgeLibraryClosing?) = Unit

                override fun close() = Unit
            }
        val status = SyncStatusStore()
        val session = openTestLibrary(handle, status)
        status.apply(
            BridgeSyncStatusSnapshot(
                shown = shown,
                setupRunning = false,
                cloudHome = BridgeFixtures.recordedCloudHome,
                undoneSetup = null,
            ),
            NoErrorDisplays,
        )
        return session
    }

    /** A full disk is worded for a phone: "This device", not "this Mac". */
    @Test
    fun aFullDiskIsWordedForThePhone() {
        val handle =
            object : FakeAppHandle(
                settings =
                    object : FakeSettings() {
                        override suspend fun generateRestoreCode() = restoreCodeShare
                    },
            ) {
                override fun closeLibrary(closing: BridgeLibraryClosing?) = Unit

                override fun close() = Unit
            }
        val status = SyncStatusStore()
        val session = openTestLibrary(handle, status)
        status.apply(
            BridgeSyncStatusSnapshot(
                shown =
                    BridgeSyncShown(
                        status = BridgeMessage("core.sync.failed", emptyList()),
                        shortStatus = BridgeMessage("core.sync.failed", emptyList()),
                        tone = BridgeSyncTone.DANGER,
                        cause = BridgeSyncCause.DeviceDiskFull,
                        fix = null,
                        lastSynced = null,
                    ),
                setupRunning = false,
                cloudHome = BridgeFixtures.recordedCloudHome,
                undoneSetup = null,
            ),
            NoErrorDisplays,
        )
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(LocalBugReports provides session.bugs) {
                    AndroidSettingsSyncContainer(session = session, actions = actions(), onBack = {})
                }
            }
        }

        compose.onNodeWithText("This device is out of space. Free some up and bae will try again.").assertExists()
    }

    /** A sign-out of Dropbox says the changes stay on the phone until the person signs in to Dropbox again. */
    @Test
    fun aSignOutOfDropboxSaysTheChangesStayUntilSignIn() {
        val signedOut =
            BridgeSyncShown(
                status = BridgeMessage("core.sync.status.signed_out_dropbox", emptyList()),
                shortStatus = BridgeMessage("core.sync.status.signed_out", emptyList()),
                tone = BridgeSyncTone.WARNING,
                cause = BridgeSyncCause.SignedOut(BridgeCloudProvider.DROPBOX),
                fix = BridgeSyncFix.SignIn(BridgeCloudProvider.DROPBOX),
                lastSynced = null,
            )
        compose.setContent { TestTheme { AndroidSyncStatus(line = SyncLine.Read(signedOut), onFix = {}) } }

        compose
            .onNodeWithText("Your changes stay on this device until you sign in to Dropbox again.")
            .assertExists()
    }

    /** A wait for a fresh copy says what to do on another device. */
    @Test
    fun aWaitForAFreshCopyIsWordedForThisDevice() {
        assertCauseLine(
            BridgeSyncCause.AwaitingFreshCopy,
            "This device needs a fresh copy of the library from your other devices, so nothing comes in or goes " +
                "out. Open bae on one of them so it can save one.",
        )
    }

    /** An offline device says when syncing goes on. */
    @Test
    fun anOfflineDeviceSaysWhenSyncingResumes() {
        assertCauseLine(BridgeSyncCause.Offline(unsentChanges = false), "Syncing resumes when this device reconnects.")
    }

    /** An offline device with unsent changes says they stay on it. */
    @Test
    fun anOfflineDeviceSaysItsUnsentChangesStay() {
        assertCauseLine(
            BridgeSyncCause.Offline(unsentChanges = true),
            "Syncing resumes when this device reconnects. Your changes stay here until then.",
        )
    }

    /** Lost access to a provider names it. */
    @Test
    fun lostAccessNamesTheProvider() {
        assertCauseLine(
            BridgeSyncCause.NoAccess(BridgeCloudProvider.DROPBOX),
            "This device can no longer reach the library in Dropbox. Ask the person who shared it to give you " +
                "access again.",
        )
    }

    /** Lost access to S3 names S3 storage. */
    @Test
    fun lostAccessToS3NamesS3Storage() {
        assertCauseLine(
            BridgeSyncCause.NoAccess(BridgeCloudProvider.S3),
            "This device can no longer reach the library in S3 storage. Ask the person who shared it to give you " +
                "access again.",
        )
    }

    /** A wrong clock says to set it in Settings. */
    @Test
    fun aWrongClockSaysToSetIt() {
        assertCauseLine(
            BridgeSyncCause.ClockWrong,
            "The storage service refuses this device’s requests because its clock is off. Set the date and time " +
                "automatically in Settings.",
        )
    }

    /** A removed device says to add it again. */
    @Test
    fun aRemovedDeviceSaysToAddItAgain() {
        assertCauseLine(
            BridgeSyncCause.Removed(BridgeSyncRemoval.DEVICE),
            "An admin removed this device from the library, so it no longer syncs. To reconnect, add this device " +
                "from one of your other devices.",
        )
    }

    /** A removed member is told to ask an admin. */
    @Test
    fun aRemovedMemberIsToldToAskAnAdmin() {
        assertCauseLine(
            BridgeSyncCause.Removed(BridgeSyncRemoval.MEMBER),
            "An admin removed you from the library, so this device no longer syncs. To reconnect, ask an admin " +
                "to re-add you.",
        )
    }

    /** Unreadable saved keys say to restart bae. */
    @Test
    fun unreadableKeysSayToRestart() {
        assertCauseLine(
            BridgeSyncCause.DeviceKeysUnreadable,
            "bae could not read its saved keys on this device. Restart bae.",
        )
    }

    /** A device that another copy of bae replaced says so beside the reset. */
    @Test
    fun aReplacedDeviceSaysWhyItNeedsAReset() {
        val replaced =
            BridgeSyncShown(
                status = BridgeMessage("core.sync.status.device_needs_reset", emptyList()),
                shortStatus = BridgeMessage("core.sync.status.device_needs_reset", emptyList()),
                tone = BridgeSyncTone.DANGER,
                cause = BridgeSyncCause.DeviceReplaced,
                fix =
                    BridgeSyncFix.ResetDevice(
                        BridgeSyncResetCause.REPLACED,
                        BridgeStoredAt.Cloud,
                        BridgeMessage("core.sync.reset_from_cloud", emptyList()),
                    ),
                lastSynced = null,
            )
        compose.setContent { TestTheme { AndroidSyncStatus(line = SyncLine.Read(replaced), onFix = {}) } }

        compose.onNodeWithText("Another copy of bae replaced this device in the library.").assertExists()
        compose.onNodeWithText("Reset from cloud…").assertExists()
    }

    /** A provider's wait, whose line counts down to [resumesAtMs]. */
    private fun providersWait(resumesAtMs: Long) =
        BridgeSyncShown(
            status = BridgeMessage("core.sync.status.waiting_to_sync", emptyList()),
            shortStatus = BridgeMessage("core.sync.status.waiting_to_sync", emptyList()),
            tone = BridgeSyncTone.WARNING,
            cause =
                BridgeSyncCause.Message(
                    message =
                        BridgeMessage(
                            "core.sync.cause.provider_wait",
                            listOf(BridgeMessageArg("provider", "Dropbox")),
                        ),
                    countdown =
                        BridgeCountdown(
                            key = "core.sync.cause.provider_wait.countdown",
                            until = Instant.ofEpochMilli(resumesAtMs),
                        ),
                ),
            fix = null,
            lastSynced = null,
        )

    /** The provider's wait says who asked bae to slow down, and the line under it counts down to when sync resumes. */
    @Test
    fun aProvidersWaitCountsDownToWhenSyncResumes() {
        val resumesAtMs = 1_800_000_000_000L
        val waiting = providersWait(resumesAtMs)
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(LocalNowMs provides { resumesAtMs - 41_500L }) {
                    AndroidSyncStatus(line = SyncLine.Read(waiting), onFix = {})
                }
            }
        }

        compose.onNodeWithText("Dropbox asked bae to slow down.").assertExists()
        compose.onNodeWithText("Resuming in 42 seconds.").assertExists()
    }

    @Test
    fun aSecondPassingDrawsTheCountdownWithNoLayout() {
        val resumesAtMs = 1_800_000_000_000L
        var now = resumesAtMs - 42_500L
        // The countdown ticks with a coroutine delay, so the clock moves only as far as the test advances it.
        compose.mainClock.autoAdvance = false
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(LocalNowMs provides { now }) {
                    AndroidSyncStatus(line = SyncLine.Read(providersWait(resumesAtMs)), onFix = {})
                }
            }
        }
        compose.mainClock.advanceTimeByFrame()
        compose.waitForIdle()
        val counter = WorkCounter.start { compose.mainClock.currentTime }

        // The last step loses a digit, so the line's width changes.
        for ((left, seconds) in listOf(41_500L to 42, 9_500L to 10, 8_500L to 9)) {
            now = resumesAtMs - left
            compose.mainClock.advanceTimeBy(1_000L)
            compose.onNodeWithText("Resuming in $seconds seconds.").assertExists()
        }

        assertEquals(emptyMap<String, Int>(), counter.compositions())
        assertEquals(emptySet<String>(), counter.laidOut())
    }

    /** A retry says what did not go through, and the line under it counts down to the next try. */
    @Test
    fun aRetryCountsDownToTheNextTry() {
        val retriesAtMs = 1_800_000_000_000L
        val retrying =
            BridgeSyncShown(
                status = BridgeMessage("core.sync.status.waiting_to_sync", emptyList()),
                shortStatus = BridgeMessage("core.sync.status.waiting_to_sync", emptyList()),
                tone = BridgeSyncTone.WARNING,
                cause =
                    BridgeSyncCause.Message(
                        message =
                            BridgeMessage(
                                "core.sync.cause.retrying",
                                listOf(BridgeMessageArg("provider", "Dropbox")),
                            ),
                        countdown =
                            BridgeCountdown(
                                key = "core.sync.cause.retrying.countdown",
                                until = Instant.ofEpochMilli(retriesAtMs),
                            ),
                    ),
                fix = BridgeSyncFix.RetryNow,
                lastSynced = null,
            )
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(LocalNowMs provides { retriesAtMs - 17_500L }) {
                    AndroidSyncStatus(line = SyncLine.Read(retrying), onFix = {})
                }
            }
        }

        compose.onNodeWithText("Syncing with Dropbox did not go through.").assertExists()
        compose.onNodeWithText("Retrying in 18 seconds.").assertExists()
    }

    /**
     * After another of the person's devices made a new restore code, the status says, before the scan, that the restore
     * discards what this device has not sent, and its Enter restore code button asks the app to close the library for the
     * restore screen.
     */
    @Test
    fun aNewRestoreCodeIsEnteredFromTheStatus() {
        val warning = BridgeMessage("core.sync.restore_device.warning", emptyList())
        val restores = mutableListOf<BridgeMessage>()
        val handle =
            object : FakeAppHandle(
                settings =
                    object : FakeSettings() {
                        override suspend fun generateRestoreCode() = restoreCodeShare
                    },
            ) {
                override fun closeLibrary(closing: BridgeLibraryClosing?) = Unit

                override fun close() = Unit
            }
        val status = SyncStatusStore()
        val session = openTestLibrary(handle, status)
        status.apply(
            BridgeSyncStatusSnapshot(
                shown =
                    BridgeSyncShown(
                        status = BridgeMessage("core.sync.status.new_restore_code", emptyList()),
                        shortStatus = BridgeMessage("core.sync.status.new_restore_code", emptyList()),
                        tone = BridgeSyncTone.WARNING,
                        cause =
                            BridgeSyncCause.EnterNewRestoreCode(
                                madeOn =
                                    BridgeMessage(
                                        "core.sync.cause.new_code_made_on",
                                        listOf(BridgeMessageArg("device", "iPhone")),
                                    ),
                            ),
                        fix = BridgeSyncFix.EnterRestoreCode(warning),
                        lastSynced = null,
                    ),
                setupRunning = false,
                cloudHome = BridgeFixtures.recordedCloudHome,
                undoneSetup = null,
            ),
            NoErrorDisplays,
        )
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(LocalBugReports provides session.bugs) {
                    AndroidSettingsSyncContainer(
                        session = session,
                        actions =
                            actions(onRestoreFromCode = {
                                restores += it
                            }),
                        onBack = {},
                    )
                }
            }
        }

        compose.onNodeWithText("New restore code").assertExists()
        compose
            .onNodeWithText(
                "You made the new code on your iPhone. " +
                    "Enter the new restore code to restore the library on this device. " +
                    "The restore discards any changes this device has not sent.",
            ).assertExists()
        compose.onNodeWithText("Enter restore code…").performClick()

        assertEquals(listOf(warning), restores)
    }

    /**
     * The Sync page holds the library's restore code, masked until shown, where setup's Done lands. The code is made
     * once per visit: scrolling its section away and back shows the same code without making it again.
     */
    @Test
    fun theSyncPageHoldsTheRestoreCodeItMadeOnce() {
        var made = 0
        val handle =
            object : FakeAppHandle(
                settings =
                    object : FakeSettings() {
                        override suspend fun generateRestoreCode(): BridgeRestoreCodeShare {
                            made += 1
                            return restoreCodeShare
                        }
                    },
            ) {
                override fun closeLibrary(closing: BridgeLibraryClosing?) = Unit

                override fun close() = Unit
            }
        val session = openTestLibrary(handle, SyncStatusStore())
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(LocalBugReports provides session.bugs) {
                    AndroidSettingsSyncContainer(session = session, actions = actions(), onBack = {})
                }
            }
        }

        compose.onNode(hasScrollAction()).performScrollToNode(hasText("Show code"))
        compose.onNodeWithContentDescription("Restore code, partly hidden").assertIsDisplayed()
        compose.onNode(hasScrollAction()).performScrollToIndex(0)
        compose.onNode(hasScrollAction()).performScrollToNode(hasText("Show code"))

        compose.onNodeWithContentDescription("Restore code, partly hidden").assertIsDisplayed()
        compose.onNodeWithText("Making your restore code…").assertDoesNotExist()
        assertEquals(1, made)
    }

    private val restoreCodeShare =
        BridgeRestoreCodeShare(
            code = "CVR1 ABCD EFGH JKMN",
            maskedGroups = listOf("CVR1", "ABCD", "••••", "JKMN"),
            qrText = "qr",
        )

    private val synced =
        BridgeSyncShown(
            status = BridgeMessage("core.sync.synced", emptyList()),
            shortStatus = BridgeMessage("core.sync.synced", emptyList()),
            tone = BridgeSyncTone.SUCCESS,
            cause = null,
            fix = null,
            lastSynced = null,
        )

    private val keyNotAccepted =
        BridgeSyncShown(
            status = BridgeMessage("core.sync.status.signed_out_s3", emptyList()),
            shortStatus = BridgeMessage("core.sync.status.signed_out", emptyList()),
            tone = BridgeSyncTone.WARNING,
            cause = BridgeSyncCause.SignedOut(BridgeCloudProvider.S3),
            fix = BridgeSyncFix.EnterAccessKey,
            lastSynced = null,
        )

    /** Shows the sync status with `cause` and checks that the page reads its line. */
    private fun assertCauseLine(
        cause: BridgeSyncCause,
        text: String,
    ) {
        val shown =
            BridgeSyncShown(
                status = BridgeMessage("core.sync.status.waiting_to_sync", emptyList()),
                shortStatus = BridgeMessage("core.sync.status.waiting_to_sync", emptyList()),
                tone = BridgeSyncTone.WARNING,
                cause = cause,
                fix = null,
                lastSynced = null,
            )
        compose.setContent { TestTheme { AndroidSyncStatus(line = SyncLine.Read(shown), onFix = {}) } }

        compose.onNodeWithText(text).assertExists()
    }

    private fun actions(onRestoreFromCode: (BridgeMessage) -> Unit = {}) =
        SessionActions(
            oauthProviders = null,
            switchLibrary = {},
            resetDevice = {},
            restoreFromCode = onRestoreFromCode,
            leaveLibrary = {},
            reloadLibraries = {},
        )
}

private const val KEY_MESSAGE = "Enter a key that can use this library’s S3 storage."
