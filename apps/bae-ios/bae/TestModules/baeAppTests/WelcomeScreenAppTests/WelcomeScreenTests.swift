import BaeKit
import FakeCore
import UIKit
import XCTest

@testable import baeAppTestSupport

final class WelcomeScreenTests: HostedTestCase {
    private static let listingCalls = [
        RecordedCall("listLibraries"), RecordedCall("savedRestoreCodes"),
    ]

    @MainActor
    private func welcome(empty: Bool = false) async throws -> (HostedScreen, OwedAnswers) {
        let host = FakeBridgeHost(
            libraries: empty ? [] : [.fake(id: "welcome-library", name: "Practice")]
        )
        let screen = try await HostedScreen.welcome(over: host, for: self)
        XCTAssertEqual(
            host.line.calls.all.sorted { $0.name < $1.name },
            Self.listingCalls + [
                RecordedCall("unfinishedJoins"), RecordedCall("unfinishedRestores"),
            ]
        )
        return (screen, host.line)
    }

    @MainActor
    private func openEnterCode() async throws -> (HostedScreen, OwedAnswers) {
        let (screen, line) = try await welcome()
        try await tap(.button("Add library"), on: screen, line: line, counting: .openAddLibrary)
        try await tap(
            .button("Enter code"),
            on: screen,
            line: line,
            counting: .openWelcomeCode,
            calls: Self.listingCalls
        )
        try requireCodeFieldFocus(on: screen)
        return (screen, line)
    }

    @MainActor
    func testContinueIsOffUntilTheCodeFieldHoldsText() async throws {
        let (screen, line) = try await openEnterCode()
        let continueShown = try XCTUnwrap(screen.find(.button("Continue")))
        XCTAssertFalse(continueShown.isEnabled)
        let codeField = HostedQuery.field("Restore code or invite")
        XCTAssertNotNil(screen.find(codeField))
        try await check(.typeWelcomeCode, on: screen, line: line) {
            try await screen.type("ABCD")
        }
        XCTAssertEqual(screen.find(codeField)?.value, "ABCD")
        XCTAssertTrue(try XCTUnwrap(screen.find(.button("Continue"))).isEnabled)
    }

    @MainActor
    func testScanCodeOpensTheScannerAndCancelReturns() async throws {
        let (screen, line) = try await welcome()
        try await tap(.button("Add library"), on: screen, line: line, counting: .openAddLibrary)
        try await tap(.button("Scan code"), on: screen, line: line, counting: .openWelcomeScanner)
        let instructions = HostedQuery.text(
            "Scan a restore code shown in bae on one of your devices, or an invite."
        )
        XCTAssertNotNil(screen.find(instructions))
        try await tap(
            .button("Cancel"),
            on: screen,
            line: line,
            counting: .closeWelcomeScanner,
            calls: Self.listingCalls
        )
        XCTAssertNotNil(screen.find(.button("Add library")))
        XCTAssertNil(screen.find(instructions))
    }

    @MainActor
    func testClosingTheScannerKeepsTheLibraries() async throws {
        let (screen, line) = try await welcome()
        try await screen.settledTap(.button("Add library"))
        try await screen.settledTap(.button("Scan code"))
        line.hold(call: "listLibraries")
        try await screen.tap(.button("Cancel"))
        try await screen.untilSettled(
            "the welcome before its listing answers",
            handingOnAnswers: false
        )
        XCTAssertNotNil(screen.find(.button(containing: "Practice")))
        XCTAssertTrue(line.handOnHeld(call: "listLibraries"))
        try await screen.untilSettled()
        XCTAssertNotNil(screen.find(.button(containing: "Practice")))
    }

    @MainActor
    func testACodeThatDoesNotReadSaysSoOnTheSheet() async throws {
        let (screen, line) = try await openEnterCode()
        try await check(.typeWelcomeCode, on: screen, line: line) {
            try await screen.type("not a code")
        }
        try await tap(
            .button("Continue"),
            on: screen,
            line: line,
            counting: .submitInvalidWelcomeCode
        )
        XCTAssertNotNil(screen.find(.text("Something went wrong with your settings.")))
        XCTAssertNotNil(screen.find(.button("Continue")))
    }

    @MainActor
    func testEnterCodeOpensDirectlyOnAnEmptyDevice() async throws {
        let (screen, line) = try await welcome(empty: true)
        try await tap(
            .button("Enter code"),
            on: screen,
            line: line,
            counting: .openWelcomeCodeOnEmptyDevice,
            calls: Self.listingCalls
        )
        XCTAssertNotNil(screen.find(.button("Continue")))
        try requireCodeFieldFocus(on: screen)
    }

    @MainActor
    private func requireCodeFieldFocus(on screen: HostedScreen) throws {
        _ = try XCTUnwrap(
            screen.views(of: UIView.self)
                .first {
                    ($0 is UITextField || $0 is UITextView) && $0.isFirstResponder
                },
            "The code field should take focus when its sheet opens."
        )
    }

    @MainActor
    private func tap(
        _ query: HostedQuery,
        on screen: HostedScreen,
        line: OwedAnswers,
        counting interaction: Interaction,
        calls: [RecordedCall] = [],
        file: StaticString = #filePath,
        sourceLine: UInt = #line
    ) async throws {
        let button = try XCTUnwrap(screen.find(query), file: file, line: sourceLine)
        try await check(
            interaction,
            on: screen,
            line: line,
            calls: calls,
            file: file,
            sourceLine: sourceLine
        ) {
            try await screen.activate(button)
        }
    }

    @MainActor
    private func check(
        _ interaction: Interaction,
        on screen: HostedScreen,
        line: OwedAnswers,
        calls: [RecordedCall] = [],
        file: StaticString = #filePath,
        sourceLine: UInt = #line,
        input: () async throws -> Void
    ) async throws {
        let before = line.calls.all.count
        let over = try await screen.performing(
            interaction,
            settling: String(describing: interaction),
            file: file,
            line: sourceLine,
            input
        )
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"), file: file, line: sourceLine)
        XCTAssertEqual(
            line.calls.all.dropFirst(before).sorted { $0.name < $1.name },
            calls,
            file: file,
            line: sourceLine
        )
    }
}
