package fm.bae.app.shots

import android.os.Looper
import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.remember
import builds.shots.ShotRequest
import fm.bae.app.data.LiveQueryState
import fm.bae.app.data.SEARCH_DEBOUNCE_MS
import fm.bae.app.fakecore.FakeAppHandle
import fm.bae.app.openTestLibrary
import fm.bae.app.ui.library.AndroidLibraryScreen
import fm.bae.app.ui.library.LibraryBrowserState
import fm.bae.app.ui.library.SearchResultsScreen
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Test
import org.robolectric.Shadows.shadowOf
import java.time.Duration

class SearchBoardShots : BaeBoardShot() {
    @Test
    fun androidSearchResultsNone() {
        assumeTrue(ShotRequest.directory != null && ShotRequest.selects("android.search.results.none"))
        val session = openTestLibrary(FakeAppHandle())
        val search = session.libraryQueries.search
        val query = "zzz"
        try {
            search.activate(query)
            shadowOf(Looper.getMainLooper()).idleFor(Duration.ofMillis(SEARCH_DEBOUNCE_MS))
            assertTrue("Search did not deliver its answer", search.state.value is LiveQueryState.Answered)
            shot("android.search.results.none") {
                ScreenScene {
                    val browser =
                        remember {
                            LibraryBrowserState().apply {
                                searchOpen = true
                                searchQuery = query
                            }
                        }
                    AndroidLibraryScreen(
                        state = browser,
                        onShuffleLibrary = {},
                        onLibraries = {},
                        person = {},
                        syncActivity = {},
                        nowPlayingBar = { Bar(playingLowTideHours) },
                    ) { modifier ->
                        Box(modifier) {
                            SearchResultsScreen(
                                session = session,
                                query = query,
                                onSelectAlbum = {},
                                onSelectArtist = {},
                                onSelectComposer = {},
                                onSelectWork = {},
                            )
                        }
                    }
                }
            }
        } finally {
            search.deactivate()
        }
    }
}
