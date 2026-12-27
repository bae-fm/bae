import BaeKit
import SwiftUI
import XCTest

@testable import IosComponents
@testable import baeAppTestSupport

/// A balanced page title or step text is never narrower than its longest
/// word, so no word that fits the screen breaks.
final class BalancedTextTests: HostedTestCase {
    /// Balanced on two lines, its first word would lose its end to the second.
    private let title = "Veröffentlichungsverzeichnis 1 und 2"

    @MainActor
    func testAPageHeadsLongWordStaysWhole() async throws {
        let screen = try await shown(pageHead())

        try await assertKeepsWhole(
            "Veröffentlichungsverzeichnis",
            of: title,
            role: .title,
            on: screen
        )
    }

    @MainActor
    func testAStepsTitleKeepsItsLongWordWhole() async throws {
        let screen = try await shown(IosStep(title) { EmptyView() })

        try await assertKeepsWhole(
            "Veröffentlichungsverzeichnis",
            of: title,
            role: .title,
            on: screen
        )
    }

    @MainActor
    func testAStepsTextKeepsItsLongWordWhole() async throws {
        let text = "Veröffentlichungsverzeichnisse im Raum und im Haus"
        let screen = try await shown(IosStep("Sync", text: text) { EmptyView() })

        try await assertKeepsWhole(
            "Veröffentlichungsverzeichnisse",
            of: text,
            role: .body,
            on: screen
        )
    }

    @MainActor
    func testBalancedTitlesAreHeaders() async throws {
        let screen = try await shown(pageHead())

        let heading = try await screen.element(.text(title))
        XCTAssertTrue(heading.traits.contains(.header))
    }

    @MainActor
    private func pageHead() -> some View {
        IosPageHead(title: title) {
            Color.clear
        } byline: {
            EmptyView()
        } actions: {
            EmptyView()
        }
    }

    /// `view` on a screen as wide as an iPhone's, 402 points.
    @MainActor
    private func shown(_ view: some View) async throws -> HostedScreen {
        try await HostedScreen.viewOnFakeHost(view.frame(width: 402), for: self)
    }

    /// The element that shows `text` is as wide as `word`, its longest word.
    @MainActor
    private func assertKeepsWhole(
        _ word: String,
        of text: String,
        role: ThemeText,
        on screen: HostedScreen
    ) async throws {
        let shown = try await screen.element(.text(text)).frame
        XCTAssertGreaterThanOrEqual(shown.width, wordWidth(word, role: role, at: .large))
    }
}
