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
                        window: FakeListWindow(pages: pages, shown: shown)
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
                    if $0.window.show(rows) { owe(&$0) }
                }
            }

            func deliver(_ rows: [BridgeImportListItem]) {
                state.change {
                    $0.window.follow(from: $0.rows, to: rows)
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
                        topRowMovedBy: Int64(delivery.topRowMovedBy)
                    )
                )
            }
        }
    #endif
#endif
