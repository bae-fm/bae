package fm.bae.app.ui.settings

import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.net.Uri
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fm.bae.app.BaeLogger
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.data.LibraryHome
import fm.bae.app.data.SyncLine
import fm.bae.app.performBridgeAction
import fm.bae.app.session.AppSessionHolder
import fm.bae.app.session.OpenLibrary
import fm.bae.app.session.PreparedReset
import fm.bae.app.ui.CountdownLine
import fm.bae.app.ui.LocalNowMs
import fm.bae.app.ui.SessionActions
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidCard
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidRow
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.components.ErrorAction
import fm.bae.app.ui.components.StatusTone
import fm.bae.app.ui.components.joinsTileAbove
import fm.bae.app.ui.components.openInBrowser
import fm.bae.app.ui.rememberScreenScope
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import uniffi.bae_bridge_settings.BridgeMemberAccess
import uniffi.bae_bridge_shared.BridgeCloudProvider
import uniffi.bae_bridge_shared.BridgeStorageLocation
import uniffi.bae_bridge_shared.BridgeSyncCause
import uniffi.bae_bridge_shared.BridgeSyncFix
import uniffi.bae_bridge_sync.BridgeComputerRoute
import uniffi.bae_bridge_sync.BridgeStorageSetup
import uniffi.bae_bridge_sync.BridgeStorageSetupRun
import java.time.Instant

private val logger = BaeLogger("bae.AndroidSettingsSyncContainer")

/** The padding of a cause inside the status card: the line under the status, then 10dp before what follows. */
private val CAUSE_PADDING =
    PaddingValues(start = ThemeSpace.edge, top = ThemeSpace.line, end = ThemeSpace.edge, bottom = 10.dp)

/** The padding of the fix button, which the design sets 14dp above the card's foot. */
private val FIX_PADDING =
    PaddingValues(start = ThemeSpace.edge, top = ThemeSpace.line, end = ThemeSpace.edge, bottom = 14.dp)

/** The padding of the time of the last sync, the card's last line. */
private val LAST_SYNCED_PADDING = PaddingValues(start = ThemeSpace.edge, end = ThemeSpace.edge, bottom = 14.dp)

/**
 * Runs the fix a sync state offers. Restoring with the person's code
 * closes the library for the restore screen.
 */
private class SyncFixRunner(
    private val session: OpenLibrary,
    private val actions: SessionActions,
    private val context: Context,
    private val scope: CoroutineScope,
) {
    var error by mutableStateOf<DisplayError?>(null)

    /** Runs the reconnect a sign-in asks for, with its steps while it runs. */
    val signIns = StorageSetupRunner(session, scope, onError = { error = it })

    /** The S3 key dialog, which an S3 sign-in opens as Replace key does. */
    val keyReplacement =
        S3KeyReplacement(
            scope = scope,
            useAccessKey = session.appHandle.syncArea::useAccessKey,
            display = session.errors::display,
            makeCancellation = session.newCancellation,
        )

    /** The reset the person is shown the warning of; null while none is. */
    var resetting by mutableStateOf<PreparedReset?>(null)

    fun perform(
        operation: String,
        action: suspend () -> Unit,
    ) {
        error = null
        scope.launch {
            performBridgeAction(logger, operation, session.errors, { error = it }, action)
        }
    }

    /** Runs the fix a sync state offers. */
    fun runFix(fix: BridgeSyncFix) {
        val handle = session.appHandle
        when (fix) {
            BridgeSyncFix.RetryNow -> {
                session.messages.startRetrySync(handle.syncArea::retryNow)
            }

            BridgeSyncFix.Reconnect -> {
                perform("reconnect sync") { handle.syncArea.reconnectSync() }
            }

            BridgeSyncFix.CheckForUpdates -> {
                error = openStoreListing(context)
            }

            is BridgeSyncFix.SignIn -> {
                signIn(fix.provider)
            }

            BridgeSyncFix.EnterAccessKey -> {
                keyReplacement.open()
            }

            BridgeSyncFix.EnterRestoreCode -> {
                actions.restoreFromCode()
            }

            is BridgeSyncFix.ResetDevice, BridgeSyncFix.RemoveFromThisDevice -> {
                runDeviceFix(fix)
            }

            is BridgeSyncFix.OpenInBrowser -> {
                error = openInBrowser(context, fix.folder.webUrl, R.string.settings_folder_no_app)
            }

            // iCloud isn't reachable from Android, so no library here is signed out of it.
            BridgeSyncFix.OpenSystemSettings -> {
                error("$fix is offered for iCloud, which Android doesn't reach")
            }

            // Android lets bae use the local network without asking the person.
            BridgeSyncFix.TurnOnLocalNetwork -> {
                error("$fix is offered where the system asks for the local network, which Android doesn't")
            }
        }
    }

    /** The fixes that act on this device and its library rather than on sync. */
    private fun runDeviceFix(fix: BridgeSyncFix) {
        when (fix) {
            is BridgeSyncFix.ResetDevice -> {
                perform("prepare the device reset") {
                    resetting = AppSessionHolder.prepareDeviceReset(context, session.libraryId)
                }
            }

            BridgeSyncFix.RemoveFromThisDevice -> {
                actions.leaveLibrary(null)
            }

            else -> {
                error("$fix is not a fix on this device")
            }
        }
    }

    /**
     * Sign in to the library's storage again: a new S3 key, which the S3 key dialog asks for, or the provider's
     * sign-in.
     */
    private fun signIn(provider: BridgeCloudProvider) {
        if (provider == BridgeCloudProvider.S3) {
            keyReplacement.open()
            return
        }
        val providers = actions.oauthProviders
        if (providers == null) {
            error = DisplayError(context.getString(R.string.oauth_unconfigured))
        } else {
            setUp("sign in to $provider again") { setup ->
                providers.signInAgain(session.appHandle.syncArea, setup)
            }
        }
    }

    private fun setUp(
        operation: String,
        setUp: suspend (setup: BridgeStorageSetupRun) -> BridgeStorageSetup,
    ) {
        error = null
        scope.launch { signIns.run(operation, setUp) }
    }
}

/**
 * The Sync page: the state sync is in, with its cause, its fix and when sync last finished; then the library's
 * storage and its restore code.
 */
@Composable
fun AndroidSettingsSyncContainer(
    session: OpenLibrary,
    actions: SessionActions,
    modifier: Modifier = Modifier,
    onBack: () -> Unit,
) {
    val line = session.syncStatusStore.line.collectAsState()
    val context = LocalContext.current
    val scope = rememberScreenScope()
    val runner = remember(session) { SyncFixRunner(session, actions, context, scope) }
    val route = session.syncStatusStore.route.collectAsState()
    val recorded = session.configStore.recordedStorage.collectAsState()
    val hasLocation by remember { derivedStateOf { recorded.value.location != null } }

    // The restore code is made once per visit, whether or not its section is on screen.
    val restoreCode =
        rememberRestoreCodeReveal(
            enabled = hasLocation,
            generate = { session.appHandle.settingsArea.generateRestoreCode() },
        )

    AndroidSettingsSync(
        line = { line.value },
        notices = {
            UndoneSetupNotice(session)
            runner.signIns.steps?.let { StorageSetupLine(it) }
            runner.error?.let { AndroidNotice(it) }
        },
        location = { recorded.value.location },
        route = { route.value },
        access = { recorded.value.access },
        keyLine = { runner.keyReplacement.line },
        onReplaceKey = runner.keyReplacement::open,
        onDismissKeyLine = runner.keyReplacement::dismissLine,
        restoreCode = { restoreCode.state },
        onBack = onBack,
        onFix = runner::runFix,
        onShowRestoreCode = restoreCode::show,
        onHideRestoreCode = restoreCode::hide,
        onPrintRestoreCode = { code, place -> printRestoreCode(context, RestoreCodePage.of(context, code, place)) },
        modifier = modifier.countsLayout("AndroidSettingsSyncContainer"),
    )
    SyncDialogs(runner = runner, actions = actions, home = { LibraryHome.of(recorded.value.location) })
}

/**
 * The Sync page over what it shows: the state of sync with its fix, [notices] of setups and failed actions, then the
 * library's [location] with the access key the library records for the person, [access], and its restore code. A
 * library that a computer keeps has that computer's section in the storage's place, while this device reaches it by a
 * [route]. [keyLine] reads the line after an S3 key call, which [onDismissKeyLine] dismisses; Replace key calls
 * [onReplaceKey].
 */
@Composable
fun AndroidSettingsSync(
    line: () -> SyncLine,
    notices: @Composable ColumnScope.() -> Unit,
    location: () -> BridgeStorageLocation?,
    route: () -> BridgeComputerRoute?,
    access: () -> BridgeMemberAccess?,
    keyLine: () -> S3KeyReplacement.Line?,
    onReplaceKey: () -> Unit,
    onDismissKeyLine: () -> Unit,
    restoreCode: () -> RestoreCodeState,
    onBack: () -> Unit,
    onFix: (BridgeSyncFix) -> Unit,
    onShowRestoreCode: () -> Unit,
    onHideRestoreCode: () -> Unit,
    modifier: Modifier = Modifier,
    onPrintRestoreCode: (code: String, location: BridgeStorageLocation) -> Unit,
) {
    AndroidScreen(
        title = stringResource(R.string.settings_sync),
        onBack = onBack,
        modifier = modifier.fillMaxSize().countsLayout("AndroidSettingsSync"),
    ) {
        LazyColumn(
            modifier = Modifier.fillMaxSize(),
            contentPadding = PaddingValues(ThemeSpace.edge),
            verticalArrangement = Arrangement.spacedBy(ThemeSpace.related),
        ) {
            // One item: an item of its own that the notices left empty would still add a gap.
            item {
                Column(verticalArrangement = Arrangement.spacedBy(ThemeSpace.related)) {
                    AndroidSyncStatus(line = line(), onFix = onFix)
                    notices()
                }
            }
            location()?.let { place ->
                val home = LibraryHome.of(place)
                when (home) {
                    LibraryHome.Cloud -> {
                        item {
                            StorageSection(
                                location = place,
                                access = access(),
                                keyLine = keyLine,
                                onReplaceKey = onReplaceKey,
                                onDismissKeyLine = onDismissKeyLine,
                            )
                        }
                    }

                    is LibraryHome.Computer -> {
                        // The status above already says that the computer does not answer.
                        route()?.let { item { AndroidKeptOn(computer = home.name, route = it) } }
                    }
                }
                item {
                    AndroidRestoreCode(
                        home = home,
                        needsS3Key = place is BridgeStorageLocation.S3,
                        state = restoreCode(),
                        onShow = onShowRestoreCode,
                        onHide = onHideRestoreCode,
                        onPrint = { code -> onPrintRestoreCode(code, place) },
                    )
                }
            }
        }
    }
}

/** A storage setup that ended undone with no setup screen there to hear it: why, and Dismiss. */
@Composable
private fun UndoneSetupNotice(session: OpenLibrary) {
    val scope = rememberScreenScope()
    val undone by session.syncStatusStore.undoneSetup.collectAsState()
    var dismissing by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<DisplayError?>(null) }
    undone?.let { setup ->
        AndroidNotice(
            setup.error,
            action =
                ErrorAction(stringResource(R.string.dismiss), enabled = !dismissing) {
                    dismissing = true
                    error = null
                    scope.launch {
                        performBridgeAction(
                            logger,
                            "dismiss the undone storage setup",
                            session.errors,
                            { error = it },
                        ) {
                            session.appHandle.syncArea.dismissUndoneStorageSetup(setup.operation)
                        }
                        dismissing = false
                    }
                },
            modifier = Modifier.countsLayout("UndoneSetupNotice"),
        )
    }
    error?.let { AndroidNotice(it) }
}

/** The dialogs a fix opens. */
@Composable
private fun SyncDialogs(
    runner: SyncFixRunner,
    actions: SessionActions,
    home: () -> LibraryHome,
) {
    // Only whether the dialog is open runs this; the dialog's own states run the dialog.
    val keyDialogOpen by remember(runner) { derivedStateOf { runner.keyReplacement.sheet != null } }
    if (keyDialogOpen) {
        S3KeyDialog(
            // The dialog shows only while the sheet is open.
            sheet = { checkNotNull(runner.keyReplacement.sheet) },
            onSave = runner.keyReplacement::save,
            onCancel = runner.keyReplacement::cancel,
        )
    }
    runner.resetting?.let { prepared ->
        DeviceResetDialog(
            prepared = prepared,
            from = home(),
            onConfirm = {
                runner.resetting = null
                actions.resetDevice(prepared.reset)
            },
            onDismiss = { runner.resetting = null },
        )
    }
}

/**
 * The top of the page: the state in words and the color core gives it, then its cause with any countdown under it, its
 * fix and when sync last finished, each only when core sends one. Until the status is first read it shows nothing.
 */
@Composable
fun AndroidSyncStatus(
    line: SyncLine,
    onFix: (BridgeSyncFix) -> Unit,
) {
    val context = LocalContext.current
    val nowMs = LocalNowMs.current
    when (line) {
        SyncLine.Checking -> {
            Unit
        }

        SyncLine.Unreadable -> {
            AndroidCard(modifier = Modifier.countsLayout("AndroidSyncStatus")) {
                AndroidRow(
                    title = stringResource(R.string.sync_status),
                    subtitle = stringResource(R.string.settings_sync_unreadable),
                    tone = StatusTone.DANGER,
                )
            }
        }

        is SyncLine.Read -> {
            val shown = line.shown
            val fixLabel = shown.fix?.let { syncFixLabel(it) }
            AndroidCard(modifier = Modifier.countsLayout("AndroidSyncStatus")) {
                AndroidRow(
                    title = stringResource(R.string.sync_status),
                    subtitle = syncStatusText(context, shown),
                    tone = shown.tone.statusTone(),
                    followed = shown.cause != null || fixLabel != null || shown.lastSynced != null,
                )
                shown.cause?.let { cause ->
                    Column(
                        modifier = Modifier.joinsTileAbove().padding(CAUSE_PADDING),
                        verticalArrangement = Arrangement.spacedBy(ThemeSpace.inline),
                    ) {
                        Text(
                            text = syncCauseText(context, cause, Instant.ofEpochMilli(nowMs())),
                            style = ThemeText.body.style,
                        )
                        (cause as? BridgeSyncCause.Message)?.countdown?.let { countdown ->
                            CountdownLine(
                                countdown = countdown,
                                style = ThemeText.body.style,
                                color = LocalContentColor.current,
                            )
                        }
                    }
                }
                shown.fix?.let { fix ->
                    fixLabel?.let { label ->
                        // The Row lets the button take its own width; a card's child is as wide as the card.
                        Row(modifier = Modifier.joinsTileAbove().padding(FIX_PADDING)) {
                            AndroidButton(onClick = { onFix(fix) }) {
                                Text(label)
                            }
                        }
                    }
                }
                shown.lastSynced?.let { moment -> SyncLastSyncedLine(moment) }
            }
        }
    }
}

/** When sync last finished, in words against the clock. */
@Composable
private fun SyncLastSyncedLine(moment: Instant) {
    val nowMs = LocalNowMs.current
    Text(
        text = stringResource(R.string.sync_last_synced, syncLastSyncedText(moment, Instant.ofEpochMilli(nowMs()))),
        style = ThemeText.body.style,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
        modifier = Modifier.joinsTileAbove().padding(LAST_SYNCED_PADDING).countsLayout("SyncLastSyncedLine"),
    )
}

/** The words on a fix's button: this app's own, but for the ones core words. Nothing for a fix Android never gets. */
@Composable
private fun syncFixLabel(fix: BridgeSyncFix): String? {
    val context = LocalContext.current
    return when (fix) {
        BridgeSyncFix.RetryNow -> context.coreString("core.activity.retry_now")

        BridgeSyncFix.Reconnect -> context.coreString("core.pending.action.reconnect")

        BridgeSyncFix.CheckForUpdates -> stringResource(R.string.sync_fix_update)

        is BridgeSyncFix.SignIn -> stringResource(R.string.sync_fix_sign_in, cloudProviderLabel(fix.provider))

        BridgeSyncFix.EnterAccessKey -> stringResource(R.string.sync_fix_sign_in_s3)

        is BridgeSyncFix.ResetDevice -> context.coreString(fix.words)

        BridgeSyncFix.EnterRestoreCode -> context.coreString("core.sync.enter_restore_code")

        BridgeSyncFix.RemoveFromThisDevice -> stringResource(R.string.sync_fix_remove)

        is BridgeSyncFix.OpenInBrowser -> stringResource(R.string.settings_open_in_browser)

        // iCloud signs in from the system's settings, which no Android library is on, and Android asks nobody for the
        // local network.
        BridgeSyncFix.OpenSystemSettings, BridgeSyncFix.TurnOnLocalNetwork -> null
    }
}

/** Open bae's page in the device's app store; the error to show when no store can open it. */
private fun openStoreListing(context: Context): DisplayError? =
    try {
        context.startActivity(
            Intent(Intent.ACTION_VIEW, Uri.parse("market://details?id=${context.packageName}"))
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
        )
        null
    } catch (e: ActivityNotFoundException) {
        logger.warning("no app store can open bae's listing", e)
        DisplayError(context.getString(R.string.pending_update_no_store))
    }
