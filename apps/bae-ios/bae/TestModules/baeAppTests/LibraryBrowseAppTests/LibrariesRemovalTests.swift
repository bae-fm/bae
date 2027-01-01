import BaeKit
import FakeCore
import IosServices
import SwiftUI
import XCTest

@testable import IosLibrary
@testable import baeAppTestSupport

/// A removal from the Libraries screen that left the library's files on the
/// iPhone, over a fake host: the dialog that says why, and what its buttons
/// do.
///
/// Spec, §6.4 Removing a library from a device; §11.6: each view's work in an
/// interaction stays within its budget.
@MainActor
final class LibrariesRemovalTests: HostedTestCase {
    private static func filesLeft(
        _ category: BridgeErrorCategory,
        canRetry: Bool
    ) -> BridgeUnfinishedRemoval {
        BridgeUnfinishedRemoval(
            error: .Diagnostic(category: category, detail: "The files remain"),
            filesRemain: true,
            canRetry: canRetry
        )
    }

    /// The Libraries screen once the person has removed Studio, whose files
    /// remain as `left` says, shown while `shown` says so.
    private func removed(
        leaving left: BridgeUnfinishedRemoval,
        shown: Shown = Shown()
    ) async throws -> (HostedScreen, FakeBridgeHost) {
        let host = FakeBridgeHost(libraries: [
            .fake(id: "library-1", name: "Household", isActive: true),
            .fake(id: "library-2", name: "Studio"),
        ])
        host.removals.leaves.change { $0 = left }
        let screen = try await HostedScreen.viewOnFakeHost(
            LeftAndOpenedAgain(shown: shown)
                .environment(\.sessionActions, Self.actions(over: host)),
            over: host,
            for: self
        )
        try await screen.untilSettled("Libraries to list its libraries") {
            screen.find(.button(starting: "Studio")) != nil
        }
        try await screen.settledTap(.button("Options for Studio"))
        try await screen.settledTap(.button("Remove…"))
        try await screen.settledTap(.button("Remove"))
        _ = try await screen.element(.text("Could not remove the library"))
        _ = try await screen.element(.text(try XCTUnwrap(DisplayError(left.error)).line))
        return (screen, host)
    }

    /// What the Libraries screen asks of the session here: its libraries.
    private static func actions(over host: FakeBridgeHost) -> SessionActions {
        SessionActions(
            listLibraries: { try await host.listLibraries() },
            switchLibrary: { _ in XCTFail("no library is opened") },
            prepareDeviceReset: { preconditionFailure("no library is reset") },
            resetDevice: { _, _ in XCTFail("no library is reset") },
            restoreFromCode: { _ in XCTFail("no library is restored") },
            leaveLibrary: { XCTFail("the open library stays open") },
            signInAgain: nil
        )
    }

    func testRetryOnTheFilesDialogShowsTheStepsAndAsksAgainAfterAFailure() async throws {
        let (screen, host) = try await removed(
            leaving: Self.filesLeft(.network, canRetry: true)
        )
        let stillLeft = Self.filesLeft(.databaseDamaged, canRetry: true)
        let reason = try XCTUnwrap(DisplayError(stillLeft.error)).line
        host.removals.finishingLeaves.change { $0 = stillLeft }
        host.line.hold(call: "finishRemovals")
        let retry = try await screen.element(.button("Retry"))
        let over = try await screen.performing(
            .retryLibraryFiles,
            settling: "the dialog to say why the files still remain",
            until: { screen.find(.text(reason)) != nil }
        ) {
            try await screen.activate(retry)
            try await screen.untilSettled("the finishing to be under way")
            host.removals.showFinishingStep(
                BridgeSetupProgress(
                    step: .finishingRemovals,
                    key: "core.library.setup_step.finishing_removals",
                    done: 0,
                    total: 0,
                    fraction: nil
                )
            )
            try await screen.untilSettled("the finishing's step to show") {
                screen.find(.text("Finishing earlier removals…")) != nil
            }
            XCTAssertNil(screen.find(.button(starting: "Household")))
            host.line.handOnHeld(call: "finishRemovals")
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))

        // A try that succeeds shows nothing more.
        host.removals.finishingLeaves.change { $0 = nil }
        host.line.release(call: "finishRemovals")
        try await screen.settledTap(.button("Retry"))
        try await screen.gone(.text("Could not remove the library"))
        _ = try await screen.element(.button(starting: "Household"))
        XCTAssertEqual(
            host.line.calls.all.filter { $0.name == "finishRemovals" }.count,
            2
        )
    }

    func testATryThatFailsAfterThePersonLeftAsksOnTheNextScreen() async throws {
        let shown = Shown()
        let (screen, host) = try await removed(
            leaving: Self.filesLeft(.network, canRetry: true),
            shown: shown
        )
        let stillLeft = Self.filesLeft(.databaseDamaged, canRetry: true)
        let reason = try XCTUnwrap(DisplayError(stillLeft.error)).line
        host.removals.finishingLeaves.change { $0 = stillLeft }
        host.line.hold(call: "finishRemovals")
        try await screen.settledTap(.button("Retry"))
        shown.libraries = false
        try await screen.gone(.text("Libraries"))
        shown.libraries = true
        _ = try await screen.element(.text("Libraries"))

        host.line.release(call: "finishRemovals")
        try await screen.untilSettled("the next screen to say why the files remain") {
            screen.find(.text(reason)) != nil
        }
        _ = try await screen.element(.button("Retry"))
    }

    func testOKOnTheFilesDialogClosesItWhereNoRetryCanHelp() async throws {
        let (screen, host) = try await removed(
            leaving: Self.filesLeft(.databaseDamaged, canRetry: false)
        )
        XCTAssertNil(screen.find(.button("Retry")))
        XCTAssertNil(screen.find(.button("Cancel")))
        let ok = try await screen.element(.button("OK"))
        let over = try await screen.performing(
            .acknowledgeLibraryFiles,
            settling: "the dialog to close",
            until: { screen.find(.text("Could not remove the library")) == nil }
        ) {
            try await screen.activate(ok)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertFalse(host.line.calls.all.contains { $0.name == "finishRemovals" })
    }
}

/// Whether the Libraries screen shows, which a person changes by going back
/// and opening it again.
@MainActor
@Observable
private final class Shown {
    var libraries = true
}

/// The Libraries screen, made anew each time the person opens it.
private struct LeftAndOpenedAgain: View {
    let shown: Shown

    var body: some View {
        if shown.libraries {
            IosLibraryLibraries(back: Text("Albums"))
        }
    }
}
