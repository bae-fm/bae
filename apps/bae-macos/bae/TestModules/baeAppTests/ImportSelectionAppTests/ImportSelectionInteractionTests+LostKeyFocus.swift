import Testing

@testable import ImportWindow
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport

/// What a press on a row does in a window that lost the key focus, whose
/// table would drop it.
extension ImportSelectionInteractionTests {
    @Test("A row press in a window that lost the key focus fails, unless ⌘")
    func aRowPressWithoutKeyFocusFailsAtTheClick() async throws {
        try await ImportListFixture.open { run in
            let table = try ImportListFixture.table(in: run)
            try await run.withKeyFocus {
                run.window.resignKey()

                let refusal = #expect(throws: RowPressWithoutKeyFocus.self) {
                    try HostedInput.click(row: 0, in: table)
                }
                #expect(
                    String(describing: refusal)
                        .contains("lost the key focus")
                )

                try HostedInput.click(row: 1, in: table, modifiers: .command)
                try await run.settled("the ⌘ press to select its row") {
                    table.selectedRowIndexes == [1]
                }
            }
        }
    }
}
