package fm.bae.app.activity

import android.content.Context
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import fm.bae.app.BaeLogger
import fm.bae.app.DisplayError
import fm.bae.app.ErrorDisplays
import fm.bae.app.FailedStep
import fm.bae.app.LocalCoreWaits
import fm.bae.app.LocaleErrorDisplays
import fm.bae.app.R
import fm.bae.app.ScreenFailure
import fm.bae.app.coreString
import fm.bae.app.data.LibraryHome
import fm.bae.app.session.AppScreen
import fm.bae.app.session.AppSessionHolder
import fm.bae.app.session.BaeApp
import fm.bae.app.session.DeviceResetRun
import fm.bae.app.session.PreparedReset
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.components.ErrorAction
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.ScreenFailureNotice
import fm.bae.app.ui.components.StatusTone
import fm.bae.app.ui.components.retryAction
import fm.bae.app.ui.settings.DeviceResetDialog
import fm.bae.app.ui.welcome.RestoreOver
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import uniffi.bae_bridge.BridgeDeviceReset
import uniffi.bae_bridge.BridgeRecoveryLines
import uniffi.bae_bridge_shared.BridgeException

private val logger = BaeLogger("bae.LibraryLifecycleScreens")

/**
 * bae can't open this device's copy of the library, and only a device reset
 * fixes it; the screen offers the reset after its warning. After a failed
 * open, the notice says the library did not open and that its data is wrong,
 * and Details shows why. With no failure, as when the person cancelled a reset
 * or the Sync page offered it, the screen says the reset's line. When a reset
 * fails, the notice's title names the step that failed instead, and Retry
 * resets again without the warning the person already accepted, with the
 * notice that the failed reset was to show. When the provider refused the
 * sign-in the reset started from, the notice names the provider and Sign in
 * again… takes Retry's place: it signs in, then resets. Back leaves
 * without resetting. Preparing the reset reads this device's state and can
 * fail; a failed preparation shows the same notice and Retry as a failed
 * reset. [from] is where the library is loaded from, null where the app has
 * not read it.
 */
@Composable
fun AndroidWelcomeReset(
    libraryId: String,
    from: LibraryHome?,
    error: ScreenFailure?,
    lines: BridgeRecoveryLines,
    prepare: () -> PreparedReset,
    errors: ErrorDisplays,
    onReset: (BridgeDeviceReset, DisplayError?) -> Unit,
    onSignIn: (BridgeDeviceReset, ScreenFailure) -> Unit,
    modifier: Modifier = Modifier,
    onLeave: () -> Unit,
) {
    val context = LocalContext.current
    var offered by remember(libraryId) { mutableStateOf<PreparedReset?>(null) }
    var prepareFailure by remember(libraryId, error) { mutableStateOf<ScreenFailure?>(null) }
    BackHandler(onBack = onLeave)

    // Runs [then] on the prepared reset; a failed preparation replaces the screen's failure and keeps [notice],
    // which the reset was to show.
    fun prepared(
        notice: DisplayError?,
        then: (PreparedReset) -> Unit,
    ) {
        try {
            prepareFailure = null
            then(prepare())
        } catch (e: BridgeException) {
            logger.error("preparing the device reset for $libraryId failed", e)
            prepareFailure = ScreenFailure.resetFailed(e, errors, notice)
        }
    }
    val offer = ErrorAction(context.resetButton(from)) { prepared(notice = null) { offered = it } }
    val shown = prepareFailure ?: error
    val step = shown?.step
    val reason = shown?.error
    when {
        shown != null && step is FailedStep.DeviceReset -> {
            val signIn =
                ErrorAction(
                    stringResource(R.string.sign_in_again),
                ) { prepared(step.notice) { onSignIn(it.reset, shown) } }
            val retry = reason.retryAction { prepared(step.notice) { onReset(it.reset, step.notice) } }
            AndroidNotice(
                title = context.resetFailedTitle(step, from),
                advice = shown.signedOutLine,
                error = reason,
                look = NoticeLook.CENTERED,
                action = if (step.offersSignIn) signIn else retry,
                modifier = modifier.countsLayout("AndroidWelcomeReset"),
            )
        }

        // After a failed open, the notice names the failed step, says the data is wrong and offers the reset.
        step is FailedStep.LibraryOpen -> {
            AndroidNotice(
                title = context.coreString(step.titleKey),
                advice = stringResource(R.string.library_data_wrong),
                error = reason,
                look = NoticeLook.CENTERED,
                action = offer,
                modifier = modifier.countsLayout("AndroidWelcomeReset"),
            )
        }

        else -> {
            AndroidNotice(
                title = context.coreString(lines.deviceResetRequired),
                advice = null,
                error = null,
                look = NoticeLook.CENTERED,
                action = offer,
                modifier = modifier.countsLayout("AndroidWelcomeReset"),
            )
        }
    }
    offered?.let { prepared ->
        DeviceResetDialog(
            prepared = prepared,
            from = from,
            onConfirm = {
                offered = null
                onReset(prepared.reset, null)
            },
            onDismiss = { offered = null },
        )
    }
}

/** The button that asks for a reset [from] the library's home. */
private fun Context.resetButton(from: LibraryHome?): String =
    when (from) {
        LibraryHome.Cloud, null -> getString(R.string.reset_device)
        is LibraryHome.Computer -> coreString("core.sync.reset_from_computer", mapOf("computer" to from.name))
    }

/** The title of a reset [from] the library's home that failed in [step]. */
private fun Context.resetFailedTitle(
    step: FailedStep.DeviceReset,
    from: LibraryHome?,
): String =
    when (from) {
        LibraryHome.Cloud, null -> coreString(step.titleKey)
        is LibraryHome.Computer -> getString(R.string.reset_from_computer_failed, from.name)
    }

/**
 * [AndroidWelcomeReset] for [screen], whose reset a failure shows this screen again for, with why. The reset runs in
 * [scope], which outlives this screen: the reset's progress screen replaces this one while it runs.
 */
@Composable
internal fun ResetOfferedRecovery(
    screen: AppScreen.ResetOffered,
    lines: BridgeRecoveryLines,
    scope: CoroutineScope,
    modifier: Modifier = Modifier,
    onScreen: (AppScreen) -> Unit,
) {
    val context = LocalContext.current
    val coreWaits = LocalCoreWaits.current
    val libraryId = screen.libraryId
    AndroidWelcomeReset(
        libraryId = libraryId,
        from = screen.from,
        error = screen.error,
        lines = lines,
        prepare = { AppSessionHolder.prepareDeviceReset(context, libraryId) },
        errors = remember(context) { LocaleErrorDisplays(context) },
        onReset = { reset, notice ->
            scope.launch {
                val run = DeviceResetRun(libraryId, screen.from, notice) { setup -> reset.confirm(setup) }
                AppSessionHolder.resetDevice(context, coreWaits, run, onScreen)
            }
        },
        onSignIn = { reset, failure ->
            scope.launch {
                val run =
                    DeviceResetRun(libraryId, screen.from, failure.resetNotice, shownBefore = failure) { setup ->
                        // Nothing cancels this: the person gives up a sign-in by closing the provider's page.
                        val libraries = (context.applicationContext as BaeApp).libraries
                        reset.confirmSignedIn(setup, libraries.newCancellation())
                    }
                AppSessionHolder.resetDevice(context, coreWaits, run, onScreen)
            }
        },
        onLeave = { AppSessionHolder.leaveRecovery(onScreen) },
        modifier = modifier.countsLayout("ResetOfferedRecovery"),
    )
}

/**
 * A reset of this device's copy stopped partway, and finishing it failed, as
 * [error] says; finishing tries again from what core kept, without the
 * warning the person already accepted. When the provider refused the sign-in
 * the reset kept, the screen names the provider and offers Sign in again…
 * instead, which signs in, then finishes. With no [error], the screen says the
 * reset didn't finish. Back leaves, keeping the library waiting for it.
 */
@Composable
fun AndroidWelcomeResetUnfinished(
    error: ScreenFailure?,
    lines: BridgeRecoveryLines,
    onFinish: () -> Unit,
    onSignIn: (ScreenFailure) -> Unit,
    modifier: Modifier = Modifier,
    onLeave: () -> Unit,
) {
    val context = LocalContext.current
    BackHandler(onBack = onLeave)
    val finish = ErrorAction(stringResource(R.string.finish_reset), onClick = onFinish)
    if (error == null) {
        AndroidNotice(
            title = context.coreString(lines.resetUnfinished),
            advice = null,
            error = null,
            tone = StatusTone.WARNING,
            look = NoticeLook.CENTERED,
            action = finish,
            modifier = modifier.countsLayout("AndroidWelcomeResetUnfinished"),
        )
    } else {
        val signIn = ErrorAction(stringResource(R.string.sign_in_again)) { onSignIn(error) }
        AndroidNotice(
            title = context.coreString(error.step.titleKey),
            advice = error.signedOutLine,
            error = error.error,
            look = NoticeLook.CENTERED,
            action = if (error.offersSignIn) signIn else finish,
            modifier = modifier.countsLayout("AndroidWelcomeResetUnfinished"),
        )
    }
}

/**
 * Removing a library from this device stopped partway, after this device
 * began leaving it; finishing removes it. Leaving keeps the library waiting
 * for it.
 */
@Composable
internal fun DeletionUnfinishedScreen(
    error: ScreenFailure?,
    lines: BridgeRecoveryLines,
    onFinish: () -> Unit,
    modifier: Modifier = Modifier,
    onLeave: () -> Unit,
) {
    val context = LocalContext.current
    BackHandler(onBack = onLeave)
    LifecycleMessage(
        context.coreString(lines.deletionUnfinished),
        modifier = modifier.countsLayout("DeletionUnfinishedScreen"),
    ) {
        error?.let { ScreenFailureNotice(it) }
        AndroidButton(onClick = onFinish) { Text(stringResource(R.string.finish_removal)) }
        AndroidButton(kind = ButtonKind.TEXT, onClick = onLeave) { Text(stringResource(R.string.cancel)) }
    }
}

/**
 * A library left its store, but deleting this device's files for it failed; this screen offers Retry when
 * core reports that a second attempt can succeed ([canRetry]). The library already left its store, so there is no
 * library for Reset from cloud.
 */
@Composable
fun RemovalIncompleteScreen(
    error: DisplayError?,
    canRetry: Boolean,
    modifier: Modifier = Modifier,
    onRetry: () -> Unit,
) {
    val context = LocalContext.current
    Box(
        modifier = modifier.fillMaxSize().countsLayout("RemovalIncompleteScreen"),
        contentAlignment = Alignment.Center,
    ) {
        AndroidNotice(
            title = context.coreString("ui.load_error.removal.title"),
            advice = null,
            error = error,
            look = NoticeLook.CENTERED,
            action =
                if (canRetry) {
                    ErrorAction(stringResource(R.string.retry), onClick = onRetry)
                } else {
                    null
                },
        )
    }
}

@Composable
private fun LifecycleMessage(
    message: String,
    modifier: Modifier = Modifier,
    content: @Composable () -> Unit,
) {
    Column(
        modifier = modifier.fillMaxSize().padding(ThemeSpace.page).countsLayout("LifecycleMessage"),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.group, Alignment.CenterVertically),
    ) {
        Text(
            text = message,
            style = ThemeText.body.style,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            textAlign = TextAlign.Center,
        )
        content()
    }
}

/**
 * The restore a device offers over its library's copy, [from] where the library is kept: going back opens the library
 * again as it was.
 */
internal fun offeredRestore(
    context: Context,
    libraryId: String,
    from: LibraryHome,
    scope: CoroutineScope,
    onScreen: (AppScreen) -> Unit,
) = RestoreOver(
    libraryId = libraryId,
    title = context.getString(R.string.restore_device_title),
    message =
        when (from) {
            LibraryHome.Cloud -> context.coreString("core.sync.restore_device.warning")
            is LibraryHome.Computer -> context.getString(R.string.restore_from_computer_warning, from.name)
        },
    onBack = { scope.launch { AppSessionHolder.openLibrary(context, libraryId, onScreen) } },
    start = RestoreOver.Start.CODE,
)
