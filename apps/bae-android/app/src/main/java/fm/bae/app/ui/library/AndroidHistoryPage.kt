package fm.bae.app.ui.library

import android.content.Context
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.data.HistoryOf
import fm.bae.app.data.HistoryPageStore
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.CalendarDay
import fm.bae.app.ui.FollowPageRows
import fm.bae.app.ui.RowsFollowed
import fm.bae.app.ui.StayAtTop
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeIcon
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidMenu
import fm.bae.app.ui.components.AndroidMenuItem
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.components.AndroidSection
import fm.bae.app.ui.components.AndroidTrackRow
import fm.bae.app.ui.components.AndroidTrackRowPlaceholder
import fm.bae.app.ui.components.TrackLead
import fm.bae.app.ui.components.listedTrackRow
import fm.bae.app.ui.rememberCalendarDay
import fm.bae.app.ui.rememberScreenRows
import fm.bae.app.ui.tracks.TrackActions
import fm.bae.app.ui.tracks.rememberTrackActions
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge.BridgeHistoryPlay
import uniffi.bae_bridge.BridgeHistoryShown
import uniffi.bae_bridge.BridgeListCountExtra
import java.util.TimeZone

/**
 * History: the plays this device holds, newest first, under the day they were played, everyone's or one person's.
 * The end of the top bar names whose plays it shows and opens the choice, which the list's count carries.
 */
@Composable
fun AndroidHistoryPage(
    session: OpenLibrary,
    onBack: () -> Unit,
    backLabel: String,
    modifier: Modifier = Modifier,
) {
    var person by rememberSaveable { mutableStateOf<String?>(null) }
    val page = rememberHistoryPage(session, HistoryOf(person))
    val menuOpen = remember { mutableStateOf(false) }
    val track = rememberTrackActions(session)
    // One value for the whole list, so every row agrees on today and on the zone the times show in.
    val day = rememberCalendarDay()
    AndroidScreen(
        title = stringResource(R.string.history),
        onBack = onBack,
        backLabel = backLabel,
        modifier = modifier.fillMaxSize().countsLayout("AndroidHistoryPage"),
        actions = {
            // The bar's own action reads the count, so only the bar redraws when it changes.
            (page.countExtra as? BridgeListCountExtra.History)?.let { menu ->
                WhoseMenu(
                    menu = menu,
                    open = menuOpen,
                    onOpen = { menuOpen.value = it },
                    onChoose = { chosen ->
                        menuOpen.value = false
                        person = chosen
                    },
                )
            }
        },
    ) {
        HistoryContent(session, page, track, day, rememberLazyListState())
    }
}

@Composable
private fun rememberHistoryPage(
    session: OpenLibrary,
    of: HistoryOf,
): HistoryPageStore {
    val page = session.browserPages.history
    val screenRows = rememberScreenRows()
    // The list closes only when the screen leaves: another person's plays open beside the ones the page draws.
    DisposableEffect(page) { onDispose(page::deactivate) }
    LaunchedEffect(page, of) {
        page.screenRows = screenRows
        page.activate(of)
    }
    return page
}

/** The choice of whose plays History shows, at the end of the top bar: the current choice with a ⌄. */
@Composable
fun RowScope.WhoseMenu(
    menu: BridgeListCountExtra.History,
    open: State<Boolean>,
    onOpen: (Boolean) -> Unit,
    onChoose: (String?) -> Unit,
) {
    val shown = menu.shown
    val label =
        when (shown) {
            BridgeHistoryShown.Everyone -> stringResource(R.string.history_everyone)
            is BridgeHistoryShown.Member -> shown.name
        }
    Box(modifier = Modifier.countsLayout("WhoseMenu")) {
        Row(
            modifier =
                Modifier
                    .clickable(role = Role.Button) { onOpen(true) }
                    .heightIn(min = 48.dp)
                    .padding(horizontal = ThemeSpace.related),
            horizontalArrangement = Arrangement.spacedBy(ThemeSpace.line),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(text = label, style = ThemeText.section.style, color = MaterialTheme.colorScheme.onSurface)
            Icon(
                imageVector = SymbolIcons.KeyboardArrowDown,
                contentDescription = null,
                tint = MaterialTheme.colorScheme.onSurface,
                modifier = Modifier.size(ThemeIcon.medium),
            )
        }
        AndroidMenu(expanded = open, onDismissRequest = { onOpen(false) }) {
            WhoseMenuItems(menu = menu, onChoose = onChoose)
        }
    }
}

/** What the choice of whose plays holds: Everyone, then the library's people, the chosen one marked. */
@Composable
internal fun WhoseMenuItems(
    menu: BridgeListCountExtra.History,
    onChoose: (String?) -> Unit,
) {
    AndroidMenuItem(
        label = stringResource(R.string.history_everyone),
        selected = menu.shown == BridgeHistoryShown.Everyone,
        onClick = { onChoose(null) },
    )
    menu.members.forEach { person ->
        AndroidMenuItem(label = person.name, selected = person.chosen, onClick = { onChoose(person.member) })
    }
}

/** The words an empty History says, naming the person whose plays it shows when it shows one person's. */
@Composable
fun historyEmptyText(shown: BridgeHistoryShown?): String =
    when (shown) {
        is BridgeHistoryShown.Member -> stringResource(R.string.history_empty_person, shown.name)
        else -> stringResource(R.string.history_empty)
    }

/** History's plays as rows under their days' headings, each row on screen keeping the list loading it. */
@Composable
private fun HistoryContent(
    session: OpenLibrary,
    page: HistoryPageStore,
    track: TrackActions,
    day: State<CalendarDay>,
    listState: LazyListState,
) {
    // Only one person's name changes the empty line, so the list opening its reads and everyone's plays answering
    // run nothing here.
    val member by
        remember(page) {
            derivedStateOf { (page.countExtra as? BridgeListCountExtra.History)?.shown as? BridgeHistoryShown.Member }
        }
    LibraryPageContent(
        session = session,
        page = page,
        emptyMessage = historyEmptyText(member),
        modifier = Modifier.countsLayout("HistoryContent"),
    ) {
        // The list stays at its top while the person has it there, so a play that arrives shows.
        val followed = remember { RowsFollowed() }
        FollowPageRows(page, listState, followed, staysAtTop = true)
        HistoryPlays({ page.positionCount }, page::rowAt, track, day, listState, followed)
    }
}

/** History's plays as rows under their days' headings; [rowAt] gives null for a row the list has not read yet. */
@Composable
fun HistoryPlays(
    count: () -> Int,
    rowAt: (Int) -> BridgeHistoryPlay?,
    track: TrackActions,
    day: State<CalendarDay>,
    listState: LazyListState,
    followed: RowsFollowed,
) {
    val context = LocalContext.current
    // The newest play is first, so one that arrives comes above the others.
    StayAtTop(listState, followed) { rowAt(0)?.id }
    LazyColumn(
        state = listState,
        modifier = Modifier.fillMaxSize().then(followed.modifier).countsLayout("HistoryPlays"),
    ) {
        items(count(), key = { index -> rowAt(index)?.id ?: "play-slot-$index" }) { index ->
            val play = rowAt(index)
            // A play's day heading is known once the play is read, so the placeholder has none.
            if (play == null) AndroidTrackRowPlaceholder() else PlayRow(context, play, track, day)
        }
    }
}

@Composable
private fun PlayRow(
    context: Context,
    play: BridgeHistoryPlay,
    track: TrackActions,
    day: State<CalendarDay>,
) {
    val (today, zone) = day.value
    Column(modifier = Modifier.countsLayout("PlayRow")) {
        if (play.opensDay) {
            // The list's rows have no gap between them, so the heading takes the related gap above and below here.
            Box(modifier = Modifier.padding(horizontal = ThemeSpace.edge, vertical = ThemeSpace.related)) {
                AndroidSection(text = dayHeading(context, play.playedOn, today))
            }
        }
        // A play is a record of the past, so no track is marked as playing; a tap opens the track's album.
        AndroidTrackRow(
            data =
                context.listedTrackRow(
                    play.track,
                    current = null,
                    lead = TrackLead.Time(timeOf(context, play.startedAt, TimeZone.getTimeZone(zone))),
                    who = play.member.face(),
                ),
            menu = track.menu(play.track, onPlay = { track.playRelease(play.track) }),
            onClick = { track.openAlbum(play.track) },
        )
    }
}
