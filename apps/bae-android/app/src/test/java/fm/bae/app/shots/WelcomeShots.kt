package fm.bae.app.shots

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fm.bae.app.DisplayError
import fm.bae.app.FailedStep
import fm.bae.app.LocaleErrorDisplays
import fm.bae.app.R
import fm.bae.app.ScreenFailure
import fm.bae.app.activity.AndroidWelcomeOpening
import fm.bae.app.activity.AndroidWelcomeOpeningFailed
import fm.bae.app.activity.AndroidWelcomeReset
import fm.bae.app.activity.AndroidWelcomeResetUnfinished
import fm.bae.app.coreString
import fm.bae.app.session.AppScreen
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.components.AndroidQRScanner
import fm.bae.app.ui.components.AndroidSheetHeading
import fm.bae.app.ui.components.RemovalLoss
import fm.bae.app.ui.components.removeLibraryParts
import fm.bae.app.ui.settings.deviceResetParts
import fm.bae.app.ui.welcome.AndroidWelcomeActions
import fm.bae.app.ui.welcome.AndroidWelcomeAddThisDeviceEnded
import fm.bae.app.ui.welcome.AndroidWelcomeAddThisDeviceWaiting
import fm.bae.app.ui.welcome.AndroidWelcomeHome
import fm.bae.app.ui.welcome.AndroidWelcomeJoinEnded
import fm.bae.app.ui.welcome.AndroidWelcomeJoinName
import fm.bae.app.ui.welcome.CodeEntry
import fm.bae.app.ui.welcome.JoinStart
import fm.bae.app.ui.welcome.LibraryDetailsRows
import fm.bae.app.ui.welcome.LibraryMenuItems
import fm.bae.app.ui.welcome.OnboardingProgress
import fm.bae.app.ui.welcome.OnboardingStep
import fm.bae.app.ui.welcome.PasteDialogText
import fm.bae.app.ui.welcome.RestoreText
import fm.bae.app.ui.welcome.S3KeyInput
import fm.bae.app.ui.welcome.StandingRead
import fm.bae.app.ui.welcome.WelcomeDamagedJoinScene
import fm.bae.app.ui.welcome.WelcomeLibrariesScene
import fm.bae.app.ui.welcome.WelcomeLibrariesSceneContent
import fm.bae.app.ui.welcome.WelcomeLibrariesView
import fm.bae.app.ui.welcome.WelcomeRemovingScene
import fm.bae.app.ui.welcome.WelcomeSavedCodesScene
import fm.bae.app.ui.welcome.deleteSavedCodeParts
import fm.bae.app.ui.welcome.discardInstallationParts
import fm.bae.app.ui.welcome.pasteCodeParts
import fm.bae.app.ui.welcome.removalFailedParts
import fm.bae.app.ui.welcome.s3KeyDialogParts
import fm.bae.app.ui.welcome.sceneSavedEntries
import fm.bae.fastvalues.LatestStream
import fm.bae.fastvalues.only
import org.junit.Test
import uniffi.bae_bridge.BridgeCodeMetadata
import uniffi.bae_bridge.BridgeCodeS3Key
import uniffi.bae_bridge.BridgeInviteInfo
import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeLibraryState
import uniffi.bae_bridge.bridgeRecoveryLines
import uniffi.bae_bridge_shared.BridgeBootstrapState
import uniffi.bae_bridge_shared.BridgeBootstrapStatus
import uniffi.bae_bridge_shared.BridgeBootstrapStep
import uniffi.bae_bridge_shared.BridgeCloudProvider
import uniffi.bae_bridge_shared.BridgeLibraryStanding
import uniffi.bae_bridge_shared.BridgeLoadProgress
import uniffi.bae_bridge_shared.BridgeLoadStep
import uniffi.bae_bridge_shared.BridgeOpenProgress
import uniffi.bae_bridge_shared.BridgeOpenStep
import uniffi.bae_bridge_shared.BridgeStandingState
import uniffi.bae_bridge_shared.BridgeStorageLocation
import uniffi.bae_bridge_shared.BridgeStoredAt
import uniffi.bae_bridge_shared.BridgeSyncTone
import uniffi.bae_bridge_shared.bridgeResetWords

/** The shots of the ready android.welcome.* boards. */
@OptIn(ExperimentalMaterial3Api::class)
class WelcomeShots : BaeBoardShot() {
    /** The welcome of a phone holding no library: the logo over the tagline, Scan code and Enter code at the foot. */
    @Test
    fun androidWelcomeLibrariesNone() = shot("android.welcome.libraries.none") { ScreenScene { AndroidWelcomeHome() } }

    /** The welcome on a phone that holds two libraries, one of them never synced. */
    @Test
    fun androidWelcomeLibraries() = shot("android.welcome.libraries") { ScreenScene { WelcomeLibrariesScene() } }

    /** The welcome with an unfinished join this phone can't read among the libraries, offering Discard…. */
    @Test
    fun androidWelcomeLibrariesDamagedJoin() = shot("android.welcome.libraries.damaged-join") { ScreenScene { WelcomeDamagedJoinScene() } }

    /** The welcome with restore codes saved for libraries that aren't on the phone, each row ending in its ⋮ menu. */
    @Test
    fun androidWelcomeLibrariesSavedCodes() = shot("android.welcome.libraries.saved-codes") { ScreenScene { WelcomeSavedCodesScene() } }

    /** A library's details sheet, over a Dropbox library that synced two hours ago. */
    @Test
    fun androidWelcomeLibraryDetails() =
        shot("android.welcome.library-details") {
            LibraryDetailsScene(
                BridgeStandingState.Sync(syncShown("core.sync.synced", BridgeSyncTone.SUCCESS)),
            )
        }

    /** A library's details sheet, over a library holding changes it hasn't uploaded. */
    @Test
    fun androidWelcomeLibraryDetailsUnsentChanges() =
        shot("android.welcome.library-details.unsent-changes") { LibraryDetailsScene(BridgeStandingState.UnsentChanges) }

    /** A library's details sheet, over a library that Ana’s Mac keeps. */
    @Test
    fun androidWelcomeLibraryDetailsKeptOn() =
        shot("android.welcome.library-details.kept-on") {
            LibraryDetailsScene(
                BridgeStandingState.Sync(syncShown("core.sync.synced", BridgeSyncTone.SUCCESS)),
                storage = KeptLibrary.storage,
            )
        }

    /** The Add library sheet over the welcome's list: Scan code and Enter code. */
    @Test
    fun androidWelcomeAddLibrary() =
        shot("android.welcome.add-library") {
            SheetScene(AndroidSheetHeading(stringResource(R.string.welcome_add_library)), behind = { WelcomeLibrariesScene() }) {
                AndroidWelcomeActions(onScan = {}, onEnter = {})
            }
        }

    /** The confirmation to remove a library with nothing unsent. */
    @Test
    fun androidWelcomeRemove() =
        shot("android.welcome.remove") {
            InPlaceDialogScene(behind = { WelcomeLibrariesScene() }) {
                removeLibraryParts(sceneLibrary, RemovalLoss.Counted(holdsUnsent = false), {}, {})
            }
        }

    /** The confirmation to remove a library that holds changes it hasn't sent. */
    @Test
    fun androidWelcomeRemoveUnsentChanges() =
        shot("android.welcome.remove.unsent-changes") {
            InPlaceDialogScene(behind = { WelcomeLibrariesScene() }) {
                removeLibraryParts(sceneLibrary, RemovalLoss.Counted(holdsUnsent = true), {}, {})
            }
        }

    /** The confirmation to delete a saved restore code, which goes from this phone only. */
    @Test
    fun androidWelcomeSavedCodeDelete() =
        shot("android.welcome.saved-code.delete") {
            InPlaceDialogScene(behind = { WelcomeSavedCodesScene() }) {
                deleteSavedCodeParts(sceneSavedEntries.first(), {}, {})
            }
        }

    /** The welcome while a library is being removed: its row shows the step, with a ring where the ⋮ was. */
    @Test
    fun androidWelcomeRemoveRemoving() =
        shot("android.welcome.remove.removing", enterMillis = SPINNER_ARC_MILLIS) {
            ScreenScene { WelcomeRemovingScene() }
        }

    /** The dialog for a removal that failed. */
    @Test
    fun androidWelcomeRemoveFailed() =
        shot("android.welcome.remove.failed") {
            InPlaceDialogScene(behind = { WelcomeLibrariesScene() }) {
                removalFailedParts(
                    sceneLibrary,
                    DisplayError("Could not connect. Check your network connection."),
                    onRetry = {},
                    onCancel = {},
                )
            }
        }

    /** Reading which libraries this device holds: the spinner under its words. */
    @Test
    fun androidWelcomeOpeningFindingLibraries() =
        shot("android.welcome.opening.finding-libraries", enterMillis = SPINNER_ARC_MILLIS) {
            ScreenScene { AndroidWelcomeOpening(AppScreen.Loading(AppScreen.LoadingWork.FINDING_LIBRARIES)) }
        }

    /** A library that did not open on the network: the centred notice with Details and Retry. */
    @Test
    fun androidWelcomeOpeningFailed() =
        shot("android.welcome.opening.failed") {
            ScreenScene {
                AndroidWelcomeOpeningFailed(
                    failure =
                        ScreenFailure(
                            FailedStep.LibraryOpen("home"),
                            DisplayError("Could not connect. Check your network connection.", "timed out"),
                        ),
                    onRetry = {},
                )
            }
        }

    /** bae could not set itself up at launch: the centred notice over its line, with Details and no Retry. */
    @Test
    fun androidWelcomeOpeningStartFailed() =
        shot("android.welcome.opening.start-failed") {
            ScreenScene {
                AndroidWelcomeOpeningFailed(
                    failure =
                        ScreenFailure(
                            FailedStep.Startup,
                            DisplayError(
                                "Something went wrong reading your library.",
                                "the application folder could not be opened",
                                offersRetry = false,
                            ),
                        ),
                    onRetry = {},
                )
            }
        }

    /** Sync found another installation in this device's place: the reset's line, centred, with Reset from cloud…. */
    @Test
    fun androidWelcomeResetOffered() = shot("android.welcome.reset.offered") { ScreenScene { ResetOffered() } }

    /** The offer for a library that Ana’s Mac keeps, which names her Mac. */
    @Test
    fun androidWelcomeResetOfferedKeptOn() =
        shot("android.welcome.reset.offered-kept-on") {
            ScreenScene { ResetOffered(KeptLibrary.storedAt) }
        }

    /** The confirmation that Reset from cloud… opens: the edits the reset discards, with Cancel and Reset. */
    @Test
    fun androidWelcomeResetConfirm() = shot("android.welcome.reset.confirm") { ResetConfirm(BridgeStoredAt.Cloud) }

    /** The confirmation for a library that Ana’s Mac keeps, whose question names her Mac. */
    @Test
    fun androidWelcomeResetConfirmKeptOn() = shot("android.welcome.reset.confirm-kept-on") { ResetConfirm(KeptLibrary.storedAt) }

    /** The welcome with an unfinished join this phone can't read, and the confirmation to discard it. */
    @Test
    fun androidWelcomeLibrariesDiscardJoin() =
        shot("android.welcome.libraries.discard-join") {
            InPlaceDialogScene(behind = { WelcomeDamagedJoinScene() }) { discardInstallationParts(onConfirm = {}, onDismiss = {}) }
        }

    /** The welcome listing a library whose name this phone can't read, which only Remove… can end. */
    @Test
    fun androidWelcomeLibrariesUnreadable() =
        shot("android.welcome.libraries.unreadable") {
            ScreenScene {
                AndroidWelcomeHome(
                    libraries =
                        WelcomeLibrariesView(listed = { true }) { onAdd ->
                            WelcomeLibrariesSceneContent(
                                onAdd,
                                extra =
                                    listOf(
                                        BridgeLibrary(
                                            "6f1c2a9e-4b7d-4e21-9a0c-3d5e8b2f7c14",
                                            null,
                                            "/tmp/lib-3",
                                            BridgeLibraryState.NameUnreadable,
                                            isActive = false,
                                            offersOpen = false,
                                        ),
                                    ),
                            )
                        },
                )
            }
        }

    /** A library's ⋮ menu open on the welcome's list: Details… and Remove…. */
    @Test
    fun androidWelcomeLibraryMenu() =
        shot("android.welcome.library-menu") {
            ScreenScene {
                Box(modifier = Modifier.fillMaxSize()) {
                    WelcomeLibrariesScene()
                    OpenMenu(top = LIBRARY_MENU_TOP, end = LIBRARY_MENU_END) {
                        val library = PreviewData.library(id = "lib-1", name = "Home music", isActive = false)
                        LibraryMenuItems(library, onDetails = {}, onRemove = {}, close = {})
                    }
                }
            }
        }

    /** Opening a library with a step that counts nothing: the spinner under the words that name the wait. */
    @Test
    fun androidWelcomeOpeningUncounted() =
        shot("android.welcome.opening.uncounted") {
            val progress = BridgeOpenProgress(BridgeOpenStep.MIGRATING, "core.library.open_step.migrating", 0uL, 0uL, null)
            ScreenScene { AndroidWelcomeOpening(AppScreen.Opening(LatestStream.openProgress(progress).only)) }
        }

    /** The Enter code dialog with a restore code typed in its field. */
    @Test
    fun androidWelcomeAddCodeEntering() =
        shot("android.welcome.add-code.entering") {
            InPlaceDialogScene(behind = { AndroidWelcomeHome() }, keyboardUp = true) {
                enteredCodeParts(unanswered = false)
            }
        }

    /** The Enter code dialog after the computer that keeps the code's library gave no answer. */
    @Test
    fun androidWelcomeAddCodeNoAnswer() =
        shot("android.welcome.add-code.no-answer") {
            InPlaceDialogScene(behind = { AndroidWelcomeHome() }) { enteredCodeParts(unanswered = true) }
        }

    /** The QR scanner before the camera gives a frame: the black picture under the instructions. */
    @Test
    fun androidWelcomeAddCodeScanning() =
        shot("android.welcome.add-code.scanning") {
            ScreenScene {
                AndroidQRScanner(
                    onScanned = {},
                    onDismiss = {},
                    camera = { Box(Modifier.fillMaxSize().background(Color.Black)) },
                )
            }
        }

    /** A library whose data bae cannot use: the centred notice over its advice, with Details and Reset from cloud. */
    @Test
    fun androidWelcomeOpeningDamaged() = shot("android.welcome.opening.damaged") { ScreenScene { ResetOffered(error = damagedLibrary) } }

    /** A library that Ana’s Mac keeps whose data bae cannot use: the offer names her Mac. */
    @Test
    fun androidWelcomeOpeningDamagedKeptOn() =
        shot("android.welcome.opening.damaged-kept-on") {
            ScreenScene { ResetOffered(KeptLibrary.storedAt, error = damagedLibrary) }
        }

    /** The step after an invite's code reads: the joining person's name, empty, above the keyboard's place. */
    @Test
    fun androidWelcomeJoinName() =
        shot("android.welcome.join.name") {
            ScreenScene {
                AndroidWelcomeJoinName(
                    step =
                        OnboardingStep.JoinName(
                            code = "invite-code",
                            invite =
                                BridgeInviteInfo(
                                    metadata =
                                        BridgeCodeMetadata(
                                            libraryId = "home",
                                            memberId = "ana",
                                            provider = BridgeCloudProvider.DROPBOX,
                                            location = sceneDropbox,
                                            oauthAccess = null,
                                            s3Key = BridgeCodeS3Key.UNUSED,
                                        ),
                                    libraryName = "Home music",
                                    inviter = "Ana",
                                ),
                            entry = CodeEntry.NewDevice,
                        ),
                    error = null,
                    onJoin = {},
                    onBack = {},
                )
            }
        }

    /** This device waiting to be added from another of the person's devices: the number to check, and the line it waits on. */
    @Test
    fun androidWelcomeAddThisDeviceWaiting() =
        shot("android.welcome.add-this-device.waiting", enterMillis = SPINNER_ARC_MILLIS) {
            ScreenScene { AndroidWelcomeAddThisDeviceWaiting(confirmation = "412 778", onBack = {}) }
        }

    /** A pairing that ended without adding this device: the step that says so and what to do. */
    @Test
    fun androidWelcomeAddThisDeviceEnded() =
        shot("android.welcome.add-this-device.ended") {
            ScreenScene { AndroidWelcomeAddThisDeviceEnded(onBack = {}) }
        }

    /** A join that ended without letting this device in: the step that says so and whom to ask. */
    @Test
    fun androidWelcomeJoinEnded() =
        shot("android.welcome.join.ended") {
            ScreenScene {
                AndroidWelcomeJoinEnded(
                    step =
                        OnboardingStep.JoinEnded(
                            invite =
                                BridgeInviteInfo(
                                    metadata =
                                        BridgeCodeMetadata(
                                            libraryId = "home",
                                            memberId = "ana",
                                            provider = BridgeCloudProvider.DROPBOX,
                                            location = sceneDropbox,
                                            oauthAccess = null,
                                            s3Key = BridgeCodeS3Key.UNUSED,
                                        ),
                                    libraryName = "Home music",
                                    inviter = "Ana",
                                ),
                            entry = CodeEntry.NewDevice,
                        ),
                    onBack = {},
                )
            }
        }

    /** Opening a library that rebuilds its indexes: the step over its bar. */
    @Test
    fun androidWelcomeOpeningSteps() =
        shot("android.welcome.opening.steps") {
            val progress = BridgeOpenProgress(BridgeOpenStep.REBUILDING, "core.library.open_step.rebuilding", 9uL, 20uL, 0.45)
            ScreenScene { AndroidWelcomeOpening(AppScreen.Opening(LatestStream.openProgress(progress).only)) }
        }

    /** A device reset loading the library from storage again: the step it runs over its bar. */
    @Test
    fun androidWelcomeOpeningResetting() =
        shot("android.welcome.opening.resetting") {
            ScreenScene {
                AndroidWelcomeOpening(
                    AppScreen.Resetting(
                        mutableStateOf(BridgeBootstrapStatus.Loading),
                        loadingSteps(done = 5uL, fraction = 0.5),
                        from = BridgeStoredAt.Cloud,
                    ),
                )
            }
        }

    /** A reset that stopped partway: the reset's line, centred, with Finish reset from cloud. */
    @Test
    fun androidWelcomeResetUnfinished() =
        shot("android.welcome.reset.unfinished") {
            ScreenScene { ResetUnfinished(BridgeStoredAt.Cloud, error = null) }
        }

    /** A reset of a library that Ana’s Mac keeps that stopped partway: its line and Finish name her Mac. */
    @Test
    fun androidWelcomeResetUnfinishedKeptOn() =
        shot("android.welcome.reset.unfinished-kept-on") {
            ScreenScene { ResetUnfinished(KeptLibrary.storedAt, error = null) }
        }

    /** A reset that failed because Dropbox refused the saved sign-in: the provider's line, with Sign in again…. */
    @Test
    fun androidWelcomeResetSignInRefused() =
        shot("android.welcome.reset.sign-in-refused") {
            ScreenScene { ResetOffered(error = refusedReset()) }
        }

    /** A reset that stopped partway, whose finishing Dropbox refused: Sign in again… takes the finishing's place. */
    @Test
    fun androidWelcomeResetUnfinishedSignInRefused() =
        shot("android.welcome.reset.unfinished-sign-in-refused") {
            ScreenScene { ResetUnfinished(BridgeStoredAt.Cloud, error = refusedReset()) }
        }

    /** A pairing code scanned or typed on the welcome, adding this device: the step it runs, and Cancel. */
    @Test
    fun androidWelcomeAddCodeAdding() =
        shot("android.welcome.add-code.adding") {
            ScreenScene {
                OnboardingProgress(
                    step =
                        OnboardingStep.Running(
                            from =
                                OnboardingStep.Restore(
                                    code = "restore-code",
                                    metadata =
                                        BridgeCodeMetadata(
                                            libraryId = "home",
                                            memberId = "ana",
                                            provider = BridgeCloudProvider.DROPBOX,
                                            location = sceneDropbox,
                                            oauthAccess = null,
                                            s3Key = BridgeCodeS3Key.UNUSED,
                                        ),
                                    entry = CodeEntry.NewDevice,
                                ),
                            state = mutableStateOf(BridgeBootstrapState(BridgeBootstrapStatus.Loading, cancellable = true)),
                            steps = loadingSteps(),
                        ),
                    onCancel = {},
                    onBack = {},
                )
            }
        }

    /** An S3 restore code without its key, read on the welcome: the key dialog over the welcome, the key ID typed, the secret empty. */
    @Test
    fun androidWelcomeAddCodeS3KeyNeeded() =
        shot("android.welcome.add-code.s3-key-needed") {
            InPlaceDialogScene(behind = { AndroidWelcomeHome() }, keyboardUp = true) {
                s3KeyDialogParts(
                    text = RestoreText.of(CodeEntry.NewDevice),
                    keys = S3KeyInput(accessKeyId = "AKIA4EXAMPLE"),
                    error = null,
                    onRestore = {},
                    onBack = {},
                )
            }
        }

    /** A join waiting for approval: the step that says whom to tell the code, over the code and the line it waits on. */
    @Test
    fun androidWelcomeJoinWaiting() =
        shot("android.welcome.join.waiting", enterMillis = SPINNER_ARC_MILLIS) {
            ScreenScene { JoinWaiting(unanswered = false) }
        }

    /** The same wait while the computer that keeps the library does not answer. */
    @Test
    fun androidWelcomeJoinWaitingNoAnswer() =
        shot("android.welcome.join.waiting-no-answer", enterMillis = SPINNER_ARC_MILLIS) {
            ScreenScene { JoinWaiting(unanswered = true) }
        }
}

/** Dan's join of Ana's library, waiting for her to let him in, while the computer that keeps it is [unanswered] or not. */
@Composable
private fun JoinWaiting(unanswered: Boolean) {
    val invite =
        BridgeInviteInfo(
            metadata =
                BridgeCodeMetadata(
                    libraryId = "home",
                    memberId = "ana",
                    provider = BridgeCloudProvider.DROPBOX,
                    location = sceneDropbox,
                    oauthAccess = null,
                    s3Key = BridgeCodeS3Key.UNUSED,
                ),
            libraryName = "Home music",
            inviter = "Ana",
        )
    val status = BridgeBootstrapStatus.WaitingForApproval(confirmation = "412 778")
    OnboardingProgress(
        step =
            OnboardingStep.Running(
                from = OnboardingStep.Invite(JoinStart.Code("invite-code", "Dan"), invite, CodeEntry.NewDevice),
                state = mutableStateOf(BridgeBootstrapState(status, cancellable = false, unanswered = unanswered)),
                steps = LatestStream.bootstrapSteps().only,
            ),
        onCancel = {},
        onBack = {},
    )
}

/** The Enter code dialog with a restore code in its field, which the computer left [unanswered] or not. */
@Composable
private fun enteredCodeParts(unanswered: Boolean) =
    pasteCodeParts(
        text =
            PasteDialogText(
                title = stringResource(R.string.onboarding_enter_code),
                instructions = stringResource(R.string.onboarding_enter_code_instructions),
                label = stringResource(R.string.onboarding_code_label),
                confirmLabel = stringResource(R.string.continue_action),
            ),
        code = { "CVR1UJZDEGXDNCF32EPF3DHODZDOCIS2JHTLGMXGEDN73U55XT" },
        onCodeChange = {},
        canConfirm = { true },
        onConfirm = {},
        onDismiss = {},
        unanswered = unanswered,
    )

private fun loadingSteps(
    done: ULong = 3uL,
    fraction: Double = 0.3,
) = LatestStream
    .bootstrapSteps(
        BridgeBootstrapStep.Loading(
            BridgeLoadProgress(
                BridgeLoadStep.STREAMING_LIBRARY,
                "core.library.load_step.streaming_library",
                done,
                10uL,
                fraction,
            ),
        ),
    ).only

/**
 * The offer of a reset [from] where the library is stored: why the open or the last reset failed, as [error] says, or
 * with none the line that this device cannot sync.
 */
@Composable
private fun ResetOffered(
    from: BridgeStoredAt = BridgeStoredAt.Cloud,
    error: ScreenFailure? = null,
) = AndroidWelcomeReset(
    libraryId = "home",
    words = bridgeResetWords(from),
    error = error,
    lines = bridgeRecoveryLines(),
    prepare = { error("a shot was tapped") },
    errors = LocaleErrorDisplays(LocalContext.current),
    onReset = { _, _ -> },
    onSignIn = { _, _ -> },
    onLeave = {},
)

/** The question before a reset [from] where the library is stored, over the offer. */
@Composable
private fun ResetConfirm(from: BridgeStoredAt) {
    val context = LocalContext.current
    InPlaceDialogScene(behind = { ResetOffered(from) }) {
        deviceResetParts(
            context.coreString(bridgeResetWords(from).question),
            context.coreString("core.sync.reset_device.warning"),
            onConfirm = {},
            onDismiss = {},
        )
    }
}

/** A reset [from] where the library is stored that stopped partway, whose finishing failed as [error] says. */
@Composable
private fun ResetUnfinished(
    from: BridgeStoredAt,
    error: ScreenFailure?,
) = AndroidWelcomeResetUnfinished(
    words = bridgeResetWords(from),
    error = error,
    onFinish = {},
    onSignIn = {},
    onLeave = {},
)

/** An open that failed because the library's data is damaged. */
private val damagedLibrary =
    ScreenFailure(
        FailedStep.LibraryOpen("home"),
        DisplayError("Something went wrong with the database.", "damaged", offersRetry = false),
    )

/** A reset from the cloud that failed because Dropbox refused the saved sign-in. */
private fun refusedReset() =
    ScreenFailure(
        FailedStep.DeviceReset(bridgeResetWords(BridgeStoredAt.Cloud).failed, notice = null, offersSignIn = true),
        DisplayError("Signed out of Dropbox", "Dropbox refused the saved sign-in", offersRetry = false),
    )

private val LIBRARY_MENU_TOP = 458.dp
private val LIBRARY_MENU_END = 24.dp

@Composable
private fun LibraryDetailsScene(
    state: BridgeStandingState,
    storage: BridgeStorageLocation = sceneDropbox,
) {
    SheetScene(AndroidSheetHeading("Home music"), behind = { WelcomeLibrariesScene() }) {
        LibraryDetailsRows(
            storage = storage,
            standing = StandingRead.Loaded(BridgeLibraryStanding(state, ShotClock.before(twoHoursAgo))),
        )
    }
}
