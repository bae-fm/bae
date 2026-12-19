package fm.bae.app.shots

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import fm.bae.app.BridgeFixtures
import fm.bae.app.R
import fm.bae.app.creditLineNamed
import fm.bae.app.data.ImageStore
import fm.bae.app.data.LocalImageStore
import fm.bae.app.session.LibraryListing
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidContentUnavailable
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.components.AvatarFace
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.library.HistoryPlays
import fm.bae.app.ui.library.LibrariesList
import fm.bae.app.ui.library.LibrariesRowActions
import fm.bae.app.ui.library.LibraryBrowserState
import fm.bae.app.ui.library.LibraryMoreMenuItems
import fm.bae.app.ui.library.ListPlaceholder
import fm.bae.app.ui.library.PersonButton
import fm.bae.app.ui.library.PersonMenuItems
import fm.bae.app.ui.library.PlaylistRows
import fm.bae.app.ui.library.WhoseMenu
import fm.bae.app.ui.library.historyEmptyText
import org.junit.Test
import uniffi.bae_bridge.BridgeDay
import uniffi.bae_bridge.BridgeHistoryPlay
import uniffi.bae_bridge.BridgeHistoryShown
import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeLibraryListing
import uniffi.bae_bridge.BridgeLibraryState
import uniffi.bae_bridge_shared.BridgeDropboxLocation
import uniffi.bae_bridge_shared.BridgeMemberRef
import uniffi.bae_bridge_shared.BridgeStorageLocation
import java.time.LocalDate
import java.time.ZoneOffset
import java.util.TimeZone

/**
 * The shots of the person's menu and the ⋮ menu over the library, and of the Libraries, Playlists and History screens,
 * drawn as the boards draw them.
 */
class PersonMenuBoardShots : BaeBoardShot() {
    /** The library with the person's picture at the end of its header, and [menu] open under the header. */
    @Composable
    private fun LibraryWithMenu(
        end: Dp,
        menu: @Composable () -> Unit,
    ) {
        val state = remember { LibraryBrowserState() }
        Box(modifier = Modifier.fillMaxSize()) {
            PlayingLibraryScreen(state = state)
            OpenMenu(top = MENU_TOP, end = end) { menu() }
        }
    }

    /** The person's menu under their picture. */
    @Test
    fun androidLibraryAvatarMenu() =
        shot("android.library.avatar-menu") {
            ScreenScene {
                LibraryWithMenu(end = ThemeSpace.related) {
                    PersonMenuItems(
                        isAdmin = true,
                        onAddDevice = {},
                        onInvite = {},
                        onPlaylists = {},
                        onHistory = {},
                        onSettings = {},
                    )
                }
            }
        }

    /** The ⋮ menu: the view's sort, Shuffle library and Libraries. */
    @Test
    fun androidLibraryMoreMenu() =
        shot("android.library.more-menu") {
            ScreenScene {
                LibraryWithMenu(end = 56.dp) {
                    LibraryMoreMenuItems(state = remember { LibraryBrowserState() }, onShuffleLibrary = {}, onLibraries = {})
                }
            }
        }

    /** The Libraries screen from the ⋮ menu: the open library over another to switch to. */
    @Test
    fun androidLibraryLibraries() =
        shot("android.library.libraries") {
            ScreenScene {
                AndroidScreen(
                    title = stringResource(R.string.libraries_title),
                    onBack = {},
                    backLabel = stringResource(R.string.back_to_library),
                ) {
                    LibrariesList(
                        listing =
                            LibraryListing.Listed(
                                BridgeLibraryListing(
                                    libraries =
                                        listOf(
                                            BridgeLibrary(
                                                id = "lib-1",
                                                name = "Home music",
                                                path = "/tmp/lib-1",
                                                state =
                                                    BridgeLibraryState.Openable(
                                                        BridgeStorageLocation.Dropbox(
                                                            location = BridgeDropboxLocation.AppFolder,
                                                            accountLabel = "name@example.com",
                                                            folderLabel = null,
                                                        ),
                                                    ),
                                                isActive = true,
                                                offersOpen = true,
                                            ),
                                            BridgeLibrary(
                                                id = "lib-2",
                                                name = "Odile’s records",
                                                path = "/tmp/lib-2",
                                                state =
                                                    BridgeLibraryState.Openable(
                                                        BridgeStorageLocation.S3("my-bucket", "us-east-1", null, null),
                                                    ),
                                                isActive = false,
                                                offersOpen = true,
                                            ),
                                        ),
                                    hasLibraries = true,
                                    activeNeighbors = null,
                                ),
                            ),
                        running = { null },
                        rows = LibrariesRowActions(onSwitch = {}, onDetails = {}, onRemove = {}),
                        onReloadLibraries = {},
                    )
                }
            }
        }

    /** The playlists, each with its picture, and New playlist under them. */
    @Test
    fun androidPlaylistsList() = shot("android.playlists.list") { ScreenScene { PlaylistsList() } }

    /** History with Ana's and Ben's plays under Today and Yesterday, whoever's the bar says. */
    @Test
    fun androidHistoryPage() = shot("android.history.page") { ScreenScene { Covers { HistoryWithPlays() } } }

    @Composable
    private fun HistoryWithPlays() =
        HistoryScene(BridgeHistoryShown.Everyone) {
            val track = noTrackActions
            HistoryPlays(
                count = boardPlays.size,
                rowAt = boardPlays::get,
                track = track,
                today = BOARD_TODAY,
                zone = TimeZone.getTimeZone("UTC"),
                listState = rememberLazyListState(),
            )
        }

    @Composable
    private fun HistoryScene(
        shown: BridgeHistoryShown,
        body: @Composable () -> Unit,
    ) {
        CompositionLocalProvider(LocalImageStore provides ImageStore.unresolved()) {
            AndroidScreen(
                title = stringResource(R.string.history),
                onBack = {},
                backLabel = stringResource(R.string.back_to_library),
                actions = { WhoseMenu(menu = historyChoice(shown), open = remember { mutableStateOf(false) }, onOpen = {}, onChoose = {}) },
            ) {
                Box(modifier = Modifier.fillMaxSize()) { body() }
            }
        }
    }

    /** The second play's menu open over History: Play, Play next, Add to queue, Add to playlist…, Credits and Go to album. */
    @Test
    fun androidHistoryTrackMenu() =
        shot("android.history.track-menu") {
            ScreenScene {
                Box {
                    Covers { HistoryWithPlays() }
                    TrackRowMenu(top = HISTORY_TRACK_MENU_TOP)
                }
            }
        }

    /** History with no plays: the line that says so, and the choice of whose plays in the bar. */
    @Test
    fun androidHistoryPageEmpty() =
        shot("android.history.page.empty") {
            ScreenScene {
                HistoryScene(BridgeHistoryShown.Everyone) {
                    ListPlaceholder { AndroidContentUnavailable(historyEmptyText(BridgeHistoryShown.Everyone)) }
                }
            }
        }

    /** History when one person is picked and has no plays. */
    @Test
    fun androidHistoryPageNoneFromPerson() =
        shot("android.history.page.none-from-person") {
            ScreenScene {
                HistoryScene(BridgeHistoryShown.Member("Ben")) {
                    ListPlaceholder { AndroidContentUnavailable(historyEmptyText(BridgeHistoryShown.Member("Ben"))) }
                }
            }
        }
}

/** Where the board draws the second play's open menu, from the top of the screen. */
private val HISTORY_TRACK_MENU_TOP = 245.dp

private val BOARD_TODAY = LocalDate.of(2026, 6, 15)

private val ana = BridgeMemberRef(member = "ana", name = "Ana", initials = "A", avatarVersion = null)
private val ben = BridgeMemberRef(member = "ben", name = "Ben", initials = "B", avatarVersion = null)

/** The plays History's board lists: three from Today, two from Yesterday, newest first. */
private val boardPlays =
    listOf(
        play(0, 0, "Harbor Lights", "Mara Quill", "Low Tide Hours", 272, ana, 21, 41, opensDay = true),
        play(1, 0, "Copper Sky", "Odile Fen", "Copper Sky", 238, ben, 21, 37, opensDay = false),
        play(2, 0, "Night Ferry", "Mara Quill", "Low Tide Hours", 276, ana, 21, 32, opensDay = false),
        play(3, 1, "Small Hours", "Tomas Brell", "Small Hours", 370, ben, 22, 14, opensDay = true),
        play(4, 1, "Paper Lanterns", "The Cold Assassins", "Paper Lanterns", 301, ana, 22, 8, opensDay = false),
    )

private fun play(
    index: Int,
    daysAgo: Long,
    title: String,
    artist: String,
    album: String,
    seconds: Int,
    member: BridgeMemberRef,
    hour: Int,
    minute: Int,
    opensDay: Boolean,
): BridgeHistoryPlay {
    val day = BOARD_TODAY.minusDays(daysAgo)
    val track = BridgeFixtures.trackSearchResult("play-track-$index")
    return BridgeHistoryPlay(
        id = "play-$index",
        track =
            track.copy(
                display =
                    track.display.copy(
                        title = title,
                        artistLine = creditLineNamed(artist),
                        albumTitle = album,
                        coverImage = PreviewData.imageRef(album),
                    ),
                durationClock = PreviewData.durationClock(seconds.toULong() * 1_000uL),
            ),
        startedAt = day.atTime(hour, minute).toInstant(ZoneOffset.UTC).toEpochMilli(),
        playedOn = BridgeDay(day.year, day.monthValue.toUByte(), day.dayOfMonth.toUByte()),
        opensDay = opensDay,
        member = member,
    )
}

/** The signed-in person's menu button in the library boards. */
@Composable
internal fun BoardLibraryPerson(state: LibraryBrowserState) {
    PersonButton(
        state = state,
        face = AvatarFace(initials = "A", picture = null),
        isAdmin = true,
        onAddDevice = {},
        onInvite = {},
        onPlaylists = {},
        onHistory = {},
        onSettings = {},
    )
}

private val MENU_TOP = 52.dp

/** The Playlists screen: the playlists, each with its picture, and New playlist under them. */
@Composable
internal fun PlaylistsList() =
    Covers {
        AndroidScreen(
            title = stringResource(R.string.library_mode_playlists),
            onBack = {},
            backLabel = stringResource(R.string.back_to_library),
        ) {
            PlaylistRows(
                playlists = boardPlaylists,
                listState = rememberLazyListState(),
                onSelectPlaylist = {},
                newPlaylistButton = {
                    AndroidButton(onClick = {}, kind = ButtonKind.TONAL) {
                        Text(stringResource(R.string.playlist_new))
                    }
                },
            )
        }
    }
