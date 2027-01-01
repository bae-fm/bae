import BaeKit
import FakeCore
import Foundation

/// The people, devices and invite the People and devices flows run on: this
/// iPhone's person, an admin with two devices and one removed device, and
/// another member.
enum PeopleFlowFixture {
    static let ownName = "Lena Torvell"
    static let otherName = "Ines Marlow"
    static let otherDevice = "Study laptop"
    static let address = "sam@example.com"

    static func view(avatarVersion: String? = nil) -> BridgeMembersView {
        BridgeMembersView(
            own: own(avatarVersion: avatarVersion),
            others: [other],
            members: 2,
            devices: 3
        )
    }

    private static func own(avatarVersion: String?) -> BridgeLibraryMember {
        BridgeLibraryMember(
            profile: BridgeProfile(
                id: "member-1",
                name: ownName,
                initials: "LT",
                historySharing: .household,
                avatarVersion: avatarVersion
            ),
            membership: BridgeMember(
                id: "member-1",
                role: .admin,
                access: nil,
                isSelf: true,
                canRemove: false,
                keepingComputer: nil,
                roleChange: nil,
                activeDevices: [
                    BridgeActiveDevice(
                        id: 1,
                        name: "iPhone",
                        isSelf: true,
                        keepsLibrary: false,
                        canRemove: false
                    ),
                    BridgeActiveDevice(
                        id: 2,
                        name: otherDevice,
                        isSelf: false,
                        keepsLibrary: false,
                        canRemove: true
                    ),
                ],
                formerDevices: [
                    BridgeFormerDevice(id: 3, name: "Old tablet", state: .removed)
                ],
                activeDeviceCount: 2,
                formerDeviceCount: 1
            )
        )
    }

    private static var other: BridgeLibraryMember {
        BridgeLibraryMember(
            profile: BridgeProfile(
                id: "member-2",
                name: otherName,
                initials: "IM",
                historySharing: .household,
                avatarVersion: nil
            ),
            membership: BridgeMember(
                id: "member-2",
                role: .member,
                access: nil,
                isSelf: false,
                canRemove: true,
                keepingComputer: nil,
                roleChange: BridgeMemberRoleChange(role: .admin, enabled: true),
                activeDevices: [
                    BridgeActiveDevice(
                        id: 4,
                        name: "Kitchen phone",
                        isSelf: false,
                        keepsLibrary: false,
                        canRemove: false
                    )
                ],
                formerDevices: [],
                activeDeviceCount: 1,
                formerDeviceCount: 0
            )
        )
    }

    /// The open invite: its code shows, unless sync holds it (`held`).
    static func invite(
        progress: BridgeInviteProgress = .waiting,
        held: BridgePendingWait? = nil
    ) -> BridgeInvite {
        BridgeInvite(
            id: "invite-1",
            member: "member-3",
            label: address,
            labelInitials: "S",
            role: .member,
            madeAt: Date(timeIntervalSince1970: 0),
            endsAt: Date(timeIntervalSince1970: 604_800),
            access: .providerAccount(email: address),
            shown: held == nil ? .code(code: "INVI-TE0001", progress: progress) : .granting,
            held: held
        )
    }

    static let refused = BridgeRefusedInvite(
        operation: 7,
        address: address,
        addressInitials: "S",
        refusal: .invalidAddress,
        reasonKey: "core.invite.refused.invalid_address"
    )

    /// The invite once its person's request waits for a decision.
    static func requestingInvite() -> BridgeInvite {
        invite(
            progress: .deciding(
                request: FakeJoinRequest(
                    BridgeJoinRequestInfo(
                        invite: "invite-1",
                        member: "member-3",
                        deviceName: "Sam's phone",
                        name: "Sam Ashgrove",
                        confirmation: "041 778"
                    )
                )
            )
        )
    }
}
