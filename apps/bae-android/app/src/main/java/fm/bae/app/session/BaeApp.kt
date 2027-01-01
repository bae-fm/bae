package fm.bae.app.session

import android.app.Application
import fm.bae.app.BaeDiagnostics
import fm.bae.app.BaeLogger
import fm.bae.app.BugReports
import fm.bae.app.BuildConfig
import fm.bae.app.CoreWaits
import fm.bae.app.DisplayError
import fm.bae.app.FailedStep
import fm.bae.app.OAuthProviders
import fm.bae.app.StartupError
import fm.bae.app.data.boundedDecodeDispatcher
import fm.bae.app.oauth.loadOAuthProviders
import fm.bae.app.playback.AudioFocus
import fm.bae.app.uitest.UiTestLaunch
import io.crates.keyring.Keyring
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.channels.Channel
import uniffi.bae_bridge.BridgeAppDir
import uniffi.bae_bridge.BridgeDiagnostics
import uniffi.bae_bridge.BridgeHost
import uniffi.bae_bridge.BridgeHostInterface
import uniffi.bae_bridge.setTemporaryDirectory
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import java.io.File

private const val TAG = "bae.BaeApp"
private val logger = BaeLogger(TAG)

open class BaeApp : Application() {
    /**
     * The process-lifetime telemetry sink, built at startup and held for the
     * whole app run. The host and every library open require it; the open
     * session reaches it via `applicationContext as BaeApp`.
     */
    lateinit var diagnostics: BridgeDiagnostics
        private set

    /**
     * What opens the app's libraries on [host], made at startup and held for the whole app run. Every library open
     * goes through it; they reach it the same way as [diagnostics]. Unset only when [startupError] stopped the launch
     * first, and then nothing past the startup error screen runs.
     */
    lateinit var libraries: LibraryOpener
        private set

    /**
     * The process-lifetime host registrations. Every library open, restore, join, and OAuth sign-in requires it; they
     * reach it the same way as [diagnostics]. Unset only when [startupError] stopped the launch first.
     */
    val host: BridgeHostInterface get() = libraries.host

    /**
     * The process's audio focus, which the host hands every library's playback
     * to ask before it starts. Built just before the host; the open session's
     * player follows its changes.
     */
    lateinit var audioFocus: AudioFocus
        private set

    var oauthProviders: OAuthProviders? = null
        private set

    var oauthProvidersError: String? = null
        private set

    var startupError: StartupError? = null
        private set

    /** Bugs reported without crashing, for the whole run; the app's snackbar tells the person. */
    val bugs = BugReports()

    /** Failed library closes that no open library's messages show, for the whole run; the app's snackbar shows each. */
    val closeFailures = Channel<DisplayError>(Channel.UNLIMITED)

    /** What the app waits for core to answer, for the whole run of a debug build. */
    open val coreWaits: CoreWaits? by lazy { if (BuildConfig.DEBUG) CoreWaits() else null }

    /**
     * The launch an interaction test makes of a debug build, which creates the device's first library and names the
     * fixture its first library opens on; null for every other launch, and for a test of a phone with no library.
     */
    open val uiTestLaunch: UiTestLaunch? get() = null

    /** Hands an interaction test the back stack of each open library's screens. */
    open fun libraryStackMade(screenKeys: () -> List<Long>) {}

    /**
     * The folder SQLite keeps temporary tables in: the app's cache folder, since SQLite finds no folder of its own
     * on Android.
     */
    protected open val temporaryTables: File get() = cacheDir

    /** The clock the views that word a time against now read ([fm.bae.app.ui.LocalNowMs]); a test sets a fixed one. */
    open val nowMs: () -> Long get() = System::currentTimeMillis

    /** The dispatcher that writes this device's appearance preferences. */
    open val appearanceIoDispatcher: CoroutineDispatcher get() = Dispatchers.IO

    /** The dispatcher that reads the image selected in the system photo picker. */
    open val pickedImageDispatcher: CoroutineDispatcher get() = Dispatchers.IO

    /** The dispatchers that fetch and decode one library's images and zoom tiles. */
    open fun libraryImageDispatchers() = LibraryImageDispatchers(Dispatchers.Default, boundedDecodeDispatcher())

    /** The telemetry sink the app starts with, which core makes. */
    protected open fun configureDiagnostics(): BridgeDiagnostics = BaeDiagnostics.configure()

    /** What opens the app's libraries: the host over core, with the audio focus that its playback asks. */
    protected open fun openLibraries(
        diagnostics: BridgeDiagnostics,
        audioFocus: AudioFocus,
    ): LibraryOpener {
        setTemporaryDirectory(temporaryTables.absolutePath)
        return CoreLibraryOpener(
            BridgeHost(diagnostics, BridgeAppDir(filesDir.absolutePath), audioFocus, LocalNetworkLock(this)),
            coreWaits,
            uiTestLaunch,
        )
    }

    /** The account sign-ins the app offers: those its edition ships. */
    protected open fun loadProviders(): OAuthProviders? = loadOAuthProviders(this)

    /**
     * Gives core's Android code the JVM: coven's keystore, network watch, Block Store and certificate verifier reach
     * it through the NDK context.
     */
    protected open fun giveCoreTheJvm() {
        Keyring.initializeNdkContext(this)
    }

    override fun onCreate() {
        super.onCreate()
        // Telemetry first, from compiled-in values only, so the sink exists for
        // every later launch step (crash reporter, keyring, library open) and
        // any failure it reports.
        diagnostics = configureDiagnostics()
        BaeCrashReporting.configure(this)
        logger.info("application launched")
        // Before any key or network operation.
        giveCoreTheJvm()
        // bae's directory lives under the app's private files dir: Android app
        // processes have no home directory of their own to put it under.
        // Building it creates it. The host opens the keystore every library's
        // keys live in, and fails as a keyring error when it can't; its other
        // failure is the OS refusing its onboarding runtime's worker threads.
        // SQLite's folder for temporary tables is named before any library
        // opens. Any of these failing stops the launch at the startup error,
        // titled by the step that failed.
        try {
            audioFocus = AudioFocus(this)
            libraries = openLibraries(diagnostics, audioFocus)
        } catch (error: BridgeException) {
            val step =
                when ((error as? BridgeException.Diagnostic)?.category) {
                    is BridgeErrorCategory.Keyring -> FailedStep.SecureStorage
                    else -> FailedStep.Startup
                }
            startupError = StartupError(step, error)
            logger.error("Launch step $step failed", error)
            return
        }
        // Register the app's OAuth clients and sign-in presenter (if a creds
        // file is bundled) so coven can sign in to a provider and refresh its
        // access during sync. Null in the baeium edition (no OAuth) or when no
        // creds file is bundled (full) → providers that need a sign-in stay
        // unavailable.
        try {
            oauthProviders = loadProviders()
            oauthProviders?.register(host)
        } catch (e: IllegalStateException) {
            oauthProvidersError = e.toString()
            logger.error("Failed to register OAuth clients", e)
        }
    }
}
