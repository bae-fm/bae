import Foundation

@testable import BaeKit

/// What the People and devices boards show: Ana, an admin with an iPhone
/// and a laptop, and Ben, who has a tablet and a picture; and the invites
/// the boards list.
enum BoardPeople {
    static let benId = "member-ben"

    /// Ana with a picture when `picture`, who lets `sharing` see her plays,
    /// and whose removed devices show only when `removedDevices`, as the
    /// boards draw them on Your devices alone.
    static func ana(
        picture: Bool = false,
        name: String = "Ana",
        sharing: BridgeHistorySharing = .private,
        removedDevices: Bool = false
    ) -> BridgeLibraryMember {
        BridgeLibraryMember(
            profile: BridgeProfile(
                id: "Ana",
                name: name,
                initials: String(name.prefix(1)),
                historySharing: sharing,
                avatarVersion: picture ? "1" : nil
            ),
            membership: BridgeMember(
                id: "member-ana",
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
                        name: "Laptop",
                        isSelf: false,
                        keepsLibrary: false,
                        canRemove: true
                    ),
                ],
                formerDevices: removedDevices
                    ? [
                        BridgeFormerDevice(id: 3, name: "Tablet", state: .removed),
                        BridgeFormerDevice(id: 4, name: "Old laptop", state: .replaced),
                    ] : [],
                activeDeviceCount: 2,
                formerDeviceCount: removedDevices ? 2 : 0
            )
        )
    }

    /// Ben, a member unless `role` says otherwise, with a tablet and a
    /// picture, holding an S3 key when `keyId` names it.
    static func ben(
        role: BridgeMemberRole = .member,
        roleChange: BridgeMemberRoleChange = BridgeMemberRoleChange(role: .admin, enabled: true),
        keyId: String? = nil
    ) -> BridgeLibraryMember {
        BridgeLibraryMember(
            profile: BridgeProfile(
                id: "Ben",
                name: "Ben",
                initials: "B",
                historySharing: .private,
                avatarVersion: "1"
            ),
            membership: BridgeMember(
                id: benId,
                role: role,
                access: keyId.map { .s3AccessKey(accessKeyId: $0) },
                isSelf: false,
                canRemove: true,
                keepingComputer: nil,
                roleChange: roleChange,
                activeDevices: [
                    BridgeActiveDevice(
                        id: 5,
                        name: "Tablet",
                        isSelf: false,
                        keepsLibrary: false,
                        canRemove: true
                    )
                ],
                formerDevices: [],
                activeDeviceCount: 1,
                formerDeviceCount: 0
            )
        )
    }

    /// Ana and Ben, counted as three devices in all.
    static func people(ana: BridgeLibraryMember, ben: BridgeLibraryMember) -> BridgeMembersView {
        BridgeMembersView(own: ana, others: [ben], members: 2, devices: 3)
    }

    /// An invite sent to `address`, which shows `shown`.
    static func invite(
        _ address: String,
        id: String = "11",
        shown: BridgeInviteShown
    ) -> BridgeInvite {
        BridgeInvite(
            id: id,
            member: "member-invited",
            label: address,
            labelInitials: String(address.prefix(1)).uppercased(),
            role: .member,
            madeAt: Date(timeIntervalSince1970: 0),
            endsAt: Date(timeIntervalSince1970: 604_800),
            access: .providerAccount(email: address),
            shown: shown,
            held: nil
        )
    }

    /// The code the boards draw, shaped as Add device's, so both QR codes
    /// hold 25 modules.
    static let code = "CVI1-ABCDEFGHIJKLMNOPQRSTUVWXYZ234567"

    /// An invite whose person hasn't answered yet.
    static func waiting(_ address: String) -> BridgeInvite {
        invite(address, shown: .code(code: code, progress: .waiting))
    }

    /// An invite whose access sync has not granted.
    static func granting(_ address: String) -> BridgeInvite {
        invite(address, shown: .granting)
    }

    /// An invite whose grant waits for this device to reach its storage.
    static func waitingForStorage(_ address: String) -> BridgeInvite {
        invite(address, shown: .waitingForStorage)
    }

    /// An invite whose person Dan is being let in.
    static let joining = invite(
        "dan@example.com",
        shown: .code(code: code, progress: .joining(name: "Dan", initials: "D"))
    )

    /// An invite Dropbox refused for good.
    static let refused = BridgeRefusedInvite(
        operation: 7,
        address: "dan@example.com",
        addressInitials: "D",
        refusal: .invalidAddress,
        reasonKey: "core.invite.refused.invalid_address"
    )
}
