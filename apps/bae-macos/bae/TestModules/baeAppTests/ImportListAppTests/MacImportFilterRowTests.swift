import BaeKit
import FakeCore
import Foundation
import Testing

@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("The import list's filter row")
struct MacImportFilterRowTests {
    @Test("A click on the row beside the field puts the caret in it")
    func aPressOnTheRowPutsTheCaretInTheField() async throws {
        try await ImportListFixture.open { run in
            let order = try run.importRequest().view.order
            let field = try run.middle(of: "Filter", as: .textField)
            try await run.withKeyFocus {
                #expect(!run.isEditingText)

                let over = try await run.overBudget(
                    .importList(.pressFilterRow),
                    settling: "the field to take the caret",
                    until: { run.isEditingText }
                ) {
                    // The row's padding, left of the field's glyph.
                    try run.click(at: CGPoint(x: 4, y: field.y))
                }
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")

                try run.type("2")
                try await run.settled("the typed letter to narrow the list")
                #expect(run.target.uiStore.importCandidateFilterText == "2")
                run.expectImportReads(
                    ImportListFixture.request(text: "2", order: order)
                )
            }
        }
    }

    @Test("Clear filter empties the field, which keeps the keyboard")
    func clearingEmptiesTheField() async throws {
        try await ImportListFixture.open { run in
            let order = try run.importRequest().view.order
            try await run.withKeyFocus {
                try run.click(
                    at: try run.middle(of: "Filter", as: .textField)
                )
                try await run.settled()
                try run.type("2")
                try await run.settled("the typed letter to narrow the list")

                let over = try await run.overBudget(
                    .importList(.clearFilter),
                    settling: "the filter to clear",
                    until: {
                        run.target.uiStore.importCandidateFilterText.isEmpty
                    }
                ) {
                    try run.press("Clear filter")
                }
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
                #expect(
                    try run.element(named: "Clear filter", as: .button) == nil
                )
                #expect(run.isEditingText)
                for title in ["Release 01", "Release 02", "Release 03"] {
                    #expect(try run.lists(title))
                }

                try run.type("2")
                try await run.settled("the typed letter to narrow the list")
                #expect(run.target.uiStore.importCandidateFilterText == "2")
                run.expectImportReads(
                    ImportListFixture.request(text: "2", order: order)
                )
            }
        }
    }
}
