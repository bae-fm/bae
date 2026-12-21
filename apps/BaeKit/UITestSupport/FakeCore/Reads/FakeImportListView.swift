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
            private let pages: Bool

            private struct WindowState {
                var rows: [BridgeImportListItem]
                var shown: ClosedRange<UInt64>
            }

            init(
                line: OwedAnswers,
                arguments: ReadArguments,
                rows: [BridgeImportListItem],
                shown: ClosedRange<UInt64>,
                pages: Bool
            ) {
                state = Recorded(WindowState(rows: rows, shown: shown))
                self.pages = pages
                values = PullQueue(
                    line: line,
                    name: "ImportListViewSubscription",
                    arguments: arguments,
                    owesFirstAnswer: true
                )
                super.init(noHandle: ImportListViewSubscription.NoHandle())
                owe(state.value)
            }

            public required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake core read is made by init(line:)")
            }

            public override func next() async throws -> BridgeImportListWindow {
                try await values.next()
            }

            public override func cancel() async throws { values.cancel() }

            public override func setVisible(first: UInt64, last: UInt64) {
                guard pages else { return }
                let shown = first...last
                state.change { window in
                    guard window.shown != shown else { return }
                    window.shown = shown
                    owe(window)
                }
            }

            func deliver(_ rows: [BridgeImportListItem]) {
                state.change {
                    $0.rows = rows
                    owe($0)
                }
            }

            private func owe(_ window: WindowState) {
                guard pages else {
                    values.owe(.init(start: 0, rows: window.rows))
                    return
                }
                let delivery = BridgeListQueries<BridgeImportListItem>
                    .fixedDelivery(
                        first: Int(window.shown.lowerBound),
                        last: Int(window.shown.upperBound),
                        rows: window.rows
                    )
                values.owe(
                    .init(start: UInt64(delivery.start), rows: delivery.rows)
                )
            }
        }
    #endif
#endif
