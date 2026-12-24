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
/// invites and admin changes are read while this is the top screen
/// (`readsPeople(while:)`).
public struct IosSettingsPeople: View {
    @CountsBody(IosSettingsPeople.self)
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
    /// The code of the invite whose sheet shows.
    @State
    private var inviteCode = ShownInviteCode()
    /// The invite whose cancelling the alert asks about.
    @State
    private var cancelling: BridgeInvite?

    public init(back: Text, inviting: Bool) {
        self.back = back
        _sheet = State(initialValue: inviting ? .invite : nil)
    }

    public var body: some View {
        IosScreen(Text("People and devices"), back: back) {
            iosSectionScroll {
                MembershipFailure()
                AdminChangesList(place: .members)
                // A binding, not closures, so the sections don't run again
                // each time the screen does.
                YouSection(sheet: $sheet)
                PeopleSection(sheet: $sheet)
            }
        }
        .overlay {
            JoinRequestAlertContainer()
            if let invite = cancelling {
                // A binding SwiftUI can compare, so the alert does not run
                // again with nothing new to show.
                CancelInviteAlert(invite: invite, isPresented: $cancelling.isAsked) {
                    messages.perform("cancel an invite") {
                        try await sync.cancelInvite(invite.id)
                    }
                }
            }
        }
        .environmentSheet(item: $sheet) { sheet in
            switch sheet {
            case .name(let current):
                IosSettingsYourName(current: current)
            case .invite:
                IosSettingsInvite { self.sheet = .invitation($0) }
            case .invitation(let id):
                IosSettingsInviteCode(inviteId: id, shownCode: inviteCode) {
                    invite in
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

extension Optional where Wrapped == BridgeInvite {
    /// Whether the alert asks about an invite; false forgets it.
    fileprivate var isAsked: Bool {
        get { self != nil }
        set { if !newValue { self = nil } }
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

/// This person's picture, name, role, listening history and devices, once
/// the people are read.
private struct YouSection: View {
    @CountsBody(YouSection.self)
    private var countsBody

    @Binding
    var sheet: PeopleSheet?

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
                        press: .opens { sheet = .name(profile.name) }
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

    @Binding
    var sheet: PeopleSheet?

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
                            sheet = .invitation(invite.id)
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
                        press: .runs { sheet = .invite }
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
