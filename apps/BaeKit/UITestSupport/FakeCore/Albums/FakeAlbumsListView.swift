#if DEBUG
    import BaeKit
    import BaeKitServices
    import BaeKitStore
    import Foundation

    /// The album list's view: it owes a window of the rows its test gives
    /// around the rows on screen, with the rows of the detail cards marked,
    /// and owes one again as the rows on screen or the cards change.
    final class FakeAlbumsListView: AlbumsListViewSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let deliveries: PullQueue<BridgeAlbumsListView>
        private let state: Recorded<WindowState>

        private struct WindowState {
            var rows: BridgeAlbumsListRows?
            var window: FakeListWindow
            var detailCards: [BridgeAlbumCard] = []
        }

        /// The grid's artist sections; none when the grid is flat.
        private let sections:
            @Sendable () throws -> [BridgeLibraryBrowseSection]

        init(
            line: OwedAnswers,
            arguments: ReadArguments,
            shown: ClosedRange<UInt64>,
            pages: Bool,
            sections:
                @escaping @Sendable () throws -> [BridgeLibraryBrowseSection]
        ) {
            self.line = line
            self.sections = sections
            state = Recorded(
                WindowState(
                    rows: nil,
                    window: FakeListWindow(
                        pages: pages,
                        first: shown.lowerBound,
                        last: shown.upperBound
                    )
                )
            )
            deliveries = PullQueue(
                line: line,
                name: "AlbumsListViewSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            super.init(noHandle: AlbumsListViewSubscription.NoHandle())
        }

        func fail(_ error: BridgeError) {
            deliveries.owe(failure: error)
        }

        func owe(_ rows: Result<BridgeAlbumsListRows, any Error>) {
            switch rows {
            case .success(let rows):
                state.change {
                    $0.rows = rows
                    oweWindow(of: rows, in: &$0)
                }
            case .failure(let error): deliveries.owe(.failure(error))
            }
        }

        private func oweWindow(
            of rows: BridgeAlbumsListRows,
            in state: inout WindowState
        ) {
            guard case .albums(let albums) = rows else {
                deliveries.owe(
                    .success(
                        BridgeAlbumsListView(
                            start: 0,
                            rows: rows,
                            markedRows: [],
                            groups: []
                        )
                    )
                )
                return
            }
            let delivery = state.window.delivery(of: albums)
            let cards = state.detailCards
            deliveries.owe(
                Result {
                    let sections = try sections()
                    return BridgeAlbumsListView(
                        start: UInt64(delivery.start),
                        rows: .albums(rows: delivery.rows),
                        markedRows:
                            AlbumListQueries.markedRows(
                                for: cards,
                                of: albums,
                                in: delivery,
                                sections: sections
                            ),
                        groups:
                            AlbumListQueries.windowGroups(
                                of: delivery,
                                sections: sections
                            )
                    )
                }
            )
        }

        override func setMarkedCards(cards: [BridgeAlbumCard]) {
            line.record("listView.setMarkedCards", "\(cards)")
            state.change {
                $0.detailCards = cards
                guard let rows = $0.rows else { return }
                oweWindow(of: rows, in: &$0)
            }
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:rows:)")
        }

        override func next() async throws -> BridgeAlbumsListView {
            try await deliveries.next()
        }

        override func setVisible(first: UInt64, last: UInt64) {
            line.record("listView.setVisible", "\(first), \(last)")
            state.change {
                guard $0.window.show(first: first, last: last),
                    let rows = $0.rows
                else { return }
                oweWindow(of: rows, in: &$0)
            }
        }

        override func cancel() async throws { deliveries.cancel() }
    }
#endif
