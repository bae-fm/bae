import AlbumTracks
import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import BaeKitViews
import LibraryBrowse
import LibraryKit
import MacComponents
import MacServices
import SwiftUI

/// The side pane's History tab: the plays this device holds, newest first,
/// under the day they were played, everyone's or one person's. The end of
/// the first day's heading names whose plays it shows and opens the choice,
/// which the list's count carries; with no plays, the choice sits under the
/// line that says so.
struct MacHistoryPage: View {
    @CountsBody(MacHistoryPage.self)
    private var countsBody

    @Environment(UiStore.self)
    private var uiStore

    @Environment(HistoryStore.self)
    private var store

    @Environment(\.commandCount)
    private var commandCount

    @State
    private var nextRead = CancellableTaskSlot()

    var body: some View {
        Group {
            if let shown = store.shown {
                content(shown)
            }
            else {
                Color.clear
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .readTask {
            await store.show(person: uiStore.historyPerson)
        }
        .onDisappear {
            nextRead.cancel()
            store.cancel()
        }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private func content(_ shown: HistoryStore.Shown) -> some View {
        if let error = store.initialLoadError {
            MacNotice(
                title: String(localized: "Could not read your library"),
                advice: nil,
                error: error,
                look: .centered,
                action: error.retryAction {
                    nextRead.replace(counting: commandCount) {
                        await store.retry(shown.epoch)
                    }
                }
            )
        }
        else if let count = store.count {
            let menu = HistoryWords.Menu(extra: count.extra)
            if count.rows == 0 {
                HistoryEmpty(menu: menu, choose: choose)
            }
            else {
                CalendarDayReader { now in
                    HistoryPlays(
                        store: store,
                        epoch: shown.epoch,
                        now: now,
                        tracks: .history(member: shown.person),
                        menu: menu.inlineMenu(action: false, choose: choose)
                    )
                }
            }
        }
        else {
            Color.clear
        }
    }

    private func choose(_ person: String?) {
        guard uiStore.historyPerson != person else { return }
        uiStore.showHistory(of: person)
        nextRead.replace(counting: commandCount) {
            await store.show(person: person)
        }
    }
}

extension HistoryWords.Menu {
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
            MacMenuItem(verbatim: HistoryWords.everyone, checked: everyone) {
                choose(nil)
            }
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

    let menu: HistoryWords.Menu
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
/// keeping the list loading it. As plays come or go above the rows on screen,
/// those stay where they are.
private struct HistoryPlays: View {
    @CountsBody(HistoryPlays.self)
    private var countsBody

    let store: HistoryStore
    let epoch: LoadEpoch
    /// The moment every day heading words Today and Yesterday against.
    let now: Date
    /// The list the plays' tracks are picked in: History under its filter.
    let tracks: BridgeTrackList
    /// The choice of whose plays, which ends the first day's heading.
    let menu: MacInlineMenu

    /// The width of the column the plays' times hang in, left of the covers.
    private static let timeWidth: CGFloat = 56

    @State
    private var fit = ListScreenFit()

    var body: some View {
        let sizeWindow: (CGFloat, CGFloat) -> Void = { height, rowHeight in
            store.fit(height: height, rowHeight: rowHeight, for: epoch)
        }
        // Read here, so that each delivery gives the rows their ids again.
        let delivered = store.delivered
        let moved = store.topRowMovedBy
        ScrollView {
            LazyVStack(alignment: .leading, spacing: ThemeSpace.hairline) {
                if let stackPositionCount = store.stackPositionCount {
                    let places = ListPlace.places(
                        in: epoch,
                        positions: 0..<stackPositionCount
                    ) {
                        delivered?.row(at: $0)?.id
                    }
                    ForEach(places) { place in
                        row(at: place.load.index)
                            .keptRow(place, movedSince: moved, of: store) {
                                store.stackPositionCount ?? 0
                            }
                            .readTaskOnAppearance(id: place.load) {
                                await store.hold(place.load)
                            }
                            .measuresRow(into: fit, sizeWindow: sizeWindow)
                    }
                }
            }
            .scrollTargetLayout()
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
        .keepsTopRow(
            reading: { store },
            revision: { store.contentRevision }
        )
        .measuresScreen(into: fit, sizeWindow: sizeWindow)
        .clearsPicksWhenShown()
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private func row(at index: Int) -> some View {
        if let play = store.row(at: index) {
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
            current: nil,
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
