import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import IosSettings
import SwiftUI

/// People and devices: You (the person's picture, name, role, listening
/// history and devices) and People (each other person, this device's open
/// invites and the invites a refusal ended, then Invite for an admin), with
/// the admin changes this iPhone asked for above them. A person's row opens
/// their page for an admin and nothing for a member. The first waiting join
/// request opens an alert, and Invite opens the Invite a person sheet. The
/// reads run while any screen of People and devices is open
/// (`readsPeople(while:)`).
public struct PeopleScreen: View {
    @CountsBody(PeopleScreen.self)
    private var countsBody

    let back: Text

    @Environment(MembershipStore.self)
    private var membership
    @Environment(Sync.self)
    private var sync
    @Environment(SessionMessages.self)
    private var messages

    @State
    private var sheet: PeopleSheet?
    /// The invite whose cancelling the alert asks about.
    @State
    private var cancelling: BridgeInvite?

    public init(back: Text, inviting: Bool) {
        self.back = back
        _sheet = State(initialValue: inviting ? .invite : nil)
    }

    public var body: some View {
        IosScreen(Text("People and devices"), back: back) {
            ScrollView {
                MembershipFailure()
                AdminChangesList(place: .members)
                YouSection { sheet = .name($0) }
                PeopleSection { invite in
                    sheet = .invitation(invite.id)
                } onInvite: {
                    sheet = .invite
                }
            }
        }
        .overlay {
            JoinRequestAlertContainer()
            if let invite = cancelling {
                CancelInviteAlert(
                    invite: invite,
                    isPresented: Binding(get: { true }, set: { _ in cancelling = nil })
                ) {
                    messages.perform("cancel an invite") {
                        try await sync.cancelInvite(invite.id)
                    }
                }
            }
        }
        .environmentSheet(item: $sheet) { sheet in
            switch sheet {
            case .name(let current):
                YourNameSheet(current: current)
            case .invite:
                InvitePersonSheet { self.sheet = .invitation($0) }
            case .invitation(let id):
                InvitationSheet(inviteId: id) { invite in
                    cancelling = invite
                    self.sheet = nil
                }
            }
        }
        .onAppear { membership.showWaitingRequest(closed: []) }
        .onDisappear { membership.hideWaitingRequest() }
        .countsLayout(countsBody)
    }
}

/// The sheet that shows over People and devices.
private enum PeopleSheet: Identifiable {
    /// Your name, over the name as it stands.
    case name(String)
    /// Invite a person.
    case invite
    /// An open invite, by its id.
    case invitation(String)

    var id: String {
        switch self {
        case .name: "name"
        case .invite: "invite"
        case .invitation(let id): "invitation-\(id)"
        }
    }
}

/// Why the last membership read failed: in place of the lists, with Retry,
/// while no people have been read, and otherwise a notice above the lists.
struct MembershipFailure: View {
    @CountsBody(MembershipFailure.self)
    private var countsBody

    @Environment(MembershipStore.self)
    private var membership
    @Environment(SessionMessages.self)
    private var messages

    var body: some View {
        Group {
            if membership.people == nil, let error = membership.error {
                SettingsReadFailure(error: error, retry: membership.retry)
            }
            else if let error = membership.error {
                IosNotice(
                    Text(verbatim: error.line),
                    tone: .danger,
                    secondary: IosNoticeButton(label: Text("Details")) {
                        messages.show(error)
                    }
                )
                .padding(.horizontal, ThemeSpace.edge)
                .padding(.top, ThemeSpace.related)
            }
        }
        .countsLayout(countsBody)
    }
}

/// This person's picture, name, role, listening history and devices, once
/// the people are read.
private struct YouSection: View {
    @CountsBody(YouSection.self)
    private var countsBody

    let onRename: (String) -> Void

    @Environment(MembershipStore.self)
    private var membership
    @Environment(\.openLibraryRoute)
    private var open

    var body: some View {
        Group {
            if let people = membership.people {
                section(people)
            }
        }
        .countsLayout(countsBody)
    }

    private func section(_ people: BridgeMembersView) -> some View {
        let own = people.own
        let profile = own?.profile
        return IosSection(Text("You")) {
            IosList {
                if let profile {
                    PictureRows(profile: profile)
                    IosRow(
                        Text("Name"),
                        value: Text(verbatim: profile.name),
                        press: .opens { onRename(profile.name) }
                    )
                }
                if let own {
                    IosRow(Text("Role"), value: Text(verbatim: own.membership.role.label))
                }
                if let profile {
                    IosRow(
                        Text("Listening history"),
                        value: profile.historySharing.words,
                        press: .opens { open(.listeningHistory) }
                    )
                }
                if let own {
                    IosRow(
                        Text("Devices"),
                        value: Text("\(Int(own.membership.activeDeviceCount)) devices"),
                        press: .opens { open(.devices(adding: false)) }
                    )
                }
            }
        }
    }
}

/// The other people, then this device's invites in the order made, and for
/// an admin Invite, once the people are read.
private struct PeopleSection: View {
    @CountsBody(PeopleSection.self)
    private var countsBody

    let onOpenInvite: (BridgeInvite) -> Void
    let onInvite: () -> Void

    @Environment(MembershipStore.self)
    private var membership
    @Environment(\.openLibraryRoute)
    private var open

    var body: some View {
        Group {
            if let people = membership.people {
                section(people)
            }
        }
        .countsLayout(countsBody)
    }

    private func section(_ people: BridgeMembersView) -> some View {
        IosSection(Text("People")) {
            IosList {
                ForEach(people.others, id: \.membership.id) { person in
                    personRow(person)
                }
                ForEach(membership.inviteEntries, id: \.rowId) { entry in
                    switch entry {
                    case .open(let invite):
                        InviteRow(invite: invite) {
                            onOpenInvite(invite)
                        }
                    case .refused(let refused):
                        RefusedInviteRow(refused: refused)
                    }
                }
                if membership.selfIsAdmin {
                    IosRow(
                        Text("Invite"),
                        look: .action,
                        lead: .symbol("plus"),
                        press: .runs(onInvite)
                    )
                }
            }
        }
    }

    private func personRow(_ person: BridgeLibraryMember) -> some View {
        let member = person.membership
        let profile = person.profile
        return IosRow(
            profile.map { Text(verbatim: $0.name) } ?? Text("No name yet"),
            subtitle: Text(
                verbatim: FactList.joined([
                    member.role.label,
                    String(localized: "\(Int(member.activeDeviceCount)) devices"),
                ])
            ),
            lead: .avatar(
                initials: profile?.initials ?? "",
                picture: profile?.avatarVersion.map { (profile?.id ?? "", $0) }
            ),
            press: membership.selfIsAdmin
                ? .opens { open(.person(id: member.id)) } : nil
        )
    }
}

extension BridgeHistorySharing {
    /// Who sees what the person plays.
    var words: Text {
        switch self {
        case .off: Text("Off")
        case .private: Text("Only me")
        case .household: Text("Everyone")
        }
    }
}
