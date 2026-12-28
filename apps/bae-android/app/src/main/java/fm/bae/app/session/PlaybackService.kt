package fm.bae.app.session

import android.app.PendingIntent
import androidx.media3.session.MediaLibraryService
import androidx.media3.session.MediaSession
import fm.bae.app.BaeLogger
import fm.bae.app.R
import fm.bae.app.creditLineText
import fm.bae.app.mainActivityIntent
import fm.bae.app.playback.ArtworkReadGrants
import fm.bae.app.playback.BaeLibrarySessionCallback
import fm.bae.app.playback.BrowseLabels
import fm.bae.app.playback.BrowseNodeFactory
import fm.bae.app.playback.LibraryBrowseTree
import fm.bae.app.playback.coverUri
import fm.bae.app.playback.library
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel

private const val TAG = "bae.PlaybackService"
private val logger = BaeLogger(TAG)
private const val SESSION_ACTIVITY_REQUEST_CODE = 1

/**
 * Media3 service that hosts the [MediaLibrarySession] over the open library's
 * [fm.bae.app.playback.BaeCorePlayer]. Hosting the session here (rather than in a composable or the
 * activity) keeps playback transport alive across configuration changes and
 * surfaces lock-screen / notification / Android Auto / Bluetooth controls.
 *
 * It is a [MediaLibraryService] (not a bare `MediaSessionService`) so head units
 * and other browse clients get a navigable library — root → Albums / Composers,
 * drilling to tracks — served by [LibraryBrowseTree] through the same paged
 * bridge reads the in-app browser uses. `MediaLibraryService` extends
 * `MediaSessionService`, so all the transport, focus, foreground, and queue
 * behavior is unchanged; only the session type and its browse callback are new.
 *
 * The player itself is a pure projection of the core's playback state and is
 * owned by the open [fm.bae.app.session.OpenLibrary] (where the bridge handle, library,
 * and event subscription live). The service reads it from [openSession] — the
 * session holder's, when the system creates the service — so there's a single
 * player instance: the in-app UI, the OS media controls, the browse tree, and
 * the core event stream all drive the same one.
 */
class PlaybackService(
    private val openSession: () -> OpenLibrary?,
) : MediaLibraryService() {
    /** The constructor the system creates the service with. */
    constructor() : this(AppSessionHolder::currentSession)

    private var mediaSession: MediaLibrarySession? = null
    private var browseTree: LibraryBrowseTree<MediaSession.ControllerInfo>? = null
    private var artworkGrants: ArtworkReadGrants? = null

    // Browse reads (onGetChildren / onGetItem) run here — off the main thread,
    // since they hit the bridge/DB — for the service's lifetime.
    private val browseScope = CoroutineScope(SupervisorJob() + Dispatchers.IO)

    override fun onCreate() {
        super.onCreate()
        val open = openSession()
        val player = open?.playback
        if (open == null || player == null) {
            // PlaybackSystemHooks starts this service once playback begins; a
            // library closed since then leaves nothing to host.
            logger.error("onCreate with no open session; stopping")
            stopSelf()
            return
        }
        val tree =
            LibraryBrowseTree<MediaSession.ControllerInfo>(
                handle = open.appHandle,
                bugs = open.bugs,
                labels = {
                    BrowseLabels(
                        library = getString(R.string.library),
                        albums = getString(R.string.library_mode_albums),
                        composers = getString(R.string.library_mode_composers),
                    )
                },
                nodes =
                    BrowseNodeFactory(
                        artworkUri = { image -> coverUri(this, image) },
                        creditLineText = { line -> creditLineText(line) },
                    ),
                scope = browseScope,
                onChildrenChanged = { parentId, count ->
                    mediaSession?.notifyChildrenChanged(parentId, count, null)
                },
            )
        val grants = ArtworkReadGrants(this)
        val callback =
            BaeLibrarySessionCallback(tree, grants, browseScope) { query ->
                getString(R.string.voice_play_not_found, query)
            }
        val session =
            MediaLibrarySession
                .Builder(this, player, callback)
                .setSessionActivity(sessionActivity())
                .build()
        addSession(session)
        browseTree = tree
        artworkGrants = grants
        mediaSession = session
    }

    override fun onGetSession(controllerInfo: MediaSession.ControllerInfo): MediaLibrarySession? = mediaSession

    override fun onDestroy() {
        // Release the MediaSession only — never the player. The player is owned
        // by the open OpenLibrary and outlives this service: the service starts
        // when playback begins and may be torn down and recreated (a fresh
        // session over the same player) within one library session, and the
        // system can kill the service on its own. Releasing the player here would
        // break the in-app UI, which holds the same instance, and a later restart
        // would build a session over a released player.
        browseTree?.close()
        browseTree = null
        mediaSession?.run {
            removeSession(this)
            release()
        }
        mediaSession = null
        artworkGrants?.revokeAll()
        artworkGrants = null
        browseScope.cancel()
        super.onDestroy()
    }

    private fun sessionActivity(): PendingIntent =
        PendingIntent.getActivity(
            this,
            SESSION_ACTIVITY_REQUEST_CODE,
            mainActivityIntent(this),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
}
