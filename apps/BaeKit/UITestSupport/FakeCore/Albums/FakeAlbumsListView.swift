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
            /// Whether the screen keeps its top row, as it last reported.
            var keepsTopRow = false
            /// How far the next window says core moved that row.
            var topRowMovedBy = 0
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
                    if $0.keepsTopRow, let before = $0.rows {
                        let movedBy = rows.movedRow(
                            at: $0.window.shown.lowerBound,
                            from: before
                        )
                        $0.window.follow(movedBy)
                        $0.topRowMovedBy = movedBy
                    }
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
            let movedBy = Int64(state.topRowMovedBy)
            state.topRowMovedBy = 0
            guard case .albums(let albums) = rows else {
                deliveries.owe(
                    .success(
                        BridgeAlbumsListView(
                            start: 0,
                            rows: rows,
                            markedRows: [],
                            groups: [],
                            topRowMovedBy: movedBy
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
                        groups: delivery.groups(among: sections),
                        topRowMovedBy: movedBy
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

        override func setVisible(rows shown: BridgeRowsOnScreen) {
            line.record("listView.setVisible", shown.recorded)
            state.change {
                $0.keepsTopRow = shown.keepsTopRow
                guard $0.window.show(first: shown.first, last: shown.last),
                    let rows = $0.rows
                else { return }
                oweWindow(of: rows, in: &$0)
            }
        }

        override func cancel() async throws { deliveries.cancel() }
    }

    extension BridgeAlbumsListRows {
        /// How many places further down these rows the row at `first` of
        /// `before` is.
        fileprivate func movedRow(at first: Int, from before: Self) -> Int {
            switch (before, self) {
            case (.albums(let before), .albums(let rows)):
                ListViewDelivery.movedTopRow(at: first, from: before, to: rows)
            case (.artists(let before), .artists(let rows)):
                ListViewDelivery.movedTopRow(at: first, from: before, to: rows)
            case (.composers(let before), .composers(let rows)):
                ListViewDelivery.movedTopRow(at: first, from: before, to: rows)
            case (.albumTracks(let before), .albumTracks(let rows)):
                ListViewDelivery.movedTopRow(at: first, from: before, to: rows)
            default:
                preconditionFailure("a list's rows stay of one kind")
            }
        }
    }
#endif
