import BaeKit
import FakeCore

@testable import IosLibrary

extension HostedTestCase {
    /// The merge finder over the `candidates` its field finds, once it lists
    /// them.
    @MainActor
    func mergeFinder(
        over candidates: [BridgeMergeCandidate]
    ) async throws -> (FakeLibrary, HostedScreen) {
        let library = FakeLibrary(
            handle: FakeAppHandle(
                albumRows: [],
                people: FakePeopleState(persons: [], mergeCandidates: candidates)
            )
        )
        let screen = try await HostedScreen.fakeSheet(
            PersonMergeSheet(personId: "kept", name: "Kept"),
            in: library,
            for: self
        )
        try await screen.untilSettled("the merge finder to list its people") {
            screen.find(.button(containing: "Person 000")) != nil
        }
        return (library, screen)
    }
}
