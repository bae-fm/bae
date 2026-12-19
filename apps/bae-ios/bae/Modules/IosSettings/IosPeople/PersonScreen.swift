import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import IosSettings
import SwiftUI

/// A person's page, titled with their name: the role changes this iPhone
/// asked for, their role, which an admin changes, removing them from the
/// library, which asks first, the id of their S3 access key, and their
/// devices with the removed ones in a closed list. The page closes once the
/// person has left the library.
public struct PersonScreen: View {
    @CountsBody(PersonScreen.self)
    private var countsBody

    let memberId: String
    let back: Text

    @Environment(MembershipStore.self)
    private var membership

    @State
    private var isRemoving = false
    @State
    private var removal = DeviceRemoval()

    public init(
        memberId: String,
        back: Text
    ) {
        self.memberId = memberId
        self.back = back
    }

    /// The person as the read last answered for this page's member.
    private var read: Shown<String, BridgeLibraryMember?>? {
        membership.person.shown.flatMap { $0.key == memberId ? $0 : nil }
    }

    private var person: BridgeLibraryMember? { read?.value }

    public var body: some View {
        IosScreen(title, back: back) {
            iosSectionScroll {
                MembershipFailure()
                if let person {
                    PersonPage(person: person, removal: removal) { isRemoving = true }
                }
            }
        }
        .overlay {
            DeviceRemovalAlerts(removal: removal)
            if isRemoving, let person {
                RemovePersonAlert(person: person, isPresented: $isRemoving)
            }
        }
        // A person who left the library has no page.
        .modifier(PageLeaves(left: read != nil && person == nil))
        .countsLayout(countsBody)
    }

    /// The person's name; none before the read answers.
    private var title: Text? {
        person.map { $0.profile.map { Text(verbatim: $0.name) } ?? Text("No name yet") }
    }
}

/// Closes the person's page once they have left. It reads the dismiss
/// action, which a push changes, so the page does not run again for it.
private struct PageLeaves: ViewModifier {
    @CountsBody(PageLeaves.self)
    private var countsBody

    let left: Bool

    @Environment(\.dismiss)
    private var dismiss

    func body(content: Content) -> some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        return content.onChange(of: left) { _, left in
            if left { dismiss() }
        }
    }
}

private struct PersonPage: View {
    @CountsBody(PersonPage.self)
    private var countsBody

    let person: BridgeLibraryMember
    let removal: DeviceRemoval
    let onRemove: () -> Void

    @Environment(Sync.self)
    private var sync
    @Environment(SessionMessages.self)
    private var messages

    private var member: BridgeMember { person.membership }

    var body: some View {
        Group {
            AdminChangesList(place: .member(member: member.id))
            IosSection(note: member.access?.keyLine.map { Text(verbatim: $0) }) {
                IosList {
                    IosRow(Text("Role"), value: Text(verbatim: member.role.label)) {
                        if let change = member.roleChange {
                            roleButton(change)
                        }
                    }
                    if member.canRemove {
                        IosRow(
                            Text("Remove from library"),
                            look: .destructive,
                            press: .runs(onRemove)
                        )
                    }
                }
            }
            IosSection(Text("Devices")) {
                IosList {
                    DeviceRows(member: member, removal: removal)
                }
            }
            FormerDevices(member: member)
        }
        .countsLayout(countsBody)
    }

    /// Makes an admin a member, or a member an admin.
    private func roleButton(_ change: BridgeMemberRoleChange) -> some View {
        IosButton(
            Text(verbatim: change.role.changeLabel),
            kind: .plain,
            off: !change.enabled
        ) {
            messages.perform("set member role") {
                try await sync.setMemberRole(member.id, change.role)
            }
        }
    }
}
