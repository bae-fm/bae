import BaeKit
import BaeKitServices
import SwiftUI

@testable import Fixtures
@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// People and devices of a library that a computer keeps: on the Mac that
    /// keeps it, this person's devices, an invite that names nobody and the
    /// form that makes one; on another Mac, the page of the person whose
    /// computer keeps it, and the code for a new device while that computer
    /// does not answer.
    static let keptLibraryPeopleScenes: [ShotScene] = [
        ShotScene(
            id: "mac.settings.devices.kept-here",
            size: peoplePageSize,
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(
                subpage: .devices,
                ownRemovedDevices: true,
                storage: .ownComputer(computer: nil),
                keptHere: true,
                edit: { $0.keepThisLibrary() }
            )
        },
        ShotScene(
            id: "mac.settings.people.invite-listed-kept-here",
            size: peoplePageSize,
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(
                storage: .ownComputer(computer: nil),
                invites: [memberInvite],
                keptHere: true,
                edit: { $0.keepThisLibrary() }
            )
        },
        ShotScene(
            id: "mac.settings.invite.kept-here",
            size: peoplePageSize,
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(
                storage: .ownComputer(computer: nil),
                keptHere: true,
                edit: { $0.keepThisLibrary() },
                sheet: { inviteForm(.ownComputer) }
            )
        },
        ShotScene(
            id: "mac.settings.person.kept-on",
            size: peoplePageSize,
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(
                subpage: .person(memberId: otherMemberId),
                otherIsAdmin: true,
                storage: .ownComputer(computer: "Ana’s Mac"),
                edit: { $0.letAnaKeepThisLibrary() }
            )
        },
        ShotScene(
            id: "mac.settings.add-device.no-answer",
            size: peoplePageSize,
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(
                subpage: .devices,
                storage: .ownComputer(computer: "Ana’s Mac"),
                shown: noAnswer,
                edit: { $0.keepThisLibraryOnAnasMac() },
                sheet: {
                    AnyView(
                        MacSettingsAddDeviceContent(
                            phase: .started(.init(addingDevice)),
                            face: .code,
                            busy: { false },
                            error: nil,
                            computerAway: "Ana’s Mac",
                            onApprove: {},
                            onDecline: {},
                            onDismiss: {}
                        )
                    )
                }
            )
        },
    ]

    private static let peoplePageSize = CGSize(width: 690, height: 600)

    /// An invite for a member, which a library that a computer keeps makes for
    /// nobody by name.
    private static let memberInvite = BridgeInvite(
        id: "14",
        member: "4a1f2c3d-0000-4000-8000-000000000009",
        label: nil,
        labelInitials: nil,
        role: .member,
        madeAt: boardTime(year: 2026, month: 12, day: 31),
        endsAt: boardTime(year: 2027, month: 1, day: 7),
        access: .keepingComputer,
        shown: .code(code: "invite-code", progress: .waiting),
        held: nil
    )

    /// 2:14 PM on a day, where the shots are drawn.
    private static func boardTime(year: Int, month: Int, day: Int) -> Date {
        guard
            let time = Calendar.current.date(
                from: DateComponents(
                    year: year,
                    month: month,
                    day: day,
                    hour: 14,
                    minute: 14
                )
            )
        else { preconditionFailure("a day in the calendar") }
        return time
    }
}

extension BridgeMembersView {
    /// This Mac keeps the library.
    fileprivate mutating func keepThisLibrary() {
        own?.membership.activeDevices[0].keepsLibrary = true
        let computer = own?.membership.activeDevices[0].name
        own?.membership.keepingComputer = computer
    }

    /// This person's other Mac keeps the library.
    fileprivate mutating func keepThisLibraryOnAnasMac() {
        own?.membership.keepingComputer = BridgeActiveDevice.anasMac.name
        own?.membership.activeDevices
            .insert(
                .anasMac,
                at: 1
            )
    }

    /// Ana is the other person, whose Mac keeps the library.
    fileprivate mutating func letAnaKeepThisLibrary() {
        own?.profile?.name = "Ben"
        others[0].profile?.name = "Ana"
        others[0].membership.canRemove = false
        others[0].membership.keepingComputer = BridgeActiveDevice.anasMac.name
        others[0].membership.activeDevices.insert(.anasMac, at: 0)
    }
}

extension BridgeActiveDevice {
    /// The Mac that keeps the library, which nobody can remove.
    fileprivate static let anasMac = BridgeActiveDevice(
        id: 9,
        name: "Ana’s Mac",
        isSelf: false,
        keepsLibrary: true,
        canRemove: false
    )
}
