package fm.bae.app.activity

import android.content.Context
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SnackbarHostState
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
import fm.bae.app.BugReports
import fm.bae.app.CoreWaits
import fm.bae.app.DisplayError
import fm.bae.app.FailedStep
import fm.bae.app.LocalBugReports
import fm.bae.app.LocalCoreWaits
import fm.bae.app.OAuthProviders
import fm.bae.app.R
import fm.bae.app.ScreenFailure
import fm.bae.app.coreString
import fm.bae.app.data.CastStart
import fm.bae.app.data.SessionMessage
import fm.bae.app.data.homeNow
import fm.bae.app.session.AppScreen
import fm.bae.app.session.AppSessionHolder
import fm.bae.app.session.DeviceResetRun
import fm.bae.app.session.LibraryListing
import fm.bae.app.session.OpenLibrary
import fm.bae.app.session.removalIncomplete
import fm.bae.app.ui.AppProblem
import fm.bae.app.ui.SessionActions
import fm.bae.app.ui.components.AndroidSnackbarOverlay
import fm.bae.app.ui.components.LaunchProblemBanner
import fm.bae.app.ui.components.LocalSnackbarLift
import fm.bae.app.ui.components.SnackbarLift
import fm.bae.app.ui.playback.AndroidPlaybackCastPin
import fm.bae.app.ui.rememberScreenScope
import fm.bae.app.ui.signInSettingsProblem
import fm.bae.app.ui.welcome.OnboardingScreen
import fm.bae.app.ui.welcome.RestoreOver
import fm.bae.app.ui.welcome.WelcomeLibraryActions
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.channels.ReceiveChannel
import kotlinx.coroutines.channels.SendChannel
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.receiveAsFlow
import kotlinx.coroutines.launch
import uniffi.bae_bridge.BridgeBootstrapResult
import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeLibraryState
import uniffi.bae_bridge.BridgeUnfinishedRemoval
import uniffi.bae_bridge.bridgeRecoveryLines

/** App root: opens an existing library or onboards, then shows the library once open. */
@Composable
fun ContentView(
    oauthProviders: OAuthProviders?,
    oauthProvidersError: String?,
    startupFailure: ScreenFailure?,
    bugs: BugReports,
    closeFailures: ReceiveChannel<DisplayError>,
    shortcuts: Flow<ShortcutAction>,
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
    // and, on any screen, a bug reported without crashing or a failed close.
    val snackbarHostState = remember { SnackbarHostState() }
    val snackbarLift = remember { SnackbarLift() }
    LaunchedEffect(bugs, snackbarHostState) {
        bugs.reported.collect { showBugSnackbar(snackbarHostState, context) }
    }
    val retryLabel = stringResource(R.string.retry)
    LaunchedEffect(closeFailures, snackbarHostState) {
        for (failure in closeFailures) {
            showSessionMessageSnackbar(snackbarHostState, SessionMessage(failure, retry = null), retryLabel)
        }
    }
    val launchProblems =
        remember(oauthProvidersError) {
            listOfNotNull(oauthProvidersError?.let { signInSettingsProblem(context, it) })
        }
    BaeAppChrome(modifier = Modifier.countsLayout("ContentView")) {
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
                            shortcuts = shortcuts,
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
internal fun BaeAppChrome(
    modifier: Modifier = Modifier,
    content: @Composable () -> Unit,
) {
    Surface(
        modifier = modifier.fillMaxSize().countsLayout("BaeAppChrome"),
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
    shortcuts: Flow<ShortcutAction>,
    snackbarHostState: SnackbarHostState,
    modifier: Modifier = Modifier,
    onScreen: (AppScreen) -> Unit,
) {
    val context = LocalContext.current
    val scope = rememberScreenScope()
    val coreWaits = LocalCoreWaits.current
    val removalAsks = remember { Channel<BridgeLibrary>(Channel.CONFLATED) }
    val routing = Routing(context, coreWaits, scope, onScreen, removalAsks)
    val root = modifier.countsLayout("AppScreenRouter")
    when (val current = screen) {
        is AppScreen.InProgress -> {
            AndroidWelcomeOpening(current, modifier = root)
        }

        AppScreen.Onboarding -> {
            OnboardingScreen(
                modifier = root,
                oauthProvidersError = oauthProvidersError,
                onBootstrapped = { result -> routing.openBootstrapped(result) },
                restoreOver = null,
                libraryActions =
                    WelcomeLibraryActions(
                        onOpen = { library -> routing.openListed(library) },
                        onFilesRemain = routing::showRemovalIncomplete,
                        removalAsks = removalAsks,
                    ),
            )
        }

        is AppScreen.LibraryOpen -> {
            SessionScreen(current.session) {
                LibraryOpenScreen(
                    modifier = root,
                    session = current.session,
                    libraries = AppSessionHolder.libraries,
                    launchProblems = launchProblems,
                    shortcuts = shortcuts,
                    snackbarHostState = snackbarHostState,
                    actions = routing.sessionActions(current.session, oauthProviders),
                )
            }
        }

        is AppScreen.Recovery -> {
            RecoveryScreen(current, oauthProvidersError, scope, modifier = root, onScreen = onScreen)
        }

        is AppScreen.RemovalIncomplete -> {
            RemovalIncompleteScreen(
                modifier = root,
                error = current.error,
                canRetry = current.canRetry,
                onRetry = { scope.launch { AppSessionHolder.retryRemoval(context, onScreen) } },
            )
        }

        is AppScreen.Failed -> {
            AndroidWelcomeOpeningFailed(
                modifier = root,
                failure = current.failure,
                onRetry = { step -> routing.retry(step) },
            )
        }
    }
}

/**
 * The screen that recovers a library that didn't open or can't sync, with its one call. The call runs in [scope],
 * which outlives this screen: the call's progress screen replaces this one while the call runs.
 */
@Composable
private fun RecoveryScreen(
    screen: AppScreen.Recovery,
    oauthProvidersError: String?,
    scope: CoroutineScope,
    modifier: Modifier = Modifier,
    onScreen: (AppScreen) -> Unit,
) {
    val context = LocalContext.current
    val coreWaits = LocalCoreWaits.current
    val libraryId = screen.libraryId
    val lines = remember { bridgeRecoveryLines() }
    val root = modifier.countsLayout("RecoveryScreen")
    when (val current = screen) {
        is AppScreen.ResetOffered -> {
            ResetOfferedRecovery(current, lines, scope, modifier = root, onScreen = onScreen)
        }

        is AppScreen.RestoreOffered -> {
            RestoreOverScreen(
                offeredRestore(context, libraryId, current.from, scope, onScreen),
                oauthProvidersError,
                scope,
                modifier = root,
                onScreen = onScreen,
            )
        }

        is AppScreen.ResetUnfinished -> {
            AndroidWelcomeResetUnfinished(
                error = current.error,
                lines = lines,
                onFinish = { scope.launch { AppSessionHolder.finishReset(context, coreWaits, libraryId, onScreen) } },
                onSignIn = { failure ->
                    scope.launch {
                        AppSessionHolder.finishReset(context, coreWaits, libraryId, onScreen, refused = failure)
                    }
                },
                onLeave = { AppSessionHolder.leaveRecovery(onScreen) },
                modifier = root,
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
                scope,
                modifier = root,
                onScreen = onScreen,
            )
        }

        is AppScreen.DeletionUnfinished -> {
            DeletionUnfinishedScreen(
                error = current.error,
                lines = lines,
                onFinish = { scope.launch { AppSessionHolder.finishDeletion(context, libraryId, onScreen) } },
                onLeave = { AppSessionHolder.leaveRecovery(onScreen) },
                modifier = root,
            )
        }
    }
}

/**
 * The person's current restore code restores a library over this device's
 * copy, or finishes such a restore that stopped partway, as [restoreOver]
 * says; the restored library opens, in [scope], which outlives this screen.
 */
@Composable
private fun RestoreOverScreen(
    restoreOver: RestoreOver,
    oauthProvidersError: String?,
    scope: CoroutineScope,
    modifier: Modifier = Modifier,
    onScreen: (AppScreen) -> Unit,
) {
    val context = LocalContext.current
    val coreWaits = LocalCoreWaits.current
    OnboardingScreen(
        oauthProvidersError = oauthProvidersError,
        onBootstrapped = { result ->
            scope.launch { AppSessionHolder.openBootstrapped(context, coreWaits, result, notice = null, onScreen) }
        },
        restoreOver = restoreOver,
        modifier = modifier.countsLayout("RestoreOverScreen"),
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
            scope.launch { AppSessionHolder.finish(context, coreWaits, library.id, state.by, onScreen) }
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
    val coreWaits: CoreWaits?,
    val scope: CoroutineScope,
    val onScreen: (AppScreen) -> Unit,
    val removalAsks: SendChannel<BridgeLibrary>,
) {
    /** Open the library that setup or a restore produced, in the routing's scope. */
    fun openBootstrapped(result: BridgeBootstrapResult) {
        scope.launch { AppSessionHolder.openBootstrapped(context, coreWaits, result, notice = null, onScreen) }
    }

    /** Show the screen that finishes deleting the files [removal] left on this device. */
    fun showRemovalIncomplete(removal: BridgeUnfinishedRemoval) {
        onScreen(context.removalIncomplete(removal))
    }
}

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

            FailedStep.Startup, FailedStep.SecureStorage, is FailedStep.DeviceReset, FailedStep.Removal -> {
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
            val run = DeviceResetRun(session.libraryId, session.configStore.homeNow) { setup -> reset.confirm(setup) }
            AppSessionHolder.resetDevice(context, coreWaits, run, onScreen)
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

/** An AirPlay receiver's request for its PIN or password, over whatever is on screen. */
@Composable
private fun CastCodeRequest(castStart: CastStart) {
    val codeSheet by castStart.codeSheet.collectAsState()
    codeSheet?.let { sheet ->
        AndroidPlaybackCastPin(sheet = sheet, onPair = castStart::pair, onCancel = castStart::cancelCode)
    }
}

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
    shortcuts: Flow<ShortcutAction>,
    snackbarHostState: SnackbarHostState,
    actions: SessionActions,
    modifier: Modifier = Modifier,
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
            showSessionMessageSnackbar(snackbarHostState, message, retryLabel)
        }
    }
    PlaybackFailureSnackbar(
        failures = session.playbackFailure,
        snackbarHostState = snackbarHostState,
        displayError = session.errors::display,
        onPairAgain = { session.castStart.cast(it) },
        onDismiss = session::dismissPlaybackFailure,
    )
    CastCodeRequest(session.castStart)
    // The Resume shortcut plays the queue that opening the library restored paused;
    // the Search shortcut goes on to the library screen.
    val searchRequests = remember(session) { Channel<Unit>(Channel.UNLIMITED) }
    LaunchedEffect(session) {
        shortcuts.collect { action ->
            when (action) {
                ShortcutAction.RESUME -> session.appHandle.playbackArea.resume()
                ShortcutAction.SEARCH -> searchRequests.trySend(Unit)
            }
        }
    }
    SessionPictures(session) {
        LibraryScreen(
            modifier = modifier.countsLayout("LibraryOpenScreen"),
            session = session,
            libraries = libraries,
            launchProblems = launchProblems,
            searchRequests = searchRequests.receiveAsFlow(),
            actions = actions,
        )
    }
}
