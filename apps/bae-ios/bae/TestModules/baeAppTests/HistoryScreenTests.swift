import XCTest

@testable import baeAppTestSupport

final class HistoryScreenTests: XCTestCase {
    /// The person's menu opens History, which has no plays yet, and its
    /// menu of whose plays to show names the library's one person.
    @MainActor
    func testThePersonsMenuOpensAnEmptyHistory() async throws {
        let screen = try await HostedScreen.library(for: self)
        try await screen.tap(.button("Your menu"))
        try await screen.tap(.button("History"))
        _ = try await screen.element(.text("No plays yet"))
        try await screen.tap(.button("Everyone"))
        _ = try await screen.element(.button("UI Test"))
        XCTAssertGreaterThanOrEqual(screen.all(.button("Everyone")).count, 2)
        try await screen.closeMenu()
    }
}
