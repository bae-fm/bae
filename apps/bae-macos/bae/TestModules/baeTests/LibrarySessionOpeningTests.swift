import BaeKit
import BaeKitServices
import FakeCore
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeTestSupport

/// The open of a library that succeeds, which makes the Mac's `AppService`.
@MainActor
@Suite("LibrarySessionOpening")
struct LibrarySessionOpeningTests {
    private typealias Opener = LibrarySessionOpener<
        FakeAppHandle, bae.AppService
    >

    @Test(
        "an open that succeeds gives the service the opener made and closes nothing"
    )
    func librarySessionOpensWithTheServiceItMakes() async throws {
        let handle = FakeAppHandle()
        let opened = CallLog<String>()
        var made: [bae.AppService] = []
        let opener = Opener(
            makeHandle: { libraryId, _ in
                opened.record(libraryId)
                return handle
            },
            makeService: { handle, _, _ in
                let service = makeAppService(handle: handle)
                made.append(service)
                return service
            }
        )

        let outcomes = CallLog<Opener.Outcome>()
        opener.open(
            libraryId: "library-1",
            progress: FakeBridgeHost().openProgress()
        ) { outcomes.record($0) }
        // The open reads whether uploads are paused, the saving, the recorded
        // storage and the configuration, one after another.
        for _ in 0..<4 {
            try await Wait.until { handle.line.owed == 1 }
            #expect(handle.line.handOnNext())
        }
        try await Wait.until { !outcomes.all.isEmpty }

        let outcome = outcomes.all.first
        guard case .opened(let service) = outcome else {
            Issue.record(
                "the open should succeed, got \(String(describing: outcome))"
            )
            return
        }
        #expect(made.count == 1)
        #expect(service === made.first)
        #expect(opened.all == ["library-1"])
        #expect(
            !handle.line.calls.all.contains { $0.name == "closeLibrary" }
        )
    }
}
