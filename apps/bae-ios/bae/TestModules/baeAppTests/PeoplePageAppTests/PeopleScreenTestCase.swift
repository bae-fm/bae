import BaeKit
import FakeCore
import IosServices
import XCTest

@testable import baeAppTestSupport

@MainActor
struct PeopleScreenRun {
    let library: FakeLibrary
    let screen: HostedScreen

    var settings: FakeSettings { library.handle.fakeSettings }
    var calls: [RecordedCall] { library.line.calls.all }
}

/// Opens the screens of People and devices over the fixture's people.
class PeopleScreenTestCase: HostedTestCase {
    private typealias Fixture = PeopleFlowFixture

    @MainActor
    /// The library over the fixture's people, with `route`'s screen pushed
    /// over it when given, once it shows `query`. The library is kept in
    /// `storage`.
    func open(
        _ route: LibraryRoute?,
        showing query: HostedQuery,
        view: BridgeMembersView = Fixture.view(),
        storage: BridgeRecordedStorage = .fakeS3()
    ) async throws -> PeopleScreenRun {
        let library = FakeLibrary(people: view, recordedStorage: storage)
        let screen = try await HostedScreen.fakeLibrary(
            library,
            opening: route,
            showing: query,
            for: self
        )
        return PeopleScreenRun(library: library, screen: screen)
    }

    @MainActor
    func openPeople() async throws -> PeopleScreenRun {
        try await open(.people(inviting: false), showing: .button(starting: Fixture.otherName))
    }
}
