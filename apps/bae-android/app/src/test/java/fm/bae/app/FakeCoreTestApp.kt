package fm.bae.app

import fm.bae.app.fakecore.AnswerLine
import fm.bae.app.fakecore.FakeAppHandle
import fm.bae.app.fakecore.FakeBridgeDiagnostics
import fm.bae.app.fakecore.FakeBridgeHost
import fm.bae.app.fakecore.FakeCoreState
import fm.bae.app.fakecore.FakeLibraryOpener
import fm.bae.app.fakecore.PeopleLibrary
import fm.bae.app.fakecore.SettingsLibrary
import fm.bae.app.fakecore.WorksLibrary
import fm.bae.app.playback.AudioFocus
import fm.bae.app.session.AppSessionHolder
import fm.bae.app.session.BaeApp
import fm.bae.app.session.LibraryImageDispatchers
import fm.bae.app.session.LibraryOpener
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.cancel
import uniffi.bae_bridge.BridgeDiagnostics

/**
 * The app as an interaction test launches it over a fake core, which the test names in
 * `@Config(application = FakeCoreTestApp::class)`: [BaeApp]'s startup over [core], with no native library, no storage
 * and no second device. The fake core answers only when the test hands an answer on ([answerLine]), one at a time
 * (`FakeAnswered`). When the test ends, it closes the open library, as the end of the app's process would.
 */
open class FakeCoreTestApp : BaeApp() {
    internal val answerLine = AnswerLine()
    internal val fakeWaits = FakeCoreWaits()
    override val coreWaits: CoreWaits get() = fakeWaits.core

    /**
     * Reads the keys of the screens on the open library's back stack, from the bottom; null until a library screen
     * shows. Each library screen hands over its own.
     */
    internal var screenKeys: (() -> List<Long>)? = null
        private set

    override fun libraryStackMade(screenKeys: () -> List<Long>) {
        this.screenKeys = screenKeys
    }

    /** The handle of the library the app has opened, which a test changes the state of and reads the calls of. */
    @Volatile
    internal var openedHandle: FakeAppHandle? = null

    /** What the fake core answers: the device's libraries, and the library that opens. */
    internal open val core: FakeCoreState get() = FakeCoreState.runLibrary()

    /** The host the app started with. */
    internal lateinit var startedHost: FakeBridgeHost
        private set

    internal open fun fakeHost(state: FakeCoreState): FakeBridgeHost = FakeBridgeHost(state.libraries)

    /** The clock stands at [FakeCoreState.NOW_MS], the moment the fake's plays began. */
    override val nowMs: () -> Long get() = { FakeCoreState.NOW_MS }

    override val pickedImageDispatcher get() = Dispatchers.Main.immediate

    override fun libraryImageDispatchers() = LibraryImageDispatchers(Dispatchers.Main.immediate, Dispatchers.Main.immediate)

    override fun configureDiagnostics(): BridgeDiagnostics = FakeBridgeDiagnostics()

    override fun openLibraries(
        diagnostics: BridgeDiagnostics,
        audioFocus: AudioFocus,
    ): LibraryOpener {
        val state = core
        startedHost = fakeHost(state)
        return FakeLibraryOpener(startedHost, answerLine, coreWaits.lifecycle) { id ->
            state.openLibrary(id, answerLine).also {
                openedHandle =
                    it
            }
        }
    }

    /** The fake core signs in to no account provider. */
    override fun loadProviders(): OAuthProviders? = null

    /** The app runs on the JVM of the test, which core needs no more of. */
    override fun giveCoreTheJvm() = Unit

    override fun onTerminate() {
        // The close waits for the answers its calls owe, which no test hands on any more.
        answerLine.release()
        if (startupError == null && AppSessionHolder.currentSession() != null) {
            val scope = MainScope()
            finishOnMain(scope, "closing the open library") { AppSessionHolder.closeForLibraries(this@FakeCoreTestApp) {} }
            scope.cancel()
        }
        diagnostics.close()
        super.onTerminate()
    }
}

/** [FakeCoreTestApp] over the library of the browse and search tests: twelve albums by three artists and three works. */
class BrowseFakeApp : FakeCoreTestApp() {
    override val core: FakeCoreState get() = FakeCoreState.browseLibrary()
}

/** [FakeCoreTestApp] over the run library whose album has a second release with two pictures in its gallery. */
class TwoReleasesFakeApp : FakeCoreTestApp() {
    override val core: FakeCoreState get() = FakeCoreState.twoReleasesLibrary()
}

/** [FakeCoreTestApp] over the library of the details and works tests: one album that performs a suite's parts. */
class SuiteFakeApp : FakeCoreTestApp() {
    override val core: FakeCoreState get() = FakeCoreState.suiteLibrary()
}

/** The app over the library whose settings, members, invites and releases the settings tests exercise. */
class SettingsFakeApp : FakeCoreTestApp() {
    override val core: FakeCoreState get() = SettingsLibrary.device()

    override val appearanceIoDispatcher get() = Dispatchers.Main.immediate
}

/** The app over the artist and composer pages the people tests exercise. */
class PeopleFakeApp : FakeCoreTestApp() {
    override val core: FakeCoreState get() = PeopleLibrary.device()
}

/** The band's page lists its members and their pages link back to the band. */
class BandFakeApp : FakeCoreTestApp() {
    override val core: FakeCoreState get() = PeopleLibrary.device(bandMembers = true)
}

/** The app over the suite, its parts, and the albums and tracks that perform them. */
class WorksFakeApp : FakeCoreTestApp() {
    override val core: FakeCoreState get() = WorksLibrary.device()
}
