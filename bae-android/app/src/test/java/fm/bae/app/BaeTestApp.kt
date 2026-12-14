package fm.bae.app

import fm.bae.app.core.SharedLibraryStates
import fm.bae.app.session.AppSessionHolder
import fm.bae.app.session.BaeApp
import fm.bae.app.uitest.UiTestLaunch
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.cancel
import org.json.JSONArray
import org.json.JSONObject
import uniffi.bae_bridge.BridgeHost
import uniffi.bae_bridge_settings.BridgeMemberRole
import java.io.File

/**
 * The app as an interaction test launches it, which the test names in `@Config(application = BaeTestApp::class)`:
 * [BaeApp]'s startup over the bridge built for this machine as the phones' build (bae-bridge/build-android-host.sh),
 * whose keys stay in memory, in Robolectric's folders for the test. The device starts with [startingLibraries]. When
 * the test ends, it closes the open library and the host, as the end of the app's process would. The cast receivers
 * the app lists are [RECEIVERS], which the host build reports instead of browsing the build host's network.
 */
open class BaeTestApp : BaeApp() {
    /** The libraries the device starts with: by default a copy of the run's library, alone. */
    protected open val startingLibraries: StartingLibraries
        get() = StartingLibraries.CopyOf(SharedLibraryState.RunLibrary)

    override fun onCreate() {
        // The host reads the receivers file when a library opens, which is after the app's startup.
        File(filesDir, ".bae").apply { mkdirs() }.resolve(RECEIVERS_FILE).writeText(receiversJson().toString())
        super.onCreate()
        val starting = startingLibraries
        if (startupError != null) return
        when (starting) {
            is StartingLibraries.CopyOf -> {
                SharedLibraryStates.restore(this, host, starting.state)
            }

            is StartingLibraries.OnDropbox -> {
                SharedLibraryStates.buildOnDropbox(this, host, diagnostics, starting.state, starting.dropbox)
            }

            is StartingLibraries.BuiltAtLaunch, StartingLibraries.NoLibrary -> {
                Unit
            }
        }
    }

    override val uiTestLaunch: UiTestLaunch? by lazy {
        when (val starting = startingLibraries) {
            is StartingLibraries.BuiltAtLaunch -> {
                val fixtureFile = File(cacheDir, "library.json").apply { writeText(starting.fixture().toString()) }
                UiTestLaunch(fixtureFile.absolutePath, starting.createLibraries)
            }

            is StartingLibraries.CopyOf, is StartingLibraries.OnDropbox, StartingLibraries.NoLibrary -> {
                null
            }
        }
    }

    override val temporaryTables: File get() = processTemporaryTables()

    /** The host build's keys stay in memory and its network code runs on the host, so core needs no JVM. */
    override fun giveCoreTheJvm() = Unit

    override fun onTerminate() {
        if (startupError == null) {
            if (AppSessionHolder.currentSession() != null) {
                val scope = MainScope()
                finishOnMain(scope, "closing the open library") { AppSessionHolder.closeForLibraries(this@BaeTestApp) {} }
                scope.cancel()
            }
            host.close()
        }
        diagnostics.close()
        (startingLibraries as? StartingLibraries.OnDropbox)?.dropbox?.close()
        super.onTerminate()
    }
}

/** The libraries a [BaeTestApp]'s device starts with. */
sealed interface StartingLibraries {
    /** A copy of [state], which the test process builds once and the app's startup writes into the device. */
    data class CopyOf(
        val state: SharedLibraryState,
    ) : StartingLibraries

    /**
     * [state] with its storage on [dropbox], which the app's startup builds on the device itself: a state on a Dropbox
     * folder has no copy. The app closes [dropbox] when it ends.
     */
    data class OnDropbox(
        val state: SharedLibraryState,
        val dropbox: TestDropbox,
    ) : StartingLibraries

    /**
     * Libraries the launch creates, each with storage, with [createLibraries]; the app opens the one created last, on
     * [fixture], as bae-app-base's `LibraryFixture` reads it.
     */
    class BuiltAtLaunch(
        val fixture: () -> JSONObject = ::runFixture,
        val createLibraries: suspend (BridgeHost) -> Unit = { createRunLibrary(it) },
    ) : StartingLibraries

    /** No library and no fixture, so the app starts at the first screen of a phone that has no library. */
    data object NoLibrary : StartingLibraries
}

/**
 * A state of the device that the interaction tests of one process share: the run's library ([runFixture]), opened and
 * synced, with what joined it.
 */
sealed interface SharedLibraryState {
    /** The run's library alone. */
    data object RunLibrary : SharedLibraryState

    /** The run's library, which a second person joined in [role] from a device of their own, and synced. */
    data class WithSecondPerson(
        val role: BridgeMemberRole,
    ) : SharedLibraryState

    /** The run's library, which the app's person restored on a second device of their own, and synced. */
    data object WithSecondDevice : SharedLibraryState
}

/** Creates the run's library on [host], with storage, and returns its id. */
internal suspend fun createRunLibrary(host: BridgeHost): String =
    createLibraryOnMemoryStorage(host, "UI Test", "UI Test Phone", "bae-test-library")

/** [BaeTestApp] on a device with a second library, named [SECOND_LIBRARY], beside the one it opens. */
class TwoLibrariesTestApp : BaeTestApp() {
    override val startingLibraries: StartingLibraries
        get() =
            StartingLibraries.BuiltAtLaunch(createLibraries = { host ->
                createLibraryOnMemoryStorage(host, "UI Test", "UI Test Phone", "bae-second-library", SECOND_LIBRARY)
                createRunLibrary(host)
            })
}

/** The name of [TwoLibrariesTestApp]'s second library. */
const val SECOND_LIBRARY = "Second Library"

/**
 * A new phone as an interaction test launches it: [BaeTestApp] with no library and no fixture, so the app starts at
 * the first screen of a phone that has no library.
 */
class NewPhoneTestApp : BaeTestApp() {
    override val startingLibraries: StartingLibraries get() = StartingLibraries.NoLibrary
}

/**
 * [BaeTestApp] on the run's library with a second release of [TWELVE_DISC_ALBUM]: [SECOND_RELEASE_TRACKS], whose
 * gallery shows the pictures [FIRST_PICTURE] and [SECOND_PICTURE].
 */
class TwoReleasesTestApp : BaeTestApp() {
    override val startingLibraries: StartingLibraries get() = StartingLibraries.BuiltAtLaunch(fixture = ::fixture)

    private fun fixture(): JSONObject =
        runFixture().put(
            "releases",
            JSONArray(
                listOf(
                    JSONObject()
                        .put("album", TWELVE_DISC_ALBUM)
                        .put("tracks", JSONArray(SECOND_RELEASE_TRACKS))
                        .put("pictures", JSONArray(listOf(picture(FIRST_PICTURE), picture(SECOND_PICTURE)))),
                ),
            ),
        )

    /** The path of a picture file named [name], a copy of one of the design system's artworks. */
    private fun picture(name: String): String {
        val artwork = if (name == FIRST_PICTURE) "Copper Sky.jpg" else "Driftwood.jpg"
        val file = File(cacheDir, name)
        checkNotNull(javaClass.classLoader?.getResourceAsStream(artwork)) { "the test has no artwork $artwork" }
            .use { bytes -> file.outputStream().use(bytes::copyTo) }
        return file.absolutePath
    }
}

/** The titles of the tracks of the second release [TwoReleasesTestApp] gives [TWELVE_DISC_ALBUM]. */
val SECOND_RELEASE_TRACKS = (1..3).map { "$TWELVE_DISC_ALBUM Other Track $it" }

/** The file name of the first picture of [TwoReleasesTestApp]'s second release by name, which its gallery opens on. */
const val FIRST_PICTURE = "front.jpg"

/** The file name of the second picture of [TwoReleasesTestApp]'s second release. */
const val SECOND_PICTURE = "spine.jpg"

/** The names of the cast receivers the interaction tests' app lists, in the order the list shows them. */
val RECEIVER_NAMES = listOf("Test Speaker A", "Test Speaker B")

/** The file in bae's folder under the app's files that the host build reads its cast receivers from (bae-app-dir's `host_test_receivers`). */
private const val RECEIVERS_FILE = "host-test-receivers.json"

/** The receivers the host build reports for each Cast service the file names, as a Cast speaker advertises itself. */
private fun receiversJson(): JSONArray =
    JSONArray(
        RECEIVER_NAMES.mapIndexed { index, name ->
            JSONObject()
                .put("service_type", "googlecast")
                .put("instance_name", "test-speaker-${index + 1}")
                .put("addr", "192.0.2.${index + 10}")
                .put("port", 8009)
                .put("txt", JSONObject().put("id", "test-speaker-id-${index + 1}").put("fn", name).put("md", "Test Model"))
        },
    )

/** The title of the run fixture's album of twelve discs. */
const val TWELVE_DISC_ALBUM = "Album 00"

/** The title of the run fixture's playlist of three tracks of [TWELVE_DISC_ALBUM], in the order of their titles. */
const val LONG_PLAYLIST = "Late night"

/** The title of the run fixture's playlist of one track, [TWELVE_DISC_ALBUM]'s first. */
const val SHORT_PLAYLIST = "Kitchen radio"

/** The track of [TWELVE_DISC_ALBUM] on [disc] and at [number], which the run fixture titles. */
fun twelveDiscTrack(
    disc: Int,
    number: Int,
): String = "$TWELVE_DISC_ALBUM Track $disc-%02d".format(number)

/**
 * The library every interaction test opens: an album of twelve discs, 147 tracks in all, each title 19 characters
 * long, and two playlists of its tracks.
 */
internal fun runFixture(): JSONObject {
    val discs = listOf(16, 14, 13, 14, 10, 9, 13, 13, 11, 10, 11, 13)
    val tracks =
        discs.mapIndexed { disc, count ->
            JSONArray((1..count).map { twelveDiscTrack(disc + 1, it) })
        }
    val long = playlist(LONG_PLAYLIST, (1..3).map { twelveDiscTrack(1, it) })
    val short = playlist(SHORT_PLAYLIST, listOf(twelveDiscTrack(1, 1)))
    val album =
        JSONObject()
            .put("title", TWELVE_DISC_ALBUM)
            .put("artists", JSONArray(listOf("Artist")))
            .put("discs", JSONArray(tracks))
    return JSONObject()
        .put("albums", JSONArray(listOf(album)))
        .put("playlists", JSONArray(listOf(long, short)))
        .put("works", JSONArray())
}

/** A playlist named [name] of the tracks [titles] of [TWELVE_DISC_ALBUM], in order. */
private fun playlist(
    name: String,
    titles: List<String>,
): JSONObject =
    JSONObject()
        .put("name", name)
        .put(
            "tracks",
            JSONArray(titles.map { JSONObject().put("album", TWELVE_DISC_ALBUM).put("track", it) }),
        )

/**
 * The folder for SQLite's temporary tables in this test process. Core names one folder for the whole process, as the
 * app names its cache folder at launch, and refuses another, so every test names this one. Test processes that run at
 * once share it: SQLite gives each temporary file a name of its own.
 */
internal fun processTemporaryTables(): File = File(System.getProperty("java.io.tmpdir"), "bae-temporary-tables").apply { mkdirs() }
