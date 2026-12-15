import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosLibrary
import IosServices
import SwiftUI

/// History: the plays this iPhone holds, newest first, under the day they
/// were played, everyone's or one person's. The bar's pull-down names whose
/// plays it shows and offers Everyone and each person by name, which the
/// list's count carries. Each play is the track row with the track menu: its
/// time, cover, title, credit line and album, the picture of who played it
/// and its length. A tap opens the track's album at the track.
public struct IosHistory: View {
    @CountsBody(IosHistory.self)
    private var countsBody

    let back: Text

    @Environment(Library.self)
    private var library
    @Environment(SessionMessages.self)
    private var messages

    @State
    private var store: HistoryStore?
    /// The member id of the person whose plays History shows; `nil` for
    /// everyone's.
    @State
    private var person: String?

    public init(
        back: Text
    ) {
        self.back = back
    }

    public var body: some View {
        IosScreen(Text("History"), back: back) {
            if let menu {
                IosPullDownButton(Text(verbatim: menu.shownName)) {
                    Picker(selection: $person) {
                        Text(verbatim: HistoryWords.everyone).tag(String?.none)
                        ForEach(menu.people, id: \.member) { someone in
                            Text(verbatim: someone.name).tag(Optional(someone.member))
                        }
                    } label: {
                        EmptyView()
                    }
                    .pickerStyle(.inline)
                }
            }
        } content: {
            GeometryReader { screen in
                ScrollView {
                    if let list = store?.list {
                        LibraryListState(
                            list,
                            failed: Text("Could not read your library"),
                            empty: Text(verbatim: menu?.emptyTitle ?? HistoryWords.noPlays)
                        ) {
                            TrackMenuHost { opener in HistoryPlays(list: list, opener: opener) }
                        }
                    }
                }
                .environment(\.iosScreenRemainingHeight, screen.size.height)
            }
        }
        .task {
            let opened = HistoryStore(
                library: library,
                onError: { [messages] in messages.show($0) }
            )
            store = opened
            opened.show(person: person)
            await Task.untilCancelled()
            opened.cancel()
        }
        .onChange(of: person) { _, chosen in
            store?.show(person: chosen)
        }
        .countsLayout(countsBody)
    }

    /// The choice of whose plays, once the list's count carries it.
    private var menu: HistoryWords.Menu? {
        guard let count = store?.list?.count else { return nil }
        return HistoryWords.Menu(extra: count.extra)
    }
}

/// History's plays as rows under their days' headings, each row on screen
/// keeping the list reading it.
private struct HistoryPlays: View {
    @CountsBody(HistoryPlays.self)
    private var countsBody

    let list: HistoryList
    let opener: TrackMenuOpener

    @Environment(\.currentMoment)
    private var currentMoment
    @State
    private var rowHeight: CGFloat?

    var body: some View {
        // Read once, so every day's heading words Today and Yesterday
        // against the same moment.
        let now = currentMoment
        LazyVStack(spacing: 0) {
            ForEach(0..<list.positionCount, id: \.self) { position in
                row(list.row(at: position), now: now)
                    .measuresRow(into: $rowHeight)
                    .task(id: RowLoadID(epoch: list.loadEpoch, index: position)) {
                        await list.holdPage(containing: position)
                    }
            }
        }
        .fitsWindow(of: list, rowHeight: rowHeight)
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private func row(_ play: BridgeHistoryPlay?, now: Date) -> some View {
        if let play {
            VStack(spacing: 0) {
                if play.opensDay {
                    IosListHeading(
                        Text(verbatim: HistoryWords.day(play.playedOn, now: now)),
                        lead: true
                    )
                }
                TrackRow(
                    listed: play.track,
                    opener: opener,
                    lead: .time(HistoryWords.time(play.startedAt)),
                    who: play.member,
                    current: .never,
                    tap: .opensAlbum
                )
            }
        }
        else {
            Color.clear.frame(height: IosTrackRow.height)
        }
    }
}
