import AppKit
import BaeKit
import Testing

@testable import bae

/// A new value of the view the list already shows: typing into the selected
/// row's pane writes its draft, and the list's next value carries the row as
/// the draft now reads, which the kept key still selects.
@Suite("Import list value for the same view")
struct ImportListSameViewValueTests {
    /// The table keeps the row highlighted, keeps the selection as it was
    /// and leaves the window's focus where it was.
    @MainActor
    @Test("a new value of the same view keeps the selected row and the focus")
    func aNewValueOfTheSameViewKeepsTheSelection() async throws {
        try await ImportListHosting.withApp { app in
            let slot = app.slot
            // A row with a draft, which typing a title changes.
            let (position, selected) = try #require(
                (0..<20)
                    .compactMap { position in
                        slot.list?.row(at: position)
                            .flatMap { item -> (Int, BridgeTriageRow)? in
                                guard case .candidate(_, let row, _) = item,
                                    row.reading.album != nil
                                else { return nil }
                                return (position, row)
                            }
                    }
                    .first,
                "a row with a draft among the first rows"
            )
            let before = try #require(slot.list?.row(at: position))
            slot.selection.select([selected.candidateKey])
            try await app.hosting { table in
                try await Wait.until {
                    table.selectedRowIndexes == [position]
                }
                let window = try #require(table.window)
                let focused = window.firstResponder

                try await app.service.importer.setCandidateEditField(
                    selected.candidateKey,
                    .albumTitle,
                    "Typed Title"
                )
                try await Wait.until {
                    slot.list?.row(at: position).map { $0 != before } ?? false
                }
                try await Wait.untilSteady { table.selectedRowIndexes }

                #expect(table.selectedRowIndexes == [position])
                #expect(slot.selection.keys == [selected.candidateKey])
                #expect(window.firstResponder === focused)
            }
        }
    }
}
