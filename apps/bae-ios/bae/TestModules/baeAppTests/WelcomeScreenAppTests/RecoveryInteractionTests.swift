import BaeKit
import FakeCore
import IosServices
import SwiftUI
import XCTest

@testable import IosWelcome
@testable import baeAppTestSupport

/// The screens that offer to recover a library or to retry a step, each shown
/// over a fake host with the failure its test gives. Each test performs one
/// interaction as the person does, waits until the app has settled, reads the
/// budget check before it reads the window's accessibility tree, then checks
/// what the screen shows and which call the screen made.
///
/// Spec, §9.1 Opening a library; §6.4 Resetting a device, A reset or restore
/// that stops partway, Removing a library from a device; §11.6: each view's
/// work in an interaction stays within its budget.
@MainActor
final class RecoveryInteractionTests: HostedTestCase {
    private let failure = DisplayError(line: "Something went wrong.", detail: "the cause")

    func testTappingResetFromCloudAsksTheQuestionAndResetRunsTheReset() async throws {
        let host = FakeBridgeHost()
        var resets = 0
        let screen = try await HostedScreen.viewOnFakeHost(
            IosWelcomeReset(
                libraryId: "library-1",
                from: .cloud,
                failure: nil,
                prepare: {
                    try host.prepareDeviceReset(libraryId: "library-1", deviceName: "iPhone")
                },
                onReset: { _, _ in resets += 1 },
                onSignIn: { _, _ in }
            ),
            for: self
        )
        let offer = try await screen.element(.button("Reset from cloud…"))
        let over = try await screen.performing(
            .askResetFromCloud,
            settling: "the question to show",
            until: { screen.find(.button("Reset")) != nil }
        ) {
            try await screen.activate(offer)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        let confirmed = try await screen.performing(
            .confirmResetFromCloud,
            settling: "the reset to run",
            until: { resets == 1 }
        ) {
            try await screen.tap(.button("Reset"))
        }
        XCTAssertTrue(confirmed.isEmpty, confirmed.joined(separator: "\n"))
        XCTAssertEqual(host.line.calls.all.map(\.name), ["prepareDeviceReset"])
    }

    func testTheOfferAfterAFailedOpenNamesTheComputerThatKeepsTheLibrary() async throws {
        let host = FakeBridgeHost()
        let screen = try await HostedScreen.viewOnFakeHost(
            IosWelcomeReset(
                libraryId: "library-1",
                from: .computer(name: "Study Mac"),
                failure: ScreenFailure(
                    step: .libraryOpen(libraryId: "library-1"),
                    error: failure
                ),
                prepare: {
                    try host.prepareDeviceReset(libraryId: "library-1", deviceName: "iPhone")
                },
                onReset: { _, _ in },
                onSignIn: { _, _ in }
            ),
            for: self
        )
        try await screen.settledTap(.button("Reset from Study Mac…"))
        _ = try await screen.element(.any(containing: "Reset from Study Mac?"))
    }

    func testTappingFinishResetFromCloudRunsTheFinish() async throws {
        var finishes = 0
        let screen = try await HostedScreen.viewOnFakeHost(
            IosWelcomeResetUnfinished(
                from: .cloud,
                failure: nil,
                onFinish: { finishes += 1 },
                onSignIn: { _ in }
            ),
            for: self
        )
        let finish = try await screen.element(.button("Finish reset from cloud"))
        let over = try await screen.performing(
            .finishResetFromCloud,
            settling: "the finish to run",
            until: { finishes == 1 }
        ) {
            try await screen.activate(finish)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
    }

    func testTappingFinishRemovingRunsTheFinishAndCancelLeavesTheLibraryWaiting() async throws {
        var finishes = 0
        var leaves = 0
        let screen = try await HostedScreen.viewOnFakeHost(
            DeletionUnfinishedScreen(
                failure: nil,
                onFinish: { finishes += 1 },
                onLeave: { leaves += 1 }
            ),
            for: self
        )
        let finish = try await screen.element(.button("Finish removing this library"))
        let over = try await screen.performing(
            .finishRemoval,
            settling: "the finish to run",
            until: { finishes == 1 }
        ) {
            try await screen.activate(finish)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        let cancel = try await screen.element(.button("Cancel"))
        let left = try await screen.performing(
            .leaveRemovalUnfinished,
            settling: "the screen to leave the library waiting",
            until: { leaves == 1 }
        ) {
            try await screen.activate(cancel)
        }
        XCTAssertTrue(left.isEmpty, left.joined(separator: "\n"))
    }

    func testTappingRetryOnTheIncompleteRemovalRunsTheRetry() async throws {
        var retries = 0
        let screen = try await HostedScreen.viewOnFakeHost(
            RemovalIncompleteScreen(
                error: failure,
                canRetry: true,
                onRetry: { retries += 1 }
            ),
            for: self
        )
        let retry = try await screen.element(.button("Retry"))
        let over = try await screen.performing(
            .retryRemoval,
            settling: "the retry to run",
            until: { retries == 1 }
        ) {
            try await screen.activate(retry)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
    }

    func testTappingRetryOnTheFailedListRunsTheRetry() async throws {
        var retries = 0
        let screen = try await HostedScreen.viewOnFakeHost(
            IosWelcomeOpeningFailed(
                failure: ScreenFailure(step: .libraryList, error: failure),
                onRetry: { retries += 1 }
            ),
            for: self
        )
        let retry = try await screen.element(.button("Retry"))
        let over = try await screen.performing(
            .retryFailedStep,
            settling: "the retry to run",
            until: { retries == 1 }
        ) {
            try await screen.activate(retry)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
    }

    func testTappingDetailsOnTheFailedListShowsTheCause() async throws {
        let screen = try await HostedScreen.viewOnFakeHost(
            IosWelcomeOpeningFailed(
                failure: ScreenFailure(step: .libraryList, error: failure),
                onRetry: {}
            ),
            for: self
        )
        let details = try await screen.element(.button("Details"))
        let over = try await screen.performing(
            .showFailureDetails,
            settling: "the cause to show",
            until: { screen.find(.any(containing: "the cause")) != nil }
        ) {
            try await screen.activate(details)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
    }
}
