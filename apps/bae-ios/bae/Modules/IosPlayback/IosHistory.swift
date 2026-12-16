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
        let person = person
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
                    if let store, let shown = store.shown {
                        LibraryListState(
                            initialLoadError: { store.initialLoadError },
                            count: { store.count },
                            retry: { await store.retry(shown.epoch) },
                            failed: Text("Could not read your library"),
                            empty: Text(verbatim: menu?.emptyTitle ?? HistoryWords.noPlays)
                        ) {
                            TrackMenuHost { opener in
                                HistoryPlays(store: store, epoch: shown.epoch, opener: opener)
                            }
                        }
                    }
                }
                .environment(\.iosScreenRemainingHeight, screen.size.height)
            }
        }
        .readTask(id: person) {
            let opened =
                store
                ?? HistoryStore(
                    library: library,
                    onError: { [messages] in messages.show($0) }
                )
            store = opened
            await opened.show(person: person)
        }
        .onDisappear { store?.cancel() }
        .countsLayout(countsBody)
    }

    /// The choice of whose plays, once the list's count carries it.
    private var menu: HistoryWords.Menu? {
        guard let count = store?.count else { return nil }
        return HistoryWords.Menu(extra: count.extra)
    }
}

/// History's plays as rows under their days' headings, each row on screen
/// keeping the list reading it.
private struct HistoryPlays: View {
    @CountsBody(HistoryPlays.self)
    private var countsBody

    let store: HistoryStore
    let epoch: LoadEpoch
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
            ForEach(0..<Int(store.count?.rows ?? 0), id: \.self) { position in
                let rowID = RowLoadID(epoch: epoch, index: position)
                row(store.row(at: position), now: now)
                    .measuresRow(into: $rowHeight)
                    .task(id: rowID) {
                        await store.hold(rowID)
                    }
            }
        }
        .fitsWindow(rowHeight: rowHeight) { height, rowHeight in
            store.fit(height: height, rowHeight: rowHeight, for: epoch)
        }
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
