import XCTest

@testable import baeAppTestSupport

/// A part of a work listed away from its work's page opens the page of the
/// work it is part of. The fixture's Tidewater Suite has the parts Ebb and
/// Flow: only the suite's own page has its title as its header and lists Flow.
final class PartPagesTests: XCTestCase {
    /// Fails unless the page shown is Tidewater Suite's.
    @MainActor
    private func assertShowsTheSuite(_ screen: HostedScreen) async throws {
        _ = try await screen.element(.text("Tidewater Suite, Ines Harrow"))
        _ = try await screen.element(.button(starting: "Tidewater: Flow"))
    }

    @MainActor
    func testAPartInAnAlbumsDetailsOpensTheWorkItIsPartOf() async throws {
        let screen = try await HostedScreen.library(for: self)
        try await screen.tap(.button("Paper Lanterns, The Cold Assassins"))
        try await screen.tap(.any(starting: "Tidewater: Ebb"))
        try await assertShowsTheSuite(screen)
    }

    @MainActor
    func testAPartOnAPersonsPageOpensTheWorkItIsPartOf() async throws {
        let screen = try await HostedScreen.library(for: self)
        try await screen.tap(.button("Albums"))
        try await screen.tap(.button("Composers"))
        try await screen.tap(.button(starting: "Ines Harrow"))
        try await screen.tap(.button(starting: "Tidewater: Ebb"))
        try await assertShowsTheSuite(screen)
    }
}
