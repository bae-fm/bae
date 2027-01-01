import BaeKit
import FakeCore
import XCTest

@testable import IosApp
@testable import IosServices
@testable import baeAppTestSupport

/// A reset of this iPhone's copy that fails, run by the app's own session over
/// a fake core: the iPhone lists Household, in the cloud.
///
/// Spec, §6.4 *Resetting a device* and *A copy behind another installation*;
/// §11.6: each view's work in an interaction stays within its budget.
final class ResetSignInInteractionTests: HostedTestCase {
    private static let libraryId = "library-1"
    private static let album = "Twelve Discs, Wilder Fenn"
    private static let household = BridgeLibrary.fake(
        id: libraryId,
        name: "Household",
        state: .openable(
            storage: .s3(
                bucket: "household-music",
                region: "eu-west-1",
                endpoint: nil,
                profile: nil
            )
        ),
        isActive: true
    )
    /// The first sentence of the notice of a library stored at `place`.
    private static func noticeSentence(from place: String = "the cloud") -> String {
        "Another installation of this device had newer changes, "
            + "so bae reset this device’s copy from \(place)."
    }
    /// The computer that keeps the library in the tests of a kept one.
    private static let computer = "Study Mac"
    private static let signedOutOfDropbox = BridgeError.Diagnostic(
        category: .signedOut(provider: .dropbox),
        detail: "Dropbox refused the saved sign-in"
    )

    /// The app with Household open, its copy not yet found behind.
    @MainActor
    private func openedInSession() async throws -> (HostedScreen, FakeSession) {
        let session = FakeSession(libraries: [Self.household]) { _ in [.twelveDiscs] }
        let screen = try await HostedScreen.fakeSession(
            session,
            showing: Self.album,
            for: self
        )
        return (screen, session)
    }

    /// Core decides that the open copy of a library in the cloud is behind.
    @MainActor
    private func decideCopyIsBehind(
        _ screen: HostedScreen,
        _ session: FakeSession
    ) async throws {
        try await decideCopyIsBehind(
            screen,
            session,
            from: .cloud,
            intro: BridgeMessage(key: "core.sync.copy_reset.notice", args: [])
        )
    }

    /// Core decides that the open copy of a library stored at `from` is
    /// behind, with a notice of one sentence, `intro`.
    @MainActor
    private func decideCopyIsBehind(
        _ screen: HostedScreen,
        _ session: FakeSession,
        from: BridgeStoredAt,
        intro: BridgeMessage
    ) async throws {
        try await screen.untilSettled("the app to wait for a copy reset") {
            session.line.calls.all.contains { $0.name == "copyReset" }
        }
        let handle = try XCTUnwrap(session.host.openedHandle.value)
        handle.fakeSync.copyResetDecision.change {
            $0 = BridgeCopyReset(
                from: from,
                notice: BridgeCopyResetNotice(intro: intro, counts: [])
            )
        }
        XCTAssertTrue(session.line.handOnHeld(call: "copyReset"))
    }

    /// Makes the next confirmation of a reset open the library.
    @MainActor
    private func succeedResets(_ session: FakeSession) {
        session.host.bootstrapError.change { $0 = nil }
        session.host.bootstrapResult.change {
            $0 = .opened(
                library: FakeOpenedLibrary(id: Self.libraryId, line: session.line)
            )
        }
    }

    @MainActor
    func testRetryAfterACopysFailedResetShowsItsNoticeOverTheLibrary() async throws {
        let (screen, session) = try await openedInSession()
        session.host.bootstrapError.change {
            $0 = .Diagnostic(category: .network, detail: "no route to the bucket")
        }
        try await decideCopyIsBehind(screen, session)
        try await screen.untilSettled("the failed reset to offer Retry") {
            screen.find(.button("Retry")) != nil
        }
        _ = try await screen.element(.text("Could not reset from cloud"))
        succeedResets(session)
        let retry = try await screen.element(.button("Retry"))
        let over = try await screen.performing(
            .retryReset,
            settling: "the library to open",
            until: { session.holder.current?.libraryId == Self.libraryId }
        ) {
            try await screen.activate(retry)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertEqual(resetCalls(session), ["confirmDeviceReset", "confirmDeviceReset"])
        _ = try await screen.element(.text(Self.noticeSentence()))
    }

    @MainActor
    func testACopysResetThatCannotBePreparedKeepsItsNotice() async throws {
        let (screen, session) = try await openedInSession()
        session.host.prepareResetError.change {
            $0 = .Diagnostic(category: .network, detail: "the device name is unreadable")
        }
        try await decideCopyIsBehind(screen, session)
        try await screen.untilSettled("the failed preparation to offer Retry") {
            screen.find(.button("Retry")) != nil
        }
        session.host.prepareResetError.change { $0 = nil }
        succeedResets(session)
        try await screen.settledTap(.button("Retry"))
        _ = try await screen.element(.text(Self.noticeSentence()))
    }

    /// The app once core decided the open copy is behind and the provider
    /// refused the sign-in of its reset.
    @MainActor
    private func openedWithARefusedReset() async throws -> (HostedScreen, FakeSession) {
        let (screen, session) = try await openedInSession()
        session.host.bootstrapError.change { $0 = Self.signedOutOfDropbox }
        try await decideCopyIsBehind(screen, session)
        try await screen.untilSettled("the refused reset to offer Sign in again") {
            screen.find(.button("Sign in again…")) != nil
        }
        return (screen, session)
    }

    /// The names of the calls that reset or finish resetting the library.
    @MainActor
    private func resetCalls(_ session: FakeSession) -> [String] {
        let names: Set = [
            "confirmDeviceReset", "confirmDeviceResetSignedIn",
            "resumeReplacement", "finishResetSignedIn",
        ]
        return session.line.calls.all.map(\.name).filter { names.contains($0) }
    }

    @MainActor
    func testARefusedResetNamesTheProviderAndOffersSignInAgain() async throws {
        let (screen, _) = try await openedWithARefusedReset()
        _ = try await screen.element(.text("Could not reset from cloud"))
        _ = try await screen.element(.text("Signed out of Dropbox"))
        XCTAssertNil(screen.find(.button("Retry")))
    }

    @MainActor
    func testSignInAgainResetsWithoutAskingAndShowsTheNoticeOverTheLibrary() async throws {
        let (screen, session) = try await openedWithARefusedReset()
        succeedResets(session)
        let signIn = try await screen.element(.button("Sign in again…"))
        let over = try await screen.performing(
            .signInAgainOnResetScreen,
            settling: "the library to open",
            until: { session.holder.current?.libraryId == Self.libraryId }
        ) {
            try await screen.activate(signIn)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertEqual(resetCalls(session), ["confirmDeviceReset", "confirmDeviceResetSignedIn"])
        _ = try await screen.element(.text(Self.noticeSentence()))
    }

    @MainActor
    func testAClosedSignInPageShowsTheRefusalAgain() async throws {
        let (screen, session) = try await openedWithARefusedReset()
        session.host.bootstrapError.change { $0 = .Cancelled }
        try await screen.settledTap(.button("Sign in again…"))
        XCTAssertEqual(resetCalls(session), ["confirmDeviceReset", "confirmDeviceResetSignedIn"])
        _ = try await screen.element(.text("Could not reset from cloud"))
        _ = try await screen.element(.text("Signed out of Dropbox"))
        _ = try await screen.element(.button("Sign in again…"))
    }

    /// Household, whose reset `from` where it is stored stopped partway.
    private static func stopped(from: BridgeStoredAt) -> BridgeLibrary {
        .fake(
            id: libraryId,
            name: "Household",
            state: .resetUnfinished(
                from: from,
                line: bridgeResetWords(from: from).unfinished
            ),
            isActive: true
        )
    }

    /// The app launched with Household's reset unfinished, whose sign-in the
    /// provider refused.
    @MainActor
    private func openedOnAnUnfinishedReset() async throws -> (HostedScreen, FakeSession) {
        let session = FakeSession(libraries: [Self.stopped(from: .cloud)]) { _ in [] }
        session.host.bootstrapError.change { $0 = Self.signedOutOfDropbox }
        let screen = try await HostedScreen.fakeSession(session, for: self)
        try await screen.untilSettled("the unfinished reset to offer Sign in again") {
            screen.find(.button("Sign in again…")) != nil
        }
        return (screen, session)
    }

    @MainActor
    func testBackAfterACancelledSignInKeepsTheLibraries() async throws {
        let (screen, session) = try await openedOnAnUnfinishedReset()
        let row = HostedQuery.button(containing: "Household")
        try await screen.swipeBack(screen.window.bounds.width * 0.9)
        try await screen.untilSettled("the welcome to list Household") {
            screen.find(row) != nil
        }
        try await screen.settledTap(row)
        session.host.bootstrapError.change { $0 = .Cancelled }
        try await screen.settledTap(.button("Sign in again…"))
        _ = try await screen.element(.button("Sign in again…"))
        session.line.hold(call: "listLibraries")
        try await screen.swipeBack(screen.window.bounds.width * 0.9)
        try await screen.untilSettled(
            "the welcome before its listing answers",
            handingOnAnswers: false
        )
        XCTAssertNotNil(screen.find(.text("Your libraries")))
        XCTAssertNotNil(screen.find(row))
        XCTAssertTrue(session.line.handOnHeld(call: "listLibraries"))
        try await screen.untilSettled()
        XCTAssertNotNil(screen.find(row))
    }

    @MainActor
    func testSignInAgainOnTheUnfinishedResetFinishesIt() async throws {
        let (screen, session) = try await openedOnAnUnfinishedReset()
        _ = try await screen.element(.text("Signed out of Dropbox"))
        XCTAssertNil(screen.find(.button("Finish reset from cloud")))
        succeedResets(session)
        let signIn = try await screen.element(.button("Sign in again…"))
        let over = try await screen.performing(
            .signInAgainOnUnfinishedReset,
            settling: "the library to open",
            until: { session.holder.current?.libraryId == Self.libraryId }
        ) {
            try await screen.activate(signIn)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertEqual(resetCalls(session), ["resumeReplacement", "finishResetSignedIn"])
        _ = try await screen.element(.text("No albums yet"))
    }
}

/// The resets of a library that a computer keeps.
extension ResetSignInInteractionTests {
    @MainActor
    func testACopysResetNamesTheComputerThatKeepsTheLibrary() async throws {
        let (screen, session) = try await openedInSession()
        session.host.bootstrapError.change {
            $0 = .Diagnostic(category: .network, detail: "the computer is asleep")
        }
        try await decideCopyIsBehind(
            screen,
            session,
            from: .computer(name: Self.computer),
            intro: BridgeMessage(
                key: "core.sync.copy_reset.notice_from_computer",
                args: [BridgeMessageArg(name: "computer", value: Self.computer)]
            )
        )
        try await screen.untilSettled("the failed reset to offer Retry") {
            screen.find(.button("Retry")) != nil
        }
        _ = try await screen.element(.text("Could not reset from \(Self.computer)"))
        succeedResets(session)
        try await screen.settledTap(.button("Retry"))
        _ = try await screen.element(.text(Self.noticeSentence(from: Self.computer)))
    }

    /// A launch whose finish of the reset from the computer fails without an
    /// error to show, as a cancelled one does.
    @MainActor
    func testAnUnfinishedResetNamesTheComputerThatKeepsTheLibrary() async throws {
        let session = FakeSession(
            libraries: [Self.stopped(from: .computer(name: Self.computer))]
        ) { _ in [] }
        session.host.bootstrapError.change { $0 = .Cancelled }
        let screen = try await HostedScreen.fakeSession(session, for: self)
        try await screen.untilSettled("the unfinished reset to offer its finish") {
            screen.find(.button("Finish reset from \(Self.computer)")) != nil
        }
        _ = try await screen.element(.text("Reset from \(Self.computer) did not finish."))
    }
}
