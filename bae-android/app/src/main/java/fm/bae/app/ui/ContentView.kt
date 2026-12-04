package fm.bae.app.ui

import android.content.Context
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SnackbarDuration
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.SnackbarResult
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.AppScreen
import fm.bae.app.AppSessionHolder
import fm.bae.app.BugReports
import fm.bae.app.FailedStep
import fm.bae.app.LibraryListing
import fm.bae.app.LocalBugReports
import fm.bae.app.OAuthProviders
import fm.bae.app.OpenLibrary
import fm.bae.app.R
import fm.bae.app.ScreenFailure
import fm.bae.app.ShortcutAction
import fm.bae.app.coreString
import fm.bae.app.data.SessionMessage
import fm.bae.app.ui.components.AndroidSnackbarOverlay
import fm.bae.app.ui.components.LaunchProblemBanner
import fm.bae.app.ui.components.LocalSnackbarLift
import fm.bae.app.ui.components.SnackbarLift
import fm.bae.app.ui.library.LibraryScreen
import fm.bae.app.ui.onboarding.OnboardingScreen
import fm.bae.app.ui.onboarding.RestoreOver
import fm.bae.app.ui.onboarding.WelcomeLibraryActions
import fm.bae.app.ui.playback.CastCodeDialog
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.channels.SendChannel
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.launch
import uniffi.bae_bridge.BridgeAudioOutputProblem
import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeLibraryState
import uniffi.bae_bridge.BridgePlaybackErrorReason
import uniffi.bae_bridge.bridgeRecoveryLines

/** App root: opens an existing library or onboards, then shows the library once open. */
@Composable
fun ContentView(
    oauthProviders: OAuthProviders?,
    oauthProvidersError: String?,
    startupFailure: ScreenFailure?,
    bugs: BugReports,
    shortcutAction: ShortcutAction?,
    onShortcutHandled: () -> Unit,
) {
    val context = LocalContext.current
    var screen by remember(startupFailure) {
        mutableStateOf<AppScreen>(
            startupFailure?.let(AppScreen::Failed) ?: AppScreen.Loading(AppScreen.LoadingWork.FINDING_LIBRARIES),
        )
    }

    // Reuse a session that is already open, else open the first discovered library or onboard.
    LaunchedEffect(startupFailure) {
        if (startupFailure != null) return@LaunchedEffect
        val open = AppSessionHolder.currentSession()
        if (open != null) {
            screen = AppScreen.LibraryOpen(open)
            return@LaunchedEffect
        }
        AppSessionHolder.openDiscoveredOrOnboard(context) { screen = it }
    }

    // One snackbar for the app, over every screen: an open library's messages
    // and, on any screen, a bug reported without crashing.
    val snackbarHostState = remember { SnackbarHostState() }
    val snackbarLift = remember { SnackbarLift() }
    val somethingWentWrong = context.coreString("core.error.category.internal")
    LaunchedEffect(bugs, snackbarHostState) {
        bugs.reported.collect {
            snackbarHostState.showSnackbar(
                message = somethingWentWrong,
                withDismissAction = true,
                duration = SnackbarDuration.Long,
            )
        }
    }
    val launchProblems =
        remember(oauthProvidersError) {
            listOfNotNull(oauthProvidersError?.let { signInSettingsProblem(context, it) })
        }
    BaeAppChrome {
        CompositionLocalProvider(LocalSnackbarLift provides snackbarLift) {
            Column(modifier = Modifier.fillMaxSize()) {
                // An open library lists these in its Activity sheet.
                if (screen !is AppScreen.LibraryOpen) LaunchProblemBanner(launchProblems)
                Box(modifier = Modifier.weight(1f)) {
                    CompositionLocalProvider(LocalBugReports provides bugs) {
                        AppScreenRouter(
                            screen = screen,
                            oauthProviders = oauthProviders,
                            oauthProvidersError = oauthProvidersError,
                            launchProblems = launchProblems,
                            shortcutAction = shortcutAction,
                            onShortcutHandled = onShortcutHandled,
                            snackbarHostState = snackbarHostState,
                            onScreen = { screen = it },
                        )
                    }
                }
            }
        }
        AndroidSnackbarOverlay(state = snackbarHostState, lift = snackbarLift)
    }
}

/** The background and safe-drawing inset every screen sits in, in the theme the root opened. */
@Composable
internal fun BaeAppChrome(content: @Composable () -> Unit) {
    Surface(
        modifier = Modifier.fillMaxSize(),
        color = MaterialTheme.colorScheme.background,
    ) {
        Box(modifier = Modifier.fillMaxSize().safeDrawingPadding()) {
            content()
        }
    }
}

@Composable
private fun AppScreenRouter(
    screen: AppScreen,
    oauthProviders: OAuthProviders?,
    oauthProvidersError: String?,
    launchProblems: List<AppProblem>,
    shortcutAction: ShortcutAction?,
    onShortcutHandled: () -> Unit,
    snackbarHostState: SnackbarHostState,
    onScreen: (AppScreen) -> Unit,
) {
    val context = LocalContext.current
    val scope = rememberScreenScope()
    val removalAsks = remember { Channel<BridgeLibrary>(Channel.CONFLATED) }
    val routing = Routing(context, scope, onScreen, removalAsks)
    when (val current = screen) {
        is AppScreen.InProgress -> {
            InProgressScreen(current)
        }

        AppScreen.Onboarding -> {
            OnboardingScreen(
                oauthProvidersError = oauthProvidersError,
                onBootstrapped = { result ->
                    scope.launch { AppSessionHolder.openBootstrapped(context, result, notice = null, onScreen) }
                },
                restoreOver = null,
                libraryActions =
                    WelcomeLibraryActions(
                        onOpen = { library -> routing.openListed(library) },
                        onFilesRemain = { error -> onScreen(AppScreen.RemovalIncomplete(error)) },
                        removalAsks = removalAsks,
                    ),
            )
        }

        is AppScreen.LibraryOpen -> {
            SessionScreen(current.session) {
                LibraryOpenScreen(
                    session = current.session,
                    libraries = AppSessionHolder.libraries,
                    launchProblems = launchProblems,
                    shortcutAction = shortcutAction,
                    onShortcutHandled = onShortcutHandled,
                    snackbarHostState = snackbarHostState,
                    actions = routing.sessionActions(current.session, oauthProviders),
                )
            }
        }

        is AppScreen.Recovery -> {
            RecoveryScreen(current, oauthProvidersError, onScreen)
        }

        is AppScreen.RemovalIncomplete -> {
            RemovalIncompleteScreen(
                error = current.error,
                onRetry = { scope.launch { AppSessionHolder.retryRemoval(context, onScreen) } },
            )
        }

        is AppScreen.Failed -> {
            FailedScreen(
                failure = current.failure,
                onRetry = { step -> routing.retry(step) },
            )
        }
    }
}

/** The screen that recovers a library that didn't open or can't sync, with its one call. */
@Composable
private fun RecoveryScreen(
    screen: AppScreen.Recovery,
    oauthProvidersError: String?,
    onScreen: (AppScreen) -> Unit,
) {
    val context = LocalContext.current
    val scope = rememberScreenScope()
    val libraryId = screen.libraryId
    val lines = remember { bridgeRecoveryLines() }
    when (val current = screen) {
        is AppScreen.ResetOffered -> {
            ResetOfferedRecovery(current, lines, onScreen)
        }

        is AppScreen.RestoreOffered -> {
            RestoreOverScreen(
                RestoreOver(
                    libraryId = libraryId,
                    title = stringResource(R.string.restore_device_title),
                    message = context.coreString("core.sync.restore_device.warning"),
                    // Going back opens the library again as it was.
                    onBack = { scope.launch { AppSessionHolder.openLibrary(context, libraryId, onScreen) } },
                    start = RestoreOver.Start.CODE,
                ),
                oauthProvidersError,
                onScreen,
            )
        }

        is AppScreen.ResetUnfinished -> {
            ResetUnfinishedScreen(
                error = current.error,
                lines = lines,
                onFinish = { scope.launch { AppSessionHolder.finishReset(context, libraryId, onScreen) } },
                onLeave = { AppSessionHolder.leaveRecovery(onScreen) },
            )
        }

        is AppScreen.RestoreUnfinished -> {
            RestoreOverScreen(
                RestoreOver(
                    libraryId = libraryId,
                    title = stringResource(R.string.finish_restore_title),
                    message = context.coreString(lines.restoreUnfinished),
                    // The library opens only once the restore finishes, so
                    // going back leaves it waiting.
                    onBack = { AppSessionHolder.leaveRecovery(onScreen) },
                    start = RestoreOver.Start.FINISH,
                ),
                oauthProvidersError,
                onScreen,
            )
        }

        is AppScreen.DeletionUnfinished -> {
            DeletionUnfinishedScreen(
                error = current.error,
                lines = lines,
                onFinish = { scope.launch { AppSessionHolder.finishDeletion(context, libraryId, onScreen) } },
                onLeave = { AppSessionHolder.leaveRecovery(onScreen) },
            )
        }
    }
}

/**
 * The person's current restore code restores a library over this device's
 * copy, or finishes such a restore that stopped partway, as [restoreOver]
 * says; the restored library opens.
 */
@Composable
private fun RestoreOverScreen(
    restoreOver: RestoreOver,
    oauthProvidersError: String?,
    onScreen: (AppScreen) -> Unit,
) {
    val context = LocalContext.current
    val scope = rememberScreenScope()
    OnboardingScreen(
        oauthProvidersError = oauthProvidersError,
        onBootstrapped = { result ->
            scope.launch { AppSessionHolder.openBootstrapped(context, result, notice = null, onScreen) }
        },
        restoreOver = restoreOver,
    )
}

/**
 * Go on with a library the list shows: open it, or finish the reset, restore
 * or removal of this device's copy that stopped partway, which only then
 * opens it.
 */
private fun Routing.openListed(library: BridgeLibrary) {
    when (val state = library.state) {
        is BridgeLibraryState.ReplacementUnfinished -> {
            scope.launch { AppSessionHolder.finish(context, library.id, state.by, onScreen) }
        }

        is BridgeLibraryState.DeletionUnfinished -> {
            onScreen(AppScreen.DeletionUnfinished(library.id, error = null))
        }

        is BridgeLibraryState.Openable, is BridgeLibraryState.Unreadable, is BridgeLibraryState.NameUnreadable -> {
            scope.launch { AppSessionHolder.openLibrary(context, library.id, onScreen) }
        }
    }
}

/**
 * Where the router's screens run what they ask of the app: in [scope], each
 * ending in a screen through [onScreen]. [removalAsks] takes each library the
 * Libraries screen closes to remove, for the welcome to ask about.
 */
private class Routing(
    val context: Context,
    val scope: CoroutineScope,
    val onScreen: (AppScreen) -> Unit,
    val removalAsks: SendChannel<BridgeLibrary>,
)

/** Run the step a failure screen shows again: list this device's libraries, or open the library. */
private fun Routing.retry(step: FailedStep) {
    scope.launch {
        when (step) {
            FailedStep.LibraryList -> {
                AppSessionHolder.openDiscoveredOrOnboard(context, onScreen)
            }

            is FailedStep.LibraryOpen -> {
                AppSessionHolder.openLibrary(context, step.libraryId, onScreen)
            }

            FailedStep.Startup, FailedStep.SecureStorage, FailedStep.DeviceReset, FailedStep.Removal -> {
                error("only a listing or an open offers Retry on a failure screen: $step")
            }
        }
    }
}

/** What the open library's screens ask of the app, each running in the routing's scope and ending in a screen. */
private fun Routing.sessionActions(
    session: OpenLibrary,
    oauthProviders: OAuthProviders?,
) = SessionActions(
    oauthProviders = oauthProviders,
    switchLibrary = { library -> openListed(library) },
    resetDevice = { reset ->
        scope.launch {
            AppSessionHolder.resetOffered(context, session.libraryId, reset, onScreen)
        }
    },
    restoreFromCode = { scope.launch { AppSessionHolder.presentDeviceRestore(context, onScreen) } },
    leaveLibrary = { askToRemove ->
        scope.launch {
            AppSessionHolder.closeForLibraries(context, onScreen)
            askToRemove?.let { removalAsks.trySend(it) }
        }
    },
    reloadLibraries = { scope.launch { AppSessionHolder.reloadLibraries(context) } },
)

/**
 * The open library UI and what the app's snackbar says over its screens: it
 * confirms Play next and Add to queue, since the now-playing bar is hidden
 * while nothing plays, and tells the person what failed — what they did, with
 * Retry, and what core reported with no screen of its own, to dismiss.
 */
@Composable
private fun LibraryOpenScreen(
    session: OpenLibrary,
    libraries: StateFlow<LibraryListing>,
    launchProblems: List<AppProblem>,
    shortcutAction: ShortcutAction?,
    onShortcutHandled: () -> Unit,
    snackbarHostState: SnackbarHostState,
    actions: SessionActions,
) {
    val appContext = LocalContext.current
    LaunchedEffect(session.playback, snackbarHostState) {
        session.playback.queueItemsAdded.collectLatest { count ->
            snackbarHostState.showSnackbar(
                appContext.resources.getQuantityString(R.plurals.queue_items_added, count, count),
            )
        }
    }
    val retryLabel = stringResource(R.string.retry)
    LaunchedEffect(session.messages, snackbarHostState) {
        session.messages.messages.collect { message ->
            showMessage(snackbarHostState, message, retryLabel)
        }
    }
    // A playback failure has no screen of its own: its snackbar shows wherever the person is while the session's
    // playbackFailure holds a failure, and a later failure replaces it. When the person closes the snackbar or it
    // times out, the app dismisses the failure. An AirPlay receiver that no longer accepts this device offers
    // Pair again…, which casts to it again.
    val playbackFailure by session.playbackFailure.collectAsState()
    val pairAgainLabel = stringResource(R.string.cast_pair_again)
    LaunchedEffect(session, playbackFailure, snackbarHostState) {
        val failure = playbackFailure ?: return@LaunchedEffect
        val error = session.errors.display(failure) ?: return@LaunchedEffect
        val pairingLost =
            (failure as? BridgePlaybackErrorReason.AudioOutput)?.problem as? BridgeAudioOutputProblem.AirPlayPairingLost
        val result =
            snackbarHostState.showSnackbar(
                message = error.line,
                actionLabel = pairingLost?.let { pairAgainLabel },
                withDismissAction = true,
                duration = SnackbarDuration.Long,
            )
        // Cast before dismissing: the dismissal ends this effect once core clears the failure.
        if (result == SnackbarResult.ActionPerformed && pairingLost != null) {
            session.castStart.cast(pairingLost.receiver)
        }
        session.dismissPlaybackFailure()
    }
    // An AirPlay receiver's request for its PIN or password, over whatever is on screen.
    val codeSheet by session.castStart.codeSheet.collectAsState()
    codeSheet?.let { sheet ->
        CastCodeDialog(
            sheet = sheet,
            onPair = session.castStart::pair,
            onCancel = session.castStart::cancelCode,
        )
    }
    // The Resume shortcut plays the queue that opening the library restored paused.
    LaunchedEffect(session, shortcutAction) {
        if (shortcutAction == ShortcutAction.RESUME) {
            session.appHandle.resume()
            onShortcutHandled()
        }
    }
    SessionPictures(session) {
        LibraryScreen(
            session = session,
            libraries = libraries,
            launchProblems = launchProblems,
            openSearch = shortcutAction == ShortcutAction.SEARCH,
            onSearchOpened = onShortcutHandled,
            actions = actions,
        )
    }
}

/** [message] as a snackbar: its Retry runs the failed action again; otherwise it only dismisses. */
private suspend fun showMessage(
    host: SnackbarHostState,
    message: SessionMessage,
    retryLabel: String,
) {
    val result =
        host.showSnackbar(
            message = message.error.line,
            actionLabel = message.retry?.let { retryLabel },
            withDismissAction = true,
            duration = SnackbarDuration.Long,
        )
    if (result == SnackbarResult.ActionPerformed) {
        message.retry?.invoke()
    }
}
