import AppKit
import BaeKit
import BaeKitViews
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// What the person answers a folder with on Find online, what core refuses of
/// it, and what a change of the folder's audio cancels. Spec §3.5 and §3.8.
extension FindOnlineCommandTests {
    @Test("A refused Cancel says why and keeps Find online")
    func aFailedCancelIsToldAndKeepsThePane() async throws {
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.onFindOnline()
        ) { fake in
            fake.cancelIdentificationFailure.change { $0 = Self.refusal }
        } _: { run in
            try await run.withKeyFocus {
                try await Self.showQueued(in: run)
                let cancel = try run.control("Cancel")

                let over = try await run.overBudget(
                    .importPane(.refuseCancelIdentification),
                    settling: "the refusal to show",
                    until: { run.window.attachedSheet != nil }
                ) {
                    try HostedInput.click(cancel, in: run.window)
                }
                #expect(
                    run.calls(Self.cancelCall) == [ImportPaneFixture.encodedKey]
                )
                try await run.closeAlert(saying: Self.cause)
                #expect(try run.element(named: "Back", as: .button) != nil)
                #expect(try run.element(named: "Cancel", as: .button) != nil)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A refused Retry of the identification says why and stays")
    func aFailedRetryOfTheIdentificationIsTold() async throws {
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.onFindOnline()
        ) { fake in
            fake.rerunIdentifyFailure.change { $0 = Self.refusal }
        } _: { run in
            try await run.withKeyFocus {
                try await Self.showFailedIdentification(in: run)
                let retry = try run.control("Retry")

                try HostedInput.click(retry, in: run.window)
                try await run.settled("the refusal to show") {
                    run.window.attachedSheet != nil
                }

                #expect(
                    run.calls(Self.rerunCall) == [ImportPaneFixture.encodedKey]
                )
                try await run.closeAlert(saying: Self.cause)
                #expect(try run.element(named: "Retry", as: .button) != nil)
            }
        }
    }

    @Test("A refused None of these says why and keeps Find online")
    func aFailedKeepMyInfoIsToldAndKeepsThePane() async throws {
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.waiting()
        ) { fake in
            fake.candidates.write.change {
                $0 = { _, _ in throw Self.refusal }
            }
        } _: { run in
            try await run.withKeyFocus {
                try await Self.showMatches(in: run)
                let keep = try run.control("None of these")

                let over = try await run.overBudget(
                    .importPane(.refuseKeepOwnDraft),
                    settling: "the refusal to show",
                    until: { run.window.attachedSheet != nil }
                ) {
                    try HostedInput.click(keep, in: run.window)
                }
                #expect(
                    run.calls(Self.keepCall) == [ImportPaneFixture.encodedKey]
                )
                try await run.closeAlert(saying: Self.cause)
                #expect(try run.element(named: "Back", as: .button) != nil)
                #expect(
                    try run.element(named: "None of these", as: .button) != nil
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test(
        "A change of the audio cancels the answer core has not given",
        arguments: [
            (button: "None of these", call: keepCall),
            (button: "Not sure", call: linkCall),
        ],
        [false, true]
    )
    func aChangeOfTheAudioCancelsThePendingAnswer(
        answer: (button: String, call: String),
        refusing: Bool
    ) async throws {
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.waiting()
        ) { fake in
            fake.candidates.write.change {
                $0 = { _, candidate in
                    if refusing { throw Self.refusal }
                    return candidate
                }
            }
        } _: { run in
            try await run.withKeyFocus {
                try await Self.showMatches(in: run, offersSharedAlbum: true)
                run.app.line.hold(call: answer.call)
                try HostedInput.click(
                    try run.control(answer.button),
                    in: run.window
                )
                try await run.settled("the answer to be sent") {
                    run.calls(answer.call).count == 1
                }

                let over = try await run.overBudget(
                    .importPane(.changeAudioOverPendingAnswer)
                ) {
                    try ImportPaneFixture.changeTheAudio(in: run)
                    try await run.settled()
                    #expect(run.app.line.handOnHeld(call: answer.call))
                }

                #expect(run.window.attachedSheet == nil)
                #expect(try run.element(named: "Back", as: .button) != nil)
                #expect(
                    try run.element(named: "Album title", as: .textField) == nil
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A failed read of the matches takes the place of what follows them")
    func aFailedReadOfTheMatchesTakesThePlaceOfWhatFollowsThem() async throws {
        let line = try #require(DisplayError(Self.refusal)?.line)
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.waiting()
        ) { _ in
        } _: { run in
            try await run.withKeyFocus {
                try await Self.showMatches(in: run, offersSharedAlbum: true)
                try #require(
                    try run.element(named: "Not sure", as: .button) != nil
                )
                try #require(
                    try run.element(named: "None of these", as: .button) != nil
                )

                run.app.handle.fakeImport.candidateSearch.failMatches(
                    of: ImportPaneFixture.key,
                    Self.refusal
                )
                try await run.settled("the failed read to show") {
                    try run.lists(line)
                }

                #expect(try !run.lists(Self.firstPressing))
                #expect(try run.element(named: "Not sure", as: .button) == nil)
                #expect(
                    try run.element(named: "None of these", as: .button) == nil
                )
            }
        }
    }

    @Test("Cancel takes the folder off the queue and shows the draft")
    func cancelTakesTheFolderOffTheQueueAndShowsTheDraft() async throws {
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.onFindOnline()
        ) { _ in
        } _: { run in
            try await run.withKeyFocus {
                try await Self.showQueued(in: run)
                let cancel = try run.control("Cancel")

                let over = try await run.overBudget(
                    .importPane(.cancelIdentification),
                    settling: "the draft to show",
                    until: {
                        try run.calls(Self.cancelCall).count == 1
                            && run.element(named: "Back", as: .button) == nil
                    }
                ) {
                    try HostedInput.click(cancel, in: run.window)
                }
                #expect(
                    run.calls(Self.cancelCall) == [ImportPaneFixture.encodedKey]
                )
                try Self.expectDraft(in: run)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("None of these keeps the folder's own draft and shows it")
    func keepMyInfoKeepsTheDraftAndShowsIt() async throws {
        try await Self.checkAnswersWithTheDraft(
            "None of these",
            call: Self.keepCall,
            budget: .keepOwnDraft
        )
    }

    @Test("Not sure links the shared album and shows the draft")
    func notSureLinksTheSharedAlbumAndShowsTheDraft() async throws {
        try await Self.checkAnswersWithTheDraft(
            "Not sure",
            call: Self.linkCall,
            budget: .linkSharedAlbum
        )
    }

    @Test("A refusal of an older pick shows no failure")
    func aLateRefusalOfAnOlderPickShowsNoFailure() async throws {
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.onFindOnline()
        ) { fake in
            Self.answerPicks(on: fake, refusing: ["rel-123"])
        } _: { run in
            try await run.withKeyFocus {
                try await Self.showMatches(in: run)
                try ImportPaneFixture.pick(Self.firstPressing, in: run)
                try await run.settled("the row to say the pick failed") {
                    try run.element(named: "Retry", as: .button) != nil
                }
                run.app.line.hold(call: Self.selectCall)
                try run.press("Retry")
                try await run.settled("the retry to be sent") {
                    run.calls(Self.selectCall).count == 2
                }

                let over = try await run.overBudget(
                    .importPane(.pickOverPendingRetry),
                    settling: "the other row to be read",
                    until: {
                        try run.element(named: "Retry", as: .button) == nil
                    }
                ) {
                    try ImportPaneFixture.pick(Self.secondPressing, in: run)
                }
                #expect(run.app.line.handOnHeld(call: Self.selectCall))
                try await run.settled("the newer pick to be sent") {
                    run.calls(Self.selectCall).count == 3
                }

                #expect(run.window.attachedSheet == nil)
                #expect(try run.element(named: "Retry", as: .button) == nil)
                #expect(try run.element(named: "Details", as: .button) == nil)
                #expect(run.app.line.handOnHeld(call: Self.selectCall))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}
