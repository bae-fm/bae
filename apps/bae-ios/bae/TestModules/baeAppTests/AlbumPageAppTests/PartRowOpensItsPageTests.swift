import FakeCore
import XCTest

@testable import IosServices
@testable import baeAppTestSupport

/// The person taps a part's row on a work's page, in a window of the running
/// app, over a fake core that gives the library the work Tidewater Suite with
/// its parts. The part's own page opens, with the part as its header and none
/// of the suite's sections, and every view the window counts does no more
/// SwiftUI work than its budget from the tap until the app has settled.
///
/// Spec, §2.4, *A work's page*: on its work's page, a part opens its own page.
final class PartRowOpensItsPageTests: HostedTestCase {
    @MainActor
    func testThePartsPageShowsThePartAsItsHeader() async throws {
        let library = FakeLibrary(
            works: [.tidewaterSuite, .ebb, .flow]
        )
        let screen = try await HostedScreen.fakeLibrary(
            library,
            opening: .work(id: FakeWorkPage.suiteId),
            showing: .button(starting: "Tidewater: Ebb"),
            for: self
        )
        let row = try await screen.element(.button(starting: "Tidewater: Ebb"))
        let over = try await screen.counting("opening the part's page") {
            try await screen.activate(row)
            try await screen.untilSettled("the part's page to open") {
                library.line.calls.all.contains(
                    RecordedCall("workHead.setId", FakeWorkPage.ebbId)
                )
            }
            return WorkBudgets.overBudget(.openWorkPart, counter: screen.work)
        }
        _ = try await screen.element(.text("Tidewater: Ebb"))
        _ = try await screen.element(.text("Ines Harrow"))
        try await screen.gone(.button(starting: "Tidewater: Flow"))
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertEqual(
            library.calls(startingWith: "workHead"),
            [
                RecordedCall("workHead.setId", FakeWorkPage.suiteId),
                RecordedCall("workHead.setId", FakeWorkPage.ebbId),
            ]
        )
    }
}
