#if DEBUG
    import BaeKit
    import BaeKitServices
    import BaeKitStore
    import Foundation

    #if os(macOS)
        /// The import list's window, which the test hands on once the app reads it.
        public final class FakeImportListView: ImportListViewSubscription,
            @unchecked Sendable
        {
            let values: PullQueue<BridgeImportListWindow>
            private let state: Recorded<WindowState>

            private struct WindowState {
                var rows: [BridgeImportListItem]
                var window: FakeListWindow
                /// Whether the screen keeps its top row, as it last reported.
                var keepsTopRow: Bool
                /// How far the next window says core moved that row.
                var topRowMovedBy = 0
            }

            init(
                line: OwedAnswers,
                arguments: ReadArguments,
                rows: [BridgeImportListItem],
                shown: BridgeRowsOnScreen,
                pages: Bool
            ) {
                state = Recorded(
                    WindowState(
                        rows: rows,
                        window: FakeListWindow(
                            pages: pages,
                            first: shown.first,
                            last: shown.last
                        ),
                        keepsTopRow: shown.keepsTopRow
                    )
                )
                values = PullQueue(
                    line: line,
                    name: "ImportListViewSubscription",
                    arguments: arguments,
                    owesFirstAnswer: true
                )
                super.init(noHandle: ImportListViewSubscription.NoHandle())
                state.change { owe(&$0) }
            }

            public required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake core read is made by init(line:)")
            }

            public override func next() async throws -> BridgeImportListWindow {
                try await values.next()
            }

            public override func cancel() async throws { values.cancel() }

            public override func setVisible(rows: BridgeRowsOnScreen) {
                state.change {
                    $0.keepsTopRow = rows.keepsTopRow
                    guard $0.window.show(first: rows.first, last: rows.last)
                    else {
                        return
                    }
                    owe(&$0)
                }
            }

            func deliver(_ rows: [BridgeImportListItem]) {
                state.change {
                    if $0.keepsTopRow {
                        let movedBy = ListViewDelivery<BridgeImportListItem>
                            .movedTopRow(
                                at: $0.window.shown.lowerBound,
                                from: $0.rows,
                                to: rows
                            )
                        $0.window.follow(movedBy)
                        $0.topRowMovedBy = movedBy
                    }
                    $0.rows = rows
                    owe(&$0)
                }
            }

            private func owe(_ state: inout WindowState) {
                let delivery = state.window.delivery(of: state.rows)
                values.owe(
                    .init(
                        start: UInt64(delivery.start),
                        rows: delivery.rows,
                        topRowMovedBy: Int64(state.topRowMovedBy)
                    )
                )
                state.topRowMovedBy = 0
            }
        }
    #endif
#endif
