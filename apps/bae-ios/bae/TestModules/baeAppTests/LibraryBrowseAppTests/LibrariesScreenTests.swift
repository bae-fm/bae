import BaeKit
import FakeCore
import XCTest

@testable import IosWelcome
@testable import baeAppTestSupport

/// The Libraries screen, which the library screen's More menu opens, over a
/// fake core on a device that lists the open library, Household, in the
/// cloud, and another, Studio, that is only on this device.
///
/// Spec, §9.5: Libraries lists each library on the device with its storage
/// provider and account, and a tap on another library opens it in place of
/// the open one; §6.4: a row's menu removes the library after a question,
/// and removing the open library closes it first; §11.6: each view's work in
/// an interaction stays within its budget.
final class LibrariesScreenTests: HostedTestCase {
    private static let album = "Twelve Discs, Wilder Fenn"
    private static let cloud = BridgeStorageLocation.s3(
        bucket: "household-music",
        region: "eu-west-1",
        endpoint: nil,
        profile: nil
    )

    private static let libraries = [
        BridgeLibrary.fake(
            id: "library-1",
            name: "Household",
            state: .openable(storage: cloud),
            isActive: true
        ),
        BridgeLibrary.fake(id: "library-2", name: "Studio"),
    ]

    @MainActor
    private func more(_ choice: String) async throws -> (HostedScreen, FakeLibrary) {
        let library = FakeLibrary(libraries: Self.libraries)
        let screen = try await HostedScreen.fakeLibrary(library, showing: Self.album, for: self)
        try await screen.tap(.button("More"))
        return (screen, library)
    }

    /// Opens Libraries by its route, so that the case opens no menu to reach
    /// it, and waits for both rows.
    @MainActor
    private func opened() async throws -> (HostedScreen, FakeLibrary) {
        let library = FakeLibrary(libraries: Self.libraries)
        let screen = try await HostedScreen.fakeLibrary(
            library,
            opening: .libraries,
            showing: .button(starting: "Studio"),
            for: self
        )
        return (screen, library)
    }

    @MainActor
    func testChoosingLibrariesInTheMoreMenuListsEachLibraryWithItsStorage() async throws {
        let (screen, _) = try await more("Libraries")
        let over = try await screen.counting("opening Libraries") {
            try await screen.tap(.button("Libraries"))
            try await screen.untilSettled("Libraries to list its libraries") {
                screen.find(.button(starting: "Studio")) != nil
            }
            return WorkBudgets.overBudget(.openLibraries, counter: screen.work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        _ = try await screen.element(.text("Libraries"))
        _ = try await screen.element(
            .button(ending: Self.cloud.accountLine)
        )
        _ = try await screen.element(.button(ending: "Local only"))
    }

    @MainActor
    func testBackReturnsToTheLibrary() async throws {
        // Libraries opens from the library's More menu, so the library's
        // screen under it has drawn before Back shows it again.
        let (screen, _) = try await more("Libraries")
        try await screen.tap(.button("Libraries"))
        try await screen.untilSettled("Libraries to list its libraries") {
            screen.find(.button(starting: "Studio")) != nil
        }
        let back = try await screen.element(.button("Albums"))
        let over = try await screen.performing(
            .leaveLibraries,
            settling: "the library's screen to show",
            until: { screen.find(.button("More")) != nil }
        ) {
            try await screen.activate(back)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
    }

    @MainActor
    func testUnreadableLibrariesOfferRemovalWithoutOpening() async throws {
        let unnamed = BridgeLibrary(
            id: "damaged-name",
            name: nil,
            path: "/libraries/damaged-name",
            state: .nameUnreadable,
            isActive: false,
            offersOpen: false
        )
        let unreadable = BridgeLibrary.fake(
            id: "damaged-settings",
            name: "Practice",
            state: .unreadable(
                error: .Diagnostic(category: .config, detail: "Unreadable settings")
            ),
            offersOpen: false
        )
        let library = FakeLibrary(libraries: Self.libraries + [unnamed, unreadable])
        let screen = try await HostedScreen.fakeLibrary(
            library,
            opening: .libraries,
            showing: .text(unnamed.id),
            for: self
        )
        _ = try await screen.element(.button("Remove…"))
        _ = try await screen.element(.button("Options for Practice"))
        XCTAssertNil(screen.find(.button(starting: unnamed.title)))
        XCTAssertNil(screen.find(.button(starting: unreadable.title)))
    }

    @MainActor
    func testALibraryWhoseNameCantBeReadHasNoDangerTone() {
        XCTAssertNil(LibraryRow.stateTone(.nameUnreadable))
        XCTAssertEqual(
            LibraryRow.stateTone(
                .unreadable(
                    error: .Diagnostic(category: .config, detail: "Unreadable settings")
                )
            ),
            .danger
        )
    }

    @MainActor
    func testDetailsOnARowOpensASheetWithItsStorage() async throws {
        let (screen, library) = try await opened()
        try await screen.tap(.button("Options for Household"))
        let details = try await screen.element(.button("Details…"))
        let over = try await screen.performing(
            .openLibraryDetails,
            settling: "the details to show",
            until: { screen.find(.text("Provider")) != nil }
        ) {
            try await screen.activate(details)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        _ = try await screen.element(.text("Unsent changes"))
        _ = try await screen.element(.text("Bucket"))
        XCTAssertEqual(
            library.line.calls.all.filter { $0.name == "libraryStanding" }.map(\.arguments),
            ["library-1"]
        )
    }

    /// The app's own session over the fake core, whose Household library
    /// has the album and whose Studio library has none.
    @MainActor
    private func openedInSession() async throws -> (HostedScreen, FakeSession) {
        let session = FakeSession(libraries: Self.libraries) { libraryId in
            libraryId == "library-1" ? [.twelveDiscs] : []
        }
        let screen = try await HostedScreen.fakeSession(
            session,
            showing: Self.album,
            for: self
        )
        try await screen.tap(.button("More"))
        try await screen.tap(.button("Libraries"))
        try await screen.untilSettled("Libraries to list its libraries") {
            screen.find(.button(starting: "Studio")) != nil
        }
        return (screen, session)
    }

    @MainActor
    func testATapOnAnotherLibraryOpensItInPlaceOfTheOpenOne() async throws {
        let (screen, session) = try await openedInSession()
        let over = try await screen.counting("opening another library") {
            try await screen.tap(.button(starting: "Studio"))
            try await screen.untilSettled("Studio to open in place of Household") {
                screen.find(.button(starting: "Studio")) == nil
                    && screen.find(.button("More")) != nil
            }
            return WorkBudgets.overBudget(.switchLibrary, counter: screen.work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertNil(screen.find(.button(containing: Self.album)))
        XCTAssertEqual(
            session.line.calls.all.filter { $0.name == "closeLibrary" }.count,
            1
        )
    }

    @MainActor
    func testRemoveOnAnotherLibraryAsksBeforeRemovingIt() async throws {
        let (screen, library) = try await opened()
        try await screen.tap(.button("Options for Studio"))
        let over = try await screen.counting("asking to remove another library") {
            try await screen.tap(.button("Remove…"))
            try await screen.untilSettled("the question to show") {
                screen.find(.button("Cancel")) != nil
            }
            return WorkBudgets.overBudget(.askToRemoveLibrary, counter: screen.work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        _ = try await screen.element(.text("Remove Studio from this iPhone?"))
        _ = try await screen.element(
            .text("The library will remain in the cloud and on your other devices.")
        )
        XCTAssertEqual(
            library.line.calls.all.filter { $0.name == "unsentBeforeRemoval" }.map(\.arguments),
            ["library-2"]
        )
        XCTAssertFalse(library.line.calls.all.contains { $0.name == "removeLibrary" })
    }

    @MainActor
    func testConfirmingTheRemovalOfAnotherLibraryRemovesItFromTheList() async throws {
        let (screen, library) = try await opened()
        try await screen.tap(.button("Options for Studio"))
        try await screen.tap(.button("Remove…"))
        try await screen.untilSettled("the question to show") {
            screen.find(.button("Remove")) != nil
        }
        let over = try await screen.counting("removing another library") {
            try await screen.tap(.button("Remove"))
            try await screen.untilSettled("the library to leave the list") {
                screen.find(.button(starting: "Studio")) == nil
            }
            return WorkBudgets.overBudget(.removeLibrary, counter: screen.work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertEqual(
            library.line.calls.all.filter { $0.name == "removeLibrary" }.map(\.arguments),
            ["library-2"]
        )
        _ = try await screen.element(.button(starting: "Household"))
    }

    @MainActor
    func testRemoveOnTheOpenLibraryClosesItAndAsksOnTheWelcome() async throws {
        let (screen, session) = try await openedInSession()
        try await screen.tap(.button("Options for Household"))
        let over = try await screen.counting("removing the open library") {
            try await screen.tap(.button("Remove…"))
            try await screen.untilSettled("the welcome to ask to remove Household") {
                screen.find(.text("Remove Household from this iPhone?")) != nil
            }
            return WorkBudgets.overBudget(.removeOpenLibrary, counter: screen.work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertEqual(
            session.line.calls.all.filter { $0.name == "closeLibrary" }.count,
            1
        )
        XCTAssertEqual(
            session.line.calls.all.filter { $0.name == "unsentBeforeRemoval" }.map(\.arguments),
            ["library-1"]
        )
    }
}
