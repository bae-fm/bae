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

/// What Find online says while MusicBrainz turns everyone away. Spec §3.5.
extension FindOnlineCommandTests {
    @Test("A busy MusicBrainz shows while it keeps the run waiting")
    func aBusyMusicBrainzShowsWhileItKeepsTheRunWaiting() async throws {
        let line = "MusicBrainz is busy. Waiting…"
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.onFindOnline()
        ) { _ in
        } _: { run in
            try await run.withKeyFocus {
                try await run.settled("Find online to open") {
                    run.calls("import.subscribeCandidateRuntime").count == 1
                }
                Self.oweRunning(musicbrainzBusy: false, in: run)
                try await run.settled("the running lookups to show")

                let shown = try await run.overBudget(
                    .importPane(.showMusicBrainzBusy),
                    settling: "the busy line to show",
                    until: { try run.lists(line) }
                ) {
                    Self.oweRunning(musicbrainzBusy: true, in: run)
                }
                #expect(try run.texts().filter { $0.text == line }.count == 1)

                let gone = try await run.overBudget(
                    .importPane(.hideMusicBrainzBusy),
                    settling: "the busy line to go",
                    until: { try !run.lists(line) }
                ) {
                    Self.oweRunning(musicbrainzBusy: false, in: run)
                }
                let over = shown + gone
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A pick says MusicBrainz is busy while its read waits")
    func aPickSaysMusicBrainzIsBusy() async throws {
        let busy = "MusicBrainz is busy. Waiting…"
        let reading = "Reading the release from MusicBrainz…"
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.onFindOnline()
        ) { fake in
            Self.answerPicks(on: fake)
        } _: { run in
            try await run.withKeyFocus {
                try await Self.showMatches(in: run)
                run.app.line.hold(call: Self.selectCall)
                try ImportPaneFixture.pick(Self.firstPressing, in: run)
                try await run.settled("the pick to be sent") {
                    run.calls(Self.selectCall).count == 1
                }

                let over = try await run.overBudget(
                    .importPane(.showPickStep),
                    settling: "the busy line to show",
                    until: { try run.lists(busy) }
                ) {
                    run.app.handle.fakeImport.owe(applyStep: .musicBrainzBusy)
                }
                #expect(try run.texts().filter { $0.text == busy }.count == 1)

                run.app.handle.fakeImport.owe(
                    applyStep: .readingRelease(catalog: .musicBrainz)
                )
                try await run.settled("the read to be named again") {
                    try run.lists(reading) && !run.lists(busy)
                }
                #expect(run.app.line.handOnHeld(call: Self.selectCall))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A busy MusicBrainz shows over a typed search still out")
    func aBusyMusicBrainzShowsOverATypedSearchStillOut() async throws {
        let line = "MusicBrainz is busy. Waiting…"
        let searching = "Searching MusicBrainz…"
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.onFindOnline()
        ) { fake in
            Self.leaveSearchOut(on: fake)
        } _: { run in
            try await run.withKeyFocus {
                try await ImportPaneFixture.listReleases(in: run)
                try await run.settled("the search to show it is out") {
                    try run.lists(searching)
                }

                let over = try await run.overBudget(
                    .importPane(.showMusicBrainzBusyOverSearch),
                    settling: "the busy line to show",
                    until: { try run.lists(line) }
                ) {
                    Self.oweBusyWithNoRun(in: run)
                }
                #expect(try run.texts().filter { $0.text == line }.count == 1)
                #expect(try run.lists(searching))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// Has core say the folder's run is looking up, with MusicBrainz keeping
    /// it waiting or not.
    static func oweRunning(musicbrainzBusy: Bool, in run: HarnessWindow) {
        run.app.handle.fakeImport.candidateSearch.owe(
            runtime: BridgeCandidateRuntimeSnapshot(
                identifyState: .state(
                    state: .triangulating(
                        run: PreviewData.identifyRunInFlight,
                        narrowedOutCount: 0
                    )
                ),
                hasGroups: false,
                musicbrainzBusy: musicbrainzBusy
            ),
            of: ImportPaneFixture.key
        )
    }

    /// Has the fake's typed search stay out: MusicBrainz has not answered it.
    static func leaveSearchOut(on fake: FakeImport) {
        fake.candidateSearch.answer.change {
            $0 = { query in
                FakeCandidateSearch.Answer(
                    head: BridgeTypedSearchHead(
                        query: query,
                        unusableBarcode: nil,
                        status: .searching
                    ),
                    sources: [
                        BridgeSourceSearchEntry(
                            source: .musicBrainz,
                            state: .searching
                        )
                    ],
                    groups: []
                )
            }
        }
    }

    /// Has core say that MusicBrainz keeps the folder waiting while no
    /// identification run is out.
    static func oweBusyWithNoRun(in run: HarnessWindow) {
        run.app.handle.fakeImport.candidateSearch.owe(
            runtime: BridgeCandidateRuntimeSnapshot(
                identifyState: .state(state: .idle),
                hasGroups: false,
                musicbrainzBusy: true
            ),
            of: ImportPaneFixture.key
        )
    }
}
