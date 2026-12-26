import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import ReleaseEditing
import Testing

/// A page of another list's rows.
private final class OtherPage: ListPageSubscription, @unchecked Sendable {
    init() {
        super.init(noHandle: ListPageSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("made by init()")
    }

    override func next() async throws -> BridgeListRows {
        .history(rows: [])
    }
}

private final class OtherPageHandle: AppHandle, @unchecked Sendable {
    init() {
        super.init(noHandle: AppHandle.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("made by init()")
    }

    override func subscribeListPage(
        list: BridgePagedList,
        offset: UInt64,
        limit: UInt64
    ) -> ListPageSubscription {
        OtherPage()
    }
}

@MainActor
@Suite("The album search")
struct AlbumSearchBugTests {
    @Test("Another list's rows fail the search as a reported bug")
    func otherRows() async throws {
        let bugs = RecordingBugReporter()
        let editor = ReleaseEditor(
            handle: OtherPageHandle(),
            unanswered: nil,
            bugReporter: BugReports(bugs)
        )
        let search = editor.albumSearch("")

        await #expect {
            _ = try await search.next()
        } throws: { error in
            (error as? BridgeError)?.isBug == true
        }
        #expect(bugs.operations == ["Read the album search"])
    }
}
