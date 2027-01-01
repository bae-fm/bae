import Foundation

@testable import BaeKit

/// What the People and devices boards show: Ana, an admin with an iPhone
/// and a laptop, and Ben, who has a tablet and a picture; and the invites
/// the boards list. In the library that Ana's Mac keeps, that Mac is one of
/// Ana's devices too.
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

    /// Ana with the Mac that keeps the library, between the iPhone and the
    /// laptop.
    static func anaKeepingLibrary(removedDevices: Bool = false) -> BridgeLibraryMember {
        var ana = ana(removedDevices: removedDevices)
        ana.membership.keepingComputer = BoardSync.computer
        ana.membership.activeDevices.insert(anasMac, at: 1)
        ana.membership.activeDeviceCount += 1
        return ana
    }

    /// Ana as Ben sees her page: an admin with a tablet, and with the Mac that
    /// keeps the library, so Ben cannot remove Ana.
    static var otherAdminKeepingLibrary: BridgeLibraryMember {
        var ana = ana()
        ana.membership.isSelf = false
        ana.membership.keepingComputer = BoardSync.computer
        ana.membership.roleChange = BridgeMemberRoleChange(role: .member, enabled: true)
        ana.membership.activeDevices = [
            anasMac,
            BridgeActiveDevice(
                id: 7,
                name: "Tablet",
                isSelf: false,
                keepsLibrary: false,
                canRemove: true
            ),
        ]
        return ana
    }

    private static let anasMac = BridgeActiveDevice(
        id: 6,
        name: BoardSync.computer,
        isSelf: false,
        keepsLibrary: true,
        canRemove: false
    )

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

    /// An invite to the library that Ana's Mac keeps, which names nobody,
    /// made on Dec 31 at 2:14 PM and ending a week later.
    static var keptLibraryInvite: BridgeInvite {
        let calendar = Calendar.current
        guard
            let made = calendar.date(
                from: DateComponents(year: 2026, month: 12, day: 31, hour: 14, minute: 14)
            ),
            let ends = calendar.date(byAdding: .day, value: 7, to: made)
        else { preconditionFailure("the board's day is a date") }
        return BridgeInvite(
            id: "12",
            member: "member-invited",
            label: nil,
            labelInitials: nil,
            role: .member,
            madeAt: made,
            endsAt: ends,
            access: .keepingComputer,
            shown: .code(code: code, progress: .waiting),
            held: nil
        )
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
