import AppKit
import BaeKit
import BaeKitServices
import Testing

@testable import SettingsWindow
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// People and devices once the person whose page is open has left the
/// library, as when another device removed them.
@MainActor
@Suite("People and devices")
struct MacSettingsPeopleTests {
    private static let size = NSSize(width: 520, height: 500)

    @Test("the first page shows its changes once the open person has left")
    func firstPageShowsItsChanges() async throws {
        // The store reads no person for an id that no person has.
        let removed = "4a1f2c3d-0000-4000-8000-000000000002"
        let change = BridgeAdminChange(
            operation: 1,
            change: .removeMember(member: removed, memberName: "Ben"),
            state: .waiting
        )
        let store = MembershipStore.stub(
            people: BridgeMembersView(
                own: nil,
                others: [],
                members: 0,
                devices: 0
            ),
            selfIsAdmin: true,
            adminChanges: [.members: [change]]
        )
        let page = MacSettingsPeople(
            path: .constant([]),
            subpage: .person(memberId: removed)
        )
        .environment(store)
        try await HostedInApp.hosting(page, size: Self.size) { window, host in
            try await Wait.untilLaidOut(host) {
                try AccessibilityTree.read(
                    of: window,
                    subject: "People and devices"
                )
                .nodes
                .contains { $0.textWords == change.asked }
            }
        }
    }
}
