import AlbumTracks
import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitViews
import LibraryBrowse
import MacComponents
import MacServices
import SwiftUI

/// The side pane's History tab: the plays this device holds, newest first,
/// under the day they were played, everyone's or one person's. The end of
/// the first day's heading names whose plays it shows and opens the choice,
/// which the list's count carries; with no plays, the choice sits under the
/// line that says so.
struct HistoryContent: View {
    @CountsBody(HistoryContent.self)
    private var countsBody

    @Environment(HistoryStore.self)
    private var store
    @Environment(UiStore.self)
    private var uiStore

    @State
    private var retryRead = CancellableTaskSlot()

    var body: some View {
        Group {
            if let list = store.list {
                if let error = list.initialLoadError {
                    MacNotice(
                        title: String(localized: "Could not read your library"),
                        advice: nil,
                        error: error,
                        look: .centered,
                        action: error.retryAction {
                            retryRead.replace { await list.loadInitial() }
                        }
                    )
                }
                else if let count = list.count {
                    let menu = HistoryMenu(count: count)
                    if count.rows == 0 {
                        HistoryEmpty(menu: menu) { uiStore.showHistory(of: $0) }
                    }
                    else {
                        HistoryPlays(
                            list: list,
                            tracks: .history(member: uiStore.historyPerson),
                            menu: menu.inlineMenu(action: false) {
                                uiStore.showHistory(of: $0)
                            }
                        )
                    }
                }
                else {
                    // The count is a local read; nothing shows until it
                    // lands.
                    Color.clear
                }
            }
            else {
                // The first rows are a local read; nothing shows until they
                // land.
                Color.clear
            }
        }
        .readOnChange(of: uiStore.historyPerson, initial: true) { _, person in
            store.show(person: person)
        }
        .onDisappear {
            retryRead.cancel()
            store.cancel()
        }
        .countsLayout(countsBody)
    }
}

/// History's choice of whose plays, as its list's count hands it over: the
/// people it offers and whose plays it shows.
struct HistoryMenu {
    let people: [BridgeHistoryMember]
    let shown: BridgeHistoryShown

    init(count: BridgeListCount) {
        guard case .history(let people, let shown) = count.extra else {
            preconditionFailure("History's count carried another list's extra")
        }
        self.people = people
        self.shown = shown
    }

    /// Whose plays History shows, in the menu's words.
    private var shownName: String {
        switch shown {
        case .everyone: String(localized: "Everyone")
        case .member(let name): name
        }
    }

    /// The line an empty History says.
    var emptyTitle: String {
        switch shown {
        case .everyone: String(localized: "No plays yet")
        case .member(let name): String(localized: "No plays from \(name)")
        }
    }

    /// The choice of everyone's plays or one person's, which `choose` takes
    /// as the person's member id, or `nil` for everyone's.
    @MainActor
    func inlineMenu(
        action: Bool,
        choose: @escaping (String?) -> Void
    ) -> MacInlineMenu {
        let people = people
        let everyone = shown == .everyone
        return MacInlineMenu(shownName, action: action) {
            MacMenuItem("Everyone", checked: everyone) { choose(nil) }
            for person in people {
                MacMenuItem(verbatim: person.name, checked: person.chosen) {
                    choose(person.member)
                }
            }
        }
    }
}

/// History with no plays from whoever `menu` shows: the line that says so,
/// with the choice of whose plays under it, which `choose` takes as the
/// person's member id, or `nil` for everyone's.
struct HistoryEmpty: View {
    @CountsBody(HistoryEmpty.self)
    private var countsBody

    let menu: HistoryMenu
    let choose: (String?) -> Void

    var body: some View {
        MacContentUnavailable(verbatimTitle: menu.emptyTitle) {
            menu.inlineMenu(action: true, choose: choose)
        }
        .frame(maxHeight: .infinity)
        .countsLayout(countsBody)
    }
}

/// History's plays as rows under their days' headings, each row on screen
/// keeping the list loading it.
private struct HistoryPlays: View {
    @CountsBody(HistoryPlays.self)
    private var countsBody

    let list: HistoryList
    /// The list the plays' tracks are picked in: History under its filter.
    let tracks: BridgeTrackList
    /// The choice of whose plays, which ends the first day's heading.
    let menu: MacInlineMenu

    /// The width of the column the plays' times hang in, left of the covers.
    private static let timeWidth: CGFloat = 56

    @State
    private var fit = ListScreenFit()
    @Environment(\.currentMoment)
    private var currentMoment

    var body: some View {
        // Read once, so every day heading words Today and Yesterday against
        // the same moment.
        let now = currentMoment
        ScrollView {
            LazyVStack(alignment: .leading, spacing: ThemeSpace.hairline) {
                ForEach(0..<list.positionCount, id: \.self) { index in
                    row(at: index, now: now)
                        .readTask(
                            id: RowLoadID(epoch: list.loadEpoch, index: index)
                        ) {
                            await list.holdPage(containing: index)
                        }
                        .measuresRow(into: fit, of: list)
                }
            }
            // The margin holds the plays' times, which hang left of the
            // covers' edge.
            .padding(
                .leading,
                ThemeSpace.related + MacTrackRow.hang(leadWidth: Self.timeWidth)
            )
            .padding(.trailing, ThemeSpace.related)
            .padding(.bottom, ThemeSpace.section)
        }
        .scrollIndicators(.never)
        .measuresScreen(into: fit, of: list)
        .clearsPicksWhenShown()
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private func row(at index: Int, now: Date) -> some View {
        if let play = list.row(at: index) {
            VStack(alignment: .leading, spacing: 0) {
                if play.opensDay {
                    MacQueueSection(
                        title: HistoryWords.day(
                            play.playedOn,
                            now: now
                        ),
                        kind: .day(menu: index == 0 ? menu : nil)
                    )
                }
                HistoryPlayRow(
                    play: play,
                    timeWidth: Self.timeWidth,
                    tracks: tracks
                )
            }
        }
        else {
            MacQueuePlaceholderRow()
        }
    }
}

/// One play of History: when it started, the track, who played it, and the
/// track's length and rating. The person picks plays together and drags the
/// tracks out; a double-click opens the track's album at the track.
private struct HistoryPlayRow: View {
    @CountsBody(HistoryPlayRow.self)
    private var countsBody

    let play: BridgeHistoryPlay
    /// The width of the column the play's time hangs in.
    let timeWidth: CGFloat
    /// The list the play's track is picked in.
    let tracks: BridgeTrackList

    @Environment(\.listedTrackActions)
    private var actions

    @State
    private var hovering = false

    var body: some View {
        MacTrackRow(
            listed: play.track,
            lead: .hanging(
                text: HistoryWords.time(play.startedAt),
                width: timeWidth
            ),
            // History is a record of past plays: it marks no playing track.
            isCurrent: false,
            hover: hovering,
            picked: actions.picks.contains(play.track.trackId),
            who: play.member
        )
        .onHover { hovering = $0 }
        .opensAlbumOnDoubleClick(play.track)
        .picksTrack(play.track.trackId, in: tracks)
        .listedTrackMenu(play.track, picksIn: tracks)
        .countsLayout(countsBody)
    }
}
