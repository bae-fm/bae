import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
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
/// and its length. A tap opens the track's album at the track. As plays come
/// or go above the rows on screen, those stay where they are, and at its top
/// History shows the plays that arrive. Another choice of whose plays shows
/// from the first one.
public struct IosHistoryPage: View {
    @CountsBody(IosHistoryPage.self)
    private var countsBody

    let back: Text

    @Environment(Library.self)
    private var library
    @Environment(SessionMessages.self)
    private var messages

    @State
    private var reading = HistoryReading()

    public init(back: Text) {
        self.back = back
    }

    public var body: some View {
        let store = reading.store(library: library, messages: messages)
        IosScreen(
            Text("History"),
            back: back,
            trailing: { HistoryFilter(store: store, reading: reading).equatable() }
        ) {
            // The viewport takes the screen's proposed height while the
            // scroll view switches between plays and the empty state.
            GeometryReader { _ in
                ScrollView {
                    HistoryContents(store: store)
                        .iosFillsScrollView()
                }
                .keepsTopRow(
                    list: { store.shown?.epoch },
                    reading: { store },
                    revision: { store.contentRevision }
                )
            }
            // The track's height is a lower bound even when a day heading
            // or large text makes a row taller.
            .onGeometryChange(for: CGFloat.self) {
                $0.size.height
            } action: { height in
                store.fitViewport(height: height, rowHeight: IosTrackRow.height)
            }
        }
        .iosTrackMenuPresentation()
        .readTaskOnAppearance(id: ObjectIdentifier(store)) {
            await reading.showSelection(in: store)
        }
        .onDisappear { reading.stop() }
        .countsLayout(countsBody)
    }
}

private struct HistoryFilter: View, Equatable {
    @CountsBody(HistoryFilter.self)
    private var countsBody

    let store: HistoryStore
    let reading: HistoryReading

    @Environment(\.commandCount)
    private var commandCount

    // The navigation bar can update while the same history read is opening.
    // The filter observes the store itself when the menu arrives.
    nonisolated static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.store === rhs.store && lhs.reading === rhs.reading
    }

    var body: some View {
        Group {
            if let menu = store.filter {
                IosPullDownButton(Text(verbatim: menu.words.shownName)) {
                    Picker(
                        selection: Binding(
                            get: { menu.person },
                            set: { reading.choose($0, in: store, counting: commandCount) }
                        )
                    ) {
                        Text(verbatim: HistoryWords.everyone).tag(String?.none)
                        ForEach(menu.words.people, id: \.member) { someone in
                            Text(verbatim: someone.name).tag(Optional(someone.member))
                        }
                    } label: {
                        EmptyView()
                    }
                    .pickerStyle(.inline)
                }
            }
        }
        .countsLayout(countsBody)
    }
}

private struct HistoryContents: View {
    @CountsBody(HistoryContents.self)
    private var countsBody

    let store: HistoryStore

    var body: some View {
        Group {
            if let shown = store.shown {
                LibraryListState(
                    initialLoadError: { store.initialLoadError },
                    count: { store.count },
                    retry: { await store.retry(shown.epoch) },
                    failed: Text("Could not read your library"),
                    emptyMessage: { count in
                        Text(verbatim: HistoryWords.Menu(extra: count.extra).emptyTitle)
                    }
                ) {
                    TrackMenuOpenerHost { opener in
                        CalendarDayReader { now in
                            HistoryPlays(
                                store: store,
                                epoch: shown.epoch,
                                now: now,
                                opener: opener
                            )
                        }
                    }
                }
            }
        }
        .countsLayout(countsBody)
    }
}

/// Keeps the current filter when an album pushes over History and
/// makes the store when the screen first has its library.
@MainActor
private final class HistoryReading {
    private var opened: HistoryStore?
    private var person: String?
    private let selection = CancellableTaskSlot()

    func store(library: Library, messages: SessionMessages) -> HistoryStore {
        if let opened { return opened }
        let store = HistoryStore(library: library, onError: { messages.show($0) })
        opened = store
        return store
    }

    func showSelection(in store: HistoryStore) async {
        await store.show(person: person)
    }

    func choose(_ person: String?, in store: HistoryStore, counting unanswered: UnansweredCount?) {
        guard self.person != person else { return }
        self.person = person
        selection.replace(counting: unanswered) { await store.show(person: person) }
    }

    func stop() {
        selection.cancel()
        opened?.cancel()
    }
}

/// History's plays as rows under their days' headings, each row on screen
/// keeping the list reading it.
private struct HistoryPlays: View {
    @CountsBody(HistoryPlays.self)
    private var countsBody

    let store: HistoryStore
    let epoch: LoadEpoch
    /// The moment every day heading words Today and Yesterday against.
    let now: Date
    let opener: TrackMenuOpener

    var body: some View {
        // Read here, so that each delivery gives the rows their ids again.
        let delivered = store.delivered
        let moved = store.topRowMovedBy
        LazyVStack(spacing: 0) {
            if let stackPositionCount = store.stackPositionCount {
                let places = ListPlace.places(in: epoch, positions: 0..<stackPositionCount) {
                    delivered?.row(at: $0)?.id
                }
                ForEach(places) { place in
                    row(store.row(at: place.load.index))
                        .keptRow(place, movedSince: moved, of: store) {
                            store.stackPositionCount ?? 0
                        }
                        .task(id: place.load) {
                            await store.hold(place.load)
                        }
                }
            }
        }
        .scrollTargetLayout()
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private func row(_ play: BridgeHistoryPlay?) -> some View {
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
                    // History records past plays, so it marks no playing track.
                    current: nil,
                    tap: .opensAlbum
                )
            }
        }
        else {
            Color.clear.frame(height: IosTrackRow.height)
        }
    }
}
