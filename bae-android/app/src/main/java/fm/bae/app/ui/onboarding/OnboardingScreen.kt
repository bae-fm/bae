package fm.bae.app.ui.onboarding

import androidx.activity.compose.BackHandler
import androidx.activity.compose.LocalOnBackPressedDispatcherOwner
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.LifecycleStartEffect
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.data.LibraryOpenProgress
import fm.bae.app.data.LibrarySetupStatus
import fm.bae.app.displayError
import fm.bae.app.session.BaeApp
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidProgress
import fm.bae.app.ui.components.AndroidSpinner
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.components.Logo
import fm.bae.app.ui.components.STEP_LINE_MAX_WIDTH
import fm.bae.app.ui.rememberScreenScope
import fm.bae.app.ui.work.countsLayout
import fm.bae.screensubscription.whileAnswering
import uniffi.bae_bridge.BridgeBootstrapResult
import uniffi.bae_bridge_shared.BridgeCancellation

internal val actionWidth = 220.dp

/**
 * Restoring a library over this device's copy: what its code screen says
 * about it, where going back leaves the person, and what the screen does as
 * it opens.
 */
data class RestoreOver(
    val libraryId: String,
    val title: String,
    val message: String,
    val onBack: () -> Unit,
    val start: Start,
) : CodeEntry {
    /**
     * What the screen does as it opens: wait for the person's current
     * restore code, or finish a restore over this copy that stopped partway,
     * from what core kept and with no code, which the code then also does.
     */
    enum class Start { CODE, FINISH }
}

/**
 * First run on a device: the person scans or types a code; a restore code from
 * one of the person's devices restores here, and an invite joins. The welcome
 * lists the libraries this device holds, which [libraryActions] opens or
 * leaves to finish removing, and asks to remove each library the Libraries
 * screen closed for it. With [restoreOver], the person's current restore
 * code restores that library over this device's copy, after another of their
 * devices replaced their keys, or finishes such a restore that stopped
 * partway; that screen lists no libraries.
 */
@Composable
fun OnboardingScreen(
    oauthProvidersError: String?,
    onBootstrapped: (BridgeBootstrapResult) -> Unit,
    restoreOver: RestoreOver?,
    modifier: Modifier = Modifier,
    libraryActions: WelcomeLibraryActions? = null,
) {
    val context = LocalContext.current
    val scope = rememberScreenScope()
    // The process-lifetime host and bug reports built at app launch; restore and
    // join run over them.
    val app = context.applicationContext as BaeApp
    val flow =
        remember(restoreOver?.libraryId) {
            OnboardingFlow(
                scope,
                context,
                OnboardingCore(
                    app.host,
                    { context.displayError(it) },
                    ::BridgeCancellation,
                    { LibraryOpenProgress(app.host, scope, app.bugs) },
                    { LibrarySetupStatus.of(app.host, scope, app.bugs) },
                ),
                oauthProvidersError,
                restoreOver,
                onBootstrapped,
            )
        }
    val actions by rememberUpdatedState(libraryActions)
    val removalAsks = libraryActions?.removalAsks
    val libraries =
        remember(restoreOver?.libraryId, removalAsks) {
            if (restoreOver != null || removalAsks == null) {
                null
            } else {
                WelcomeLibraries(
                    scope,
                    WelcomeLibrariesCore(
                        listLibraries = {
                            app.coreWaits?.reads.whileAnswering { app.host.listLibraries() }
                        },
                        removals = LibraryRemovalsCore.live(app.host, scope, app.bugs, app.coreWaits),
                    ),
                    errorDisplay = { context.displayError(it) },
                    onFilesRemain = { actions?.onFilesRemain?.invoke(it) },
                    removalAsks = removalAsks,
                )
            }
        }
    OnboardingSteps(
        flow,
        libraries = libraries?.let { welcomeLibrariesView(it, flow) { library -> actions?.onOpen?.invoke(library) } },
        modifier = modifier.countsLayout("OnboardingScreen"),
    )
}

/**
 * The list of this device's libraries the welcome shows, drawn by [content]
 * with what Add library does, and whether it [listed] any, which the welcome's layout reads where it draws.
 */
class WelcomeLibrariesView(
    val listed: () -> Boolean,
    val content: @Composable (onAdd: () -> Unit) -> Unit,
)

/**
 * A restore code read: the form to restore from, or, when the code lacks its S3
 * key, the code screen behind a dialog asking for it.
 */
@Composable
private fun RestoreStep(
    flow: OnboardingFlow,
    step: OnboardingStep.OwnCode,
    requestScan: () -> Unit,
    libraries: WelcomeLibrariesView?,
    modifier: Modifier = Modifier,
) {
    if (step.needsS3Key) {
        CodeScreen(
            flow = flow,
            step = OnboardingStep.EnterCode(step.entry),
            text = codeScreenText(step.entry),
            onScan = requestScan,
            libraries = libraries,
            showsError = false,
            modifier = modifier.countsLayout("RestoreStep"),
        )
        S3KeyDialog(
            text = RestoreText.of(step.entry),
            keys = remember { S3KeyInput() },
            error = flow.error,
            onRestore = { flow.add(step, it) },
            onBack = { flow.back(step) },
        )
    } else {
        RestoreForm(
            step = step,
            error = flow.error,
            onRestore = { flow.add(step, it) },
            onBack = { flow.back(step) },
            modifier = modifier.countsLayout("RestoreStep"),
        )
    }
}

/**
 * The screen for where [flow] stands. The welcome shows [libraries], the list
 * of this device's libraries.
 */
@Composable
fun OnboardingSteps(
    flow: OnboardingFlow,
    modifier: Modifier = Modifier,
    libraries: WelcomeLibrariesView? = null,
) {
    var scanning by remember { mutableStateOf(false) }
    val requestScan = rememberScanRequest(onDenied = { flow.error = DisplayError(it) }, onOpen = { scanning = true })
    val root = modifier.countsLayout("OnboardingSteps")
    when (val step = flow.step) {
        is OnboardingStep.EnterCode -> {
            EnterCodeStep(flow, step, scanning, { scanning = it }, requestScan, libraries, root)
        }

        is OnboardingStep.OwnCode -> {
            BackHandler { flow.back(step) }
            RestoreStep(flow, step, requestScan, libraries, modifier = root)
        }

        is OnboardingStep.PairingEnded -> {
            BackHandler { flow.back(step) }
            PairingEndedStep(onBack = { flow.back(step) }, modifier = root)
        }

        is OnboardingStep.JoinName -> {
            BackHandler { flow.back(step) }
            JoinNameStep(
                step = step,
                error = flow.error,
                onJoin = { flow.join(step, it) },
                onBack = { flow.back(step) },
                modifier = root,
            )
        }

        is OnboardingStep.JoinEnded -> {
            BackHandler { flow.back(step) }
            JoinEndedStep(step = step, onBack = { flow.back(step) }, modifier = root)
        }

        is OnboardingStep.RestoreSaved -> {
            BackHandler { flow.back(step) }
            SavedRestoreForm(
                step = step,
                error = flow.error,
                onRestore = { flow.restore(step, it) },
                onBack = { flow.back(step) },
                modifier = root,
            )
        }

        is OnboardingStep.Running -> {
            RunningStep(flow, step, modifier = root)
        }
    }
}

/**
 * A restore or join running. Once a join's request may have been sent there is
 * no cancel: Back leaves the screen, and the join goes on at the next launch.
 */
@Composable
private fun RunningStep(
    flow: OnboardingFlow,
    step: OnboardingStep.Running,
    modifier: Modifier = Modifier,
) {
    CancelOnBack(step.cancellable, onCancel = flow::cancel)
    // The join checks for approval every few seconds while this screen
    // is started (core holds that exactly as long as it says so).
    LifecycleStartEffect(flow) {
        flow.setWaitingScreenShown(true)
        onStopOrDispose { flow.setWaitingScreenShown(false) }
    }
    val backs = LocalOnBackPressedDispatcherOwner.current?.onBackPressedDispatcher
    OnboardingProgress(
        step = step,
        onCancel = flow::cancel,
        onBack = { checkNotNull(backs).onBackPressed() },
        modifier = modifier.countsLayout("RunningStep"),
    )
}

/** Back cancels the call while core says it can be cancelled; it reads that here, so the screen above runs no more. */
@Composable
private fun CancelOnBack(
    cancellable: State<Boolean>,
    onCancel: () -> Unit,
) {
    BackHandler(enabled = cancellable.value, onBack = onCancel)
}

/**
 * The column of a restore over this device's copy: the logo, [title] and
 * [message], then [actions]. Centered when it fits, and scrolled when it
 * doesn't, such as on a phone held sideways.
 */
@Composable
internal fun OnboardingStartColumn(
    title: String,
    message: String,
    modifier: Modifier = Modifier,
    actions: @Composable ColumnScope.() -> Unit,
) {
    // The scroll keeps the screen's height as the column's minimum, so a
    // column that fits is centered in it.
    Column(
        modifier =
            modifier
                .fillMaxSize()
                .verticalScroll(rememberScrollState())
                .padding(ThemeSpace.page)
                .countsLayout("OnboardingStartColumn"),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        Logo(size = 120.dp, bob = false, glow = false)
        Spacer(modifier = Modifier.height(ThemeSpace.group))
        Text(text = title, style = ThemeText.title.style, textAlign = TextAlign.Center)
        Spacer(modifier = Modifier.height(ThemeSpace.group))
        Text(
            text = message,
            style = ThemeText.body.style,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            textAlign = TextAlign.Center,
        )
        Spacer(modifier = Modifier.height(ThemeSpace.page))
        actions()
    }
}

/**
 * The heading over a running restore; null when none is drawn. A join draws
 * its own headline inside its step.
 */
@Composable
private fun runningTitle(from: OnboardingStep.Attempt): String? =
    when (from) {
        is OnboardingStep.Invite -> null
        is OnboardingStep.JoinName -> null
        is OnboardingStep.Pair -> null
        is OnboardingStep.Restore -> RestoreText.of(from.entry).running?.let { stringResource(it) }
        is OnboardingStep.RestoreSaved -> RestoreText.RESTORE.running?.let { stringResource(it) }
        is OnboardingStep.FinishRestore -> RestoreText.RESTORE.running?.let { stringResource(it) }
        is OnboardingStep.ResumeRestore -> RestoreText.ADD.running?.let { stringResource(it) }
    }

/**
 * A restore or join running: what it waits on now, and Cancel while it can
 * be. A join is a step under the "Join library" bar, whose arrow, [onBack],
 * does what the system's Back does here.
 */
@Composable
fun OnboardingProgress(
    step: OnboardingStep.Running,
    onCancel: () -> Unit,
    modifier: Modifier = Modifier,
    onBack: () -> Unit,
) {
    val invite = (step.from as? OnboardingStep.Invite)?.invite
    if (invite != null) {
        JoinProgress(
            step = step,
            invite = invite,
            onCancel = onCancel,
            onBack = onBack,
            modifier = modifier.countsLayout("OnboardingProgress"),
        )
        return
    }
    val approval by step.approvalWait
    val waiting = approval
    if (step.from is OnboardingStep.Pair && waiting != null) {
        PairingWaitingStep(
            confirmation = waiting.confirmation,
            onBack = onBack,
            modifier = modifier.countsLayout("OnboardingProgress"),
        )
        return
    }
    val title = runningTitle(step.from)
    OnboardingContainer(modifier = modifier.countsLayout("OnboardingProgress")) {
        RunningLines(step, title = title)
        CancelWhileAllowed(step.cancellable, onCancel, gap = ThemeSpace.section + ThemeSpace.edge)
    }
}

/**
 * The line a restore or join shows while it runs: a counted step with its bar
 * (or the open's own step), else a spinner over what it waits on. [title]
 * sits under the spinner and over the status lines.
 */
@Composable
internal fun RunningLines(
    step: OnboardingStep.Running,
    title: String? = null,
) {
    // While the restore's open runs a step, its line stands in for the
    // spinner and the status, which it has moved past.
    val stepping = remember(step.openSteps) { mutableStateOf(false) }
    // A counted step's own bar stands in for the spinner.
    val counting = remember(step.steps) { mutableStateOf(false) }
    AndroidProgress(
        steps = step.openSteps,
        modifier = Modifier.widthIn(max = STEP_LINE_MAX_WIDTH),
        onStepping = { stepping.value = it },
    ) {
        SpinnerUnlessCounting(counting, gap = ThemeSpace.section)
    }
    title?.let {
        GapWhileStepping(stepping)
        Text(text = it, style = ThemeText.heading.style, textAlign = TextAlign.Center)
        Spacer(modifier = Modifier.height(ThemeSpace.related))
    }
    StatusUnlessStepping(stepping) {
        BootstrapStepLine(
            steps = step.steps,
            modifier = Modifier.widthIn(max = STEP_LINE_MAX_WIDTH),
            onStepping = { counting.value = it },
        ) {
            // Read here, so a new report runs only the lines it changes.
            StatusLines(step.state.value?.status)
        }
    }
}

/** The space over the title while the open's step shows; it reads [stepping] here. */
@Composable
private fun GapWhileStepping(stepping: State<Boolean>) {
    if (stepping.value) Spacer(modifier = Modifier.height(ThemeSpace.section).countsLayout("GapWhileStepping"))
}

/** [content], unless the open's step shows in its place; it reads [stepping] here. */
@Composable
private fun StatusUnlessStepping(
    stepping: State<Boolean>,
    content: @Composable () -> Unit,
) {
    if (!stepping.value) content()
}

/** Cancel, under a [gap], while core says the call can be cancelled; it reads that here, so only this runs when it changes. */
@Composable
internal fun CancelWhileAllowed(
    cancellable: State<Boolean>,
    onCancel: () -> Unit,
    gap: Dp = 0.dp,
) {
    if (!cancellable.value) return
    if (gap > 0.dp) Spacer(modifier = Modifier.height(gap))
    CancelButton(onCancel)
}

@Composable
internal fun CancelButton(onCancel: () -> Unit) {
    AndroidButton(kind = ButtonKind.TONAL, onClick = onCancel, modifier = Modifier.countsLayout("CancelButton")) {
        Text(stringResource(R.string.cancel))
    }
}

@Composable
private fun OnboardingContainer(
    modifier: Modifier = Modifier,
    content: @Composable ColumnScope.() -> Unit,
) {
    Column(
        modifier = modifier.fillMaxSize().padding(ThemeSpace.page).countsLayout("OnboardingContainer"),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
        content = content,
    )
}
