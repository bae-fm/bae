package fm.bae.app.shots

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.DisplayError
import fm.bae.app.displayError
import fm.bae.app.ui.AppProblem
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.activity.ActivityWords
import fm.bae.app.ui.components.AndroidErrorDetails
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.signInSettingsProblem
import org.junit.Test
import uniffi.bae_bridge_shared.BridgeCloudProvider
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeQueueWait
import uniffi.bae_bridge_sync.BridgeDownloadQueueActivity
import uniffi.bae_bridge_sync.BridgeTransferBatch
import uniffi.bae_bridge_sync.BridgeUploadQueueActivity

/** The shots of the android.activity.sheet.* boards: the Activity sheet over the albums library screen. */
class ActivityBoardShots : BaeBoardShot() {
    @Test
    fun androidActivitySheetLaunchProblem() =
        shot("android.activity.sheet.launch-problem") {
            val problem = signInSettingsProblem(LocalContext.current, SIGN_IN_ERROR)
            ActivityOverLibrary(activity = unsentUploads, app = listOf(problem))
        }

    @Test
    fun androidActivitySheetMoving() =
        shot("android.activity.sheet.moving") {
            ActivityOverLibrary(activity = PreviewData.syncActivity(needsAttention = false), uploads = 0.43, pins = 0.3)
        }

    @Test
    fun androidActivitySheetNeedsAttention() =
        shot("android.activity.sheet.needs-attention") {
            val signedOut =
                BridgeException.Diagnostic(
                    BridgeErrorCategory.SignedOut(BridgeCloudProvider.DROPBOX),
                    "Dropbox answered 401: expired_access_token",
                )
            val activity = unsentUploads.withFailure(signedOut)
            val words =
                ActivityWords(failure = LocalContext.current.displayError(signedOut), fullDisk = null, uploadsWait = null, pinsWait = null)
            ActivityOverLibrary(activity = activity, words = words)
        }

    @Test
    fun androidActivitySheetPaused() =
        shot("android.activity.sheet.paused") {
            val paused =
                idleActivity.withHeld().let {
                    it.copy(
                        lines =
                            it.lines.copy(
                                pins =
                                    BridgeDownloadQueueActivity(
                                        BridgeTransferBatch(done = 1u, total = 3u),
                                        wait = BridgeQueueWait.PAUSED,
                                        paused = true,
                                    ),
                            ),
                    )
                }
            ActivityOverLibrary(
                activity = paused,
                words = ActivityWords(failure = null, fullDisk = null, uploadsWait = null, pinsWait = "Paused"),
            )
        }

    @Test
    fun androidActivitySheetProblemOpen() =
        shot("android.activity.sheet.problem-open") {
            val problem = signInSettingsProblem(LocalContext.current, SIGN_IN_ERROR)
            ActivityOverLibrary(activity = unsentUploads, app = listOf(problem), dialog = problemDialog(problem))
        }

    @Test
    fun androidActivitySheetStatusFailed() =
        shot("android.activity.sheet.status-failed") {
            ActivityOverLibrary(activity = null, error = DisplayError("bae couldn’t read the sync status."))
        }
}

/** The Activity sheet, or [dialog] in its place when a problem is opened, rising over the albums library screen. */
@Composable
private fun ActivityOverLibrary(
    activity: PreviewActivity?,
    uploads: Double = 0.0,
    pins: Double = 0.0,
    words: ActivityWords = ActivityWords(failure = null, fullDisk = null, uploadsWait = null, pinsWait = null),
    error: DisplayError? = null,
    app: List<AppProblem> = emptyList(),
    dialog: DialogParts? = null,
    glyph: PreviewActivity? = null,
) = ScreenScene {
    Box(modifier = Modifier.fillMaxSize()) {
        PlayingLibraryScreen(syncActivity = { ActivityButton(glyph ?: activity ?: idleActivity, app, error) })
        // Opening a problem's details closes the sheet, so the dialog stands over the library alone.
        if (dialog == null) {
            SheetOverScrim { ActivityContent(activity, uploads, pins, words, error, app) }
        } else {
            DialogInCell(dialog)
        }
    }
}

private const val SIGN_IN_ERROR = "The sign-in settings file is missing.\nOAuthConfig: missing client id"

/** Sync with three releases waiting to upload, none sent. */
private val unsentUploads =
    PreviewData.syncActivity(needsAttention = false).let {
        it.copy(
            indicator = it.indicator.copy(moving = false),
            lines =
                it.lines.copy(
                    syncing = false,
                    uploads = BridgeUploadQueueActivity(BridgeTransferBatch(done = 0u, total = 3u), wait = null, paused = false),
                    pins = null,
                ),
        )
    }

/** The dialog that opening [problem] shows: its title and advice over the causes, with the system's OK. */
@Composable
private fun problemDialog(problem: AppProblem) =
    DialogParts(
        title = problem.title,
        message = problem.advice,
        content = { AndroidErrorDetails(text = problem.error.line, copyText = problem.error.line) },
        action = DialogAction(stringResource(android.R.string.ok), {}),
    )
