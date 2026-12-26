import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import Fixtures
@testable import LibraryKit
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// A row of a library list, over a window of its own.
@MainActor
@Suite("A library row")
struct MacLibraryRowTests {
    @MainActor
    private final class Presses {
        var count = 0
    }

    private func hosting(
        _ row: some View,
        _ body: (HostedComponent) async throws -> Void
    ) async throws {
        try await HostedComponent.hosting(
            row
                .frame(width: 360)
                // A row draws its cover.
                .environment(PreviewData.artImageStore()),
            size: NSSize(width: 400, height: 100),
            body
        )
    }

    private func buttons(_ component: HostedComponent) throws
        -> [AccessibilityTree.Node]
    {
        try component.elements()
            .filter { $0.role == NSAccessibility.Role.button.rawValue }
    }

    @Test(
        "VoiceOver reads a row that opens something as one button with its title and second line"
    )
    func aRowThatOpensIsOneButton() async throws {
        let presses = Presses()
        try await hosting(
            MacLibraryRowButton(
                title: "Mara Quill",
                subtitle: "Low Tide Hours",
                selected: true,
                action: { presses.count += 1 }
            )
        ) { component in
            let name = "Mara Quill, Low Tide Hours"
            #expect(try buttons(component).map(\.names) == [[name]])
            #expect(try component.words().isEmpty)

            try await component.interact(.openLibraryRow) {
                try component.click(name)
            }

            #expect(presses.count == 1)
        }
    }

    @Test(
        "VoiceOver reads a row's words, then its Remove, and a press on the words does nothing"
    )
    func aRowWithARemoveButtonReadsItsWordsThenTheButton() async throws {
        let presses = Presses()
        // The row as the people picker shows a new credit, the one screen
        // with rows that end in Remove: it has no second line.
        try await hosting(
            MacLibraryRow(
                title: "Mara Quill",
                chip: "New",
                remove: { presses.count += 1 }
            )
        ) { component in
            let read = try component.elements()
                .compactMap { $0.textWords ?? $0.names.first }
            #expect(read == ["Mara Quill", "New", "Remove Mara Quill"])

            try await component.interact(.pressLibraryRowWords) {
                try component.click("Mara Quill")
            }
            #expect(presses.count == 0)

            try await component.interact(.removeLibraryRow) {
                try component.click("Remove Mara Quill")
            }
            #expect(presses.count == 1)
        }
    }
}
