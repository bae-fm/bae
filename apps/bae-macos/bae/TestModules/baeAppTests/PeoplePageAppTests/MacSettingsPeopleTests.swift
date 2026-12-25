import AppKit
import ApplicationServices
import BaeKit
import BaeKitServices
import FakeCore
import Testing

@testable import MacServices
@testable import SettingsWindow
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeSettingsTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// People and devices when a read of the people fails, and once the person
/// whose page is open has left the library, as when another device removed
/// them.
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

    @Test("A failed read of the people still shows on the reopened page")
    func aFailedReadOfThePeopleShowsOnTheReopenedPage() async throws {
        try await PeoplePageWindow.openLibrary(
            peopleFailure: PeoplePageWindow.readFailure
        ) { settings in
            settings.navigation.selectedPage = .about
            try await settings.settled()
            settings.navigation.selectedPage = .library
            try await settings.settled()
            let row = try #require(
                try settings.screen.element(
                    startingWith: "People and devices",
                    as: .button
                )
            )
            try settings.click(row)
            try await settings.settled("Retry to show") {
                try settings.nodes().contains { $0.controlName == "Retry" }
            }
            #expect(
                try !settings.nodes().contains { $0.textWords == "People" }
            )

            settings.app.handle.fakeSettings.peopleReadError.change {
                $0 = nil
            }
            let retry = try settings.control("Retry", role: kAXButtonRole)
            try await settings.interact(.peoplePage(.retryPeopleRead)) {
                try settings.click(retry)
                try await settings.settled("the people to show") {
                    try settings.nodes().contains { $0.textWords == "People" }
                }
            } check: {
                try settings.expectLabel(containing: "Ben")
                #expect(
                    try !settings.nodes().contains { $0.controlName == "Retry" }
                )
            }
        }
    }

    /// Your devices is reached from the people, so a read that fails before
    /// it has read anyone leaves the page only when the app hosts it alone.
    @Test("A failed read shows Retry in place of the devices and Add device…")
    func aFailedReadShowsInPlaceOfTheDevices() async throws {
        let failPeople: (FakeApp) -> Void = { app in
            app.handle.fakeSettings.failPeople(PeoplePageWindow.readFailure)
        }
        try await FakeApp.with(albums: [], prepare: failPeople) { app in
            try await HostedComponent.hosting(
                app.service.installEnvironment(
                    MacSettingsPeople(path: .constant([]), subpage: .devices)
                ),
                size: Self.size,
                answers: app.line
            ) { hosted in
                @MainActor
                func names() throws -> [String] {
                    try AccessibilityTree.read(
                        of: hosted.window,
                        subject: "Your devices"
                    )
                    .nodes
                    .compactMap(\.controlName)
                }
                try await hosted.settle("Retry to show") {
                    try names().contains("Retry")
                }
                #expect(try !names().contains("Add device…"))
            }
        }
    }
}
