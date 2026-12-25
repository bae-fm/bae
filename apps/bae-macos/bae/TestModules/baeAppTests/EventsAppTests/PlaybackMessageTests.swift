import AppKit
import BaeKit
import FakeCore
import Testing

@testable import BaeKitViews
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWorkBudgets

/// Spec, §7.7: the alerts of a playback failure, of a receiver that forgot
/// this device and of a cast that a receiver refused.
@MainActor
@Suite("The playback alerts", .serialized)
struct PlaybackMessageTests {
    private static let kitchen = BridgeCastReceiver(
        id: "kitchen",
        name: "Kitchen",
        kind: .airPlay,
        model: nil,
        address: "192.0.2.1",
        takesVolume: true
    )

    @Test("A diagnostic playback failure shows its line and causes")
    func aDiagnosticPlaybackFailureShowsItsCategorysLineAndCauses()
        async throws
    {
        try await Self.open { run in
            try await run.checkBudget(.showPlaybackFailure) {
                run.app.handle.deliverPlayback(
                    Self.failed(
                        .diagnostic(
                            failure: .internal,
                            detail: "the decoder stopped"
                        )
                    )
                )
                _ = try await run.openSheet()
            }
            let alert = try await run.openSheet()
            let words = try run.alertWords(in: alert).joined(separator: "\n")
            #expect(words.contains("Something went wrong."), "\(words)")
            #expect(words.contains("the decoder stopped"), "\(words)")

            let ok = try run.button("OK", of: alert)
            try await run.checkInteraction(
                .dismissPlaybackFailure,
                on: run.app.line,
                call: RecordedCall("dismissPlaybackFailure"),
                answer: { run.app.handle.deliverPlayback(.fake(.stopped)) }
            ) {
                HostedInput.press(ok)
            }
            try await run.settled("the alert to close") {
                run.window.attachedSheet == nil
            }
        }
    }

    @Test("Pair again on a receiver that refuses shows its alert")
    func aRefusedCastShowsItsAlert() async throws {
        try await Self.open { run in
            run.app.handle.fakePlayback.seedCastRefusal(
                .Diagnostic(
                    category: .airPlayBusy(receiver: "Kitchen"),
                    detail: "Test refusal"
                )
            )
            let forgot = try await Self.forget(in: run)
            let pair = try run.button("Pair again…", of: forgot)
            try await run.checkInteraction(
                .pairAgainOnRefusingReceiver,
                on: run.app.line,
                call: RecordedCall("castTo", "kitchen"),
                answer: { run.app.handle.deliverPlayback(.fake(.stopped)) }
            ) {
                HostedInput.press(pair)
                try await run.settled("the refusal to show") {
                    guard let sheet = run.window.attachedSheet else {
                        return false
                    }
                    return try run.alertWords(in: sheet)
                        .contains("Could not play on Kitchen")
                }
            }

            let refusal = try await run.openSheet()
            let ok = try run.button("OK", of: refusal)
            try await run.checkBudget(.dismissCastRefusal) {
                HostedInput.press(ok)
                try await run.settled("the refusal to close") {
                    run.window.attachedSheet == nil
                }
            }
        }
    }

    @Test("Pair again casts to the receiver that forgot this Mac")
    func pairAgainCastsToTheReceiverThatForgotThisComputer() async throws {
        try await Self.open { run in
            run.app.handle.fakePlayback.seedCastReceivers([
                BridgeListedCastReceiver(
                    receiver: Self.kitchen,
                    isCasting: false
                )
            ])
            let forgot = try await Self.forget(in: run)
            let pair = try run.button("Pair again…", of: forgot)
            try await run.checkInteraction(
                .pairAgain,
                on: run.app.line,
                call: RecordedCall("castTo", "kitchen"),
                answer: {}
            ) {
                HostedInput.press(pair)
            }
            try await run.settled("the alert to close") {
                run.window.attachedSheet == nil
            }
            #expect(run.calls("dismissPlaybackFailure").count == 1)
        }
    }

    private static func failed(_ reason: BridgePlaybackErrorReason)
        -> BridgePlaybackValues
    {
        var values = BridgePlaybackValues.fake(.stopped)
        values.failure = reason
        return values
    }

    /// Core says the receiver forgot this device: the alert that shows it.
    private static func forget(in run: GridWindow) async throws -> NSWindow {
        run.app.handle.deliverPlayback(
            failed(
                .audioOutput(problem: .airPlayPairingLost(receiver: kitchen))
            )
        )
        let alert = try await run.openSheet()
        #expect(
            try run.alertWords(in: alert)
                .contains("Could not play on the receiver")
        )
        return alert
    }

    private static func open(
        _ body: (GridWindow) async throws -> Void
    ) async throws {
        try await GridWindow.openFake(.landscape) { run in
            try await run.withKeyFocus {
                try await body(run)
            }
        }
    }
}
