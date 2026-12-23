@testable import BaeKitServices
import SwiftUI

@testable import BaeKit
@testable import IosPeople
@testable import IosServices
@testable import ShotsHarness

extension ShotScene {
    /// People and devices over the Library page (`ios.settings.people`): the
    /// first page for an admin and a member, with an invite listed, waiting,
    /// refused or joining; a person's page; Your devices; the name, invite
    /// and request sheets and alerts; and Listening history.
    static let peopleScenes: [ShotScene] = [
        ShotScene(id: "ios.settings.people") {
            peoplePage(invites: [BoardPeople.waiting("another@example.com")])
        },
        ShotScene(id: "ios.settings.people.picture") {
            peoplePage(
                ana: BoardPeople.ana(picture: true),
                invites: [BoardPeople.waiting("another@example.com")]
            )
        },
        ShotScene(id: "ios.settings.people.invite-listed") {
            peoplePage(invites: [BoardPeople.waiting("dan@example.com")])
        },
        ShotScene(id: "ios.settings.people.invite-waiting") {
            peoplePage(
                invites: [BoardPeople.granting("dan@example.com")],
                sync: BoardSettings.offline
            )
        },
        ShotScene(id: "ios.settings.people.invite-failed") {
            peoplePage(refusedInvites: [BoardPeople.refused])
        },
        ShotScene(id: "ios.settings.people.member") {
            peoplePage(
                ana: member(BoardPeople.ana()),
                ben: BoardPeople.ben(
                    role: .admin,
                    roleChange: .init(role: .member, enabled: false)
                ),
                admin: false
            )
        },
        ShotScene(id: "ios.settings.invite.joining") {
            peoplePage(invites: [BoardPeople.joining])
        },
        ShotScene(id: "ios.settings.invite.request") {
            peoplePage(invites: [BoardPeople.waiting("dan@example.com")]) { page in
                AnyView(
                    page.overlay {
                        JoinRequestAlert(
                            name: "Dan",
                            confirmation: "412 778",
                            onDecline: {},
                            onApprove: {}
                        )
                    }
                )
            }
        },
        ShotScene(id: "ios.settings.invite.cancel") {
            let invite = BoardPeople.waiting("dan@example.com")
            return peoplePage(invites: [invite]) { page in
                AnyView(
                    page.overlay {
                        CancelInviteAlert(invite: invite, isPresented: .constant(true)) {}
                    }
                )
            }
        },
        ShotScene(id: "ios.settings.invite.dropbox") {
            invitePage(BoardSync.dropbox, email: "dan@example.com")
        },
        ShotScene(id: "ios.settings.invite.onedrive") {
            invitePage(BoardSync.oneDrive, email: "dan@example.com")
        },
        ShotScene(id: "ios.settings.invite.s3") {
            invitePage(BoardSync.s3, keyId: "AKIAEXAMPLEKEY", secret: "abcdefghijklmnop")
        },
        ShotScene(id: "ios.settings.invite.s3-own-key") {
            invitePage(BoardSync.s3, usesOwnKey: true)
        },
        ShotScene(id: "ios.settings.invite.sharing") {
            invitationPage(BoardPeople.granting("dan@example.com"))
        },
        ShotScene(id: "ios.settings.invite.no-code-yet") {
            invitationPage(BoardPeople.granting("dan@example.com"), sync: BoardSettings.offline)
        },
        ShotScene(id: "ios.settings.invite.code") {
            invitationPage(BoardPeople.waiting("dan@example.com"))
        },
        ShotScene(id: "ios.settings.your-name.editing") {
            namePage(typed: "Annie")
        },
        ShotScene(id: "ios.settings.your-name.blank") {
            namePage(typed: "")
        },
        ShotScene(id: "ios.settings.your-name.save-failed") {
            namePage(
                typed: "Annie",
                failure: DisplayError(line: "Could not save the name.", detail: "write failed")
            )
        },
        ShotScene(id: "ios.settings.your-name.saved") {
            peoplePage(ana: BoardPeople.ana(name: "Annie"))
        },
        ShotScene(id: "ios.settings.listening-history.choosing") {
            historyPage(.private)
        },
        ShotScene(id: "ios.settings.listening-history.changed") {
            peoplePage(ana: BoardPeople.ana(sharing: .household))
        },
        ShotScene(id: "ios.settings.person") {
            personPage(BoardPeople.ben())
        },
        ShotScene(id: "ios.settings.person.admin") {
            personPage(
                BoardPeople.ben(role: .admin, roleChange: .init(role: .member, enabled: true))
            )
        },
        ShotScene(id: "ios.settings.person.s3") {
            personPage(BoardPeople.ben(keyId: "AKIA4EXAMPLEBEN"))
        },
        ShotScene(id: "ios.settings.person.make-admin-waiting") {
            personPage(BoardPeople.ben(), changes: makeAdmin(.waiting))
        },
        ShotScene(id: "ios.settings.person.make-admin-done") {
            personPage(
                BoardPeople.ben(role: .admin, roleChange: .init(role: .member, enabled: true)),
                changes: makeAdmin(.done)
            )
        },
        ShotScene(id: "ios.settings.devices") {
            devicesPage(ana: BoardPeople.ana(removedDevices: true))
        },
        ShotScene(id: "ios.settings.devices.cut-off") {
            devicesPage(step: cutOff(offersCutOff: true))
        },
        ShotScene(id: "ios.settings.devices.cut-off-other") {
            devicesPage(step: cutOff(offersCutOff: false))
        },
        ShotScene(id: "ios.settings.devices.cut-off-not-here") {
            devicesPage(step: .retry(device: 2, reason: .deviceNotGone))
        },
        ShotScene(id: "ios.settings.devices.cut-off-running") {
            devicesPage(step: .retry(device: 2, reason: .providerRequestRunning))
        },
        ShotScene(id: "ios.settings.add-device") {
            addDevicePage(.waiting(request: nil))
        },
        ShotScene(id: "ios.settings.add-device.request") {
            addDevicePage(
                .waiting(
                    request: PreviewAddDeviceRequest(
                        BridgeAddDeviceRequestInfo(deviceName: "Tablet", confirmation: "412 778")
                    )
                )
            )
        },
        ShotScene(id: "ios.settings.add-device.added") {
            addDevicePage(.ended(end: .added(name: "Tablet")))
        },
        ShotScene(id: "ios.settings.add-device.ended") {
            addDevicePage(.ended(end: .expired))
        },
    ]

    /// `person` as a member of the library, who is not an admin.
    private static func member(_ person: BridgeLibraryMember) -> BridgeLibraryMember {
        var member = person
        member.membership.role = .member
        return member
    }

    /// The library of the People boards: Ana and Ben, `invites` and
    /// `refusedInvites` open, the library synced at `sync` and kept in
    /// `storage`, and the changes of this device.
    private static func peopleLibrary(
        ana: BridgeLibraryMember = BoardPeople.ana(),
        ben: BridgeLibraryMember = BoardPeople.ben(),
        admin: Bool = true,
        invites: [BridgeInvite] = [],
        refusedInvites: [BridgeRefusedInvite] = [],
        sync: BridgeSyncStatusSnapshot = BoardSettings.synced,
        storage: BridgeStorageLocation = BoardSync.dropbox,
        changes: [BridgeAdminChangePlace: [BridgeAdminChange]] = [:]
    ) -> ShotLibrary {
        let shot = ShotLibrary()
        shot.membership = MembershipStore.stub(
            people: BoardPeople.people(ana: ana, ben: ben),
            selfIsAdmin: admin,
            invites: invites,
            refusedInvites: refusedInvites,
            adminChanges: changes
        )
        shot.configStore.applyRecordedStorageSnapshot(
            BridgeRecordedStorage(location: storage, access: nil)
        )
        shot.syncStatus.apply(sync)
        return shot
    }

    /// People and devices as an admin or a member sees it, with `overlay`
    /// over it, such as an alert.
    private static func peoplePage(
        ana: BridgeLibraryMember = BoardPeople.ana(),
        ben: BridgeLibraryMember = BoardPeople.ben(),
        admin: Bool = true,
        invites: [BridgeInvite] = [],
        refusedInvites: [BridgeRefusedInvite] = [],
        sync: BridgeSyncStatusSnapshot = BoardSettings.synced,
        over overlay: (IosSettingsPeople) -> AnyView = { AnyView($0) }
    ) -> ShotStage {
        let shot = peopleLibrary(
            ana: ana,
            ben: ben,
            admin: admin,
            invites: invites,
            refusedInvites: refusedInvites,
            sync: sync
        )
        shot.membership.showAdminChanges(at: .members)
        return shot.stage(overlay(IosSettingsPeople(back: Text("Library"), inviting: false)))
    }

    /// People and devices with the Invite a person sheet over it, holding
    /// what the boards type, the caret in its first field.
    private static func invitePage(
        _ storage: BridgeStorageLocation,
        email: String = "",
        keyId: String = "",
        secret: String = "",
        usesOwnKey: Bool = false
    ) -> ShotStage {
        let shot = peopleLibrary(storage: storage)
        return shot.stage(
            IosSettingsPeople(back: Text("Library"), inviting: false)
                .sheet(isPresented: .constant(true)) {
                    IosSettingsInvite(
                        email: email,
                        keyId: keyId,
                        secret: secret,
                        usesOwnKey: usesOwnKey
                    )
                },
            isDrawn: { usesOwnKey ? true : $0.windowHoldsFocus }
        )
    }

    /// People and devices with `invite`'s sheet over it, once its read has
    /// answered.
    private static func invitationPage(
        _ invite: BridgeInvite,
        sync: BridgeSyncStatusSnapshot = BoardSettings.synced
    ) -> ShotStage {
        let shot = peopleLibrary(invites: [invite], sync: sync)
        let membership = shot.membership
        return shot.stage(
            IosSettingsPeople(back: Text("Library"), inviting: false)
                .sheet(isPresented: .constant(true)) {
                    IosSettingsInviteCode(inviteId: invite.id) { _ in }
                },
            isReady: { membership.invite.shown != nil }
        )
    }

    /// People and devices with Your name over it, holding `typed`, the
    /// caret in its field, after a save failed with `failure`.
    private static func namePage(typed: String, failure: DisplayError? = nil) -> ShotStage {
        let shot = peopleLibrary()
        return shot.stage(
            IosSettingsPeople(back: Text("Library"), inviting: false)
                .sheet(isPresented: .constant(true)) {
                    IosSettingsYourName(typed: typed, failure: failure)
                },
            isDrawn: { $0.windowHoldsFocus }
        )
    }

    /// Your devices, with `step` of removing a device showing.
    private static func devicesPage(
        ana: BridgeLibraryMember = BoardPeople.ana(),
        step: DeviceCutOffStep? = nil
    ) -> ShotStage {
        let shot = peopleLibrary(ana: ana)
        if let step {
            shot.messages.show(step)
        }
        return shot.stage(IosSettingsDevices(back: Text("Back"), adding: false))
    }

    /// Laptop, removed from the library of a person with Dropbox storage,
    /// whose step in Dropbox is still to do.
    private static func cutOff(offersCutOff: Bool) -> DeviceCutOffStep {
        .provider(
            device: 2,
            instruction: .removeAppAccess(provider: .dropbox),
            offersCutOff: offersCutOff
        )
    }

    /// Your devices with Add a device open over it, where its pairing stands
    /// at `status`.
    private static func addDevicePage(_ status: BridgeAddDeviceStatus) -> ShotStage {
        // An added device is among Ana's devices behind the sheet.
        var ana = BoardPeople.ana()
        if case .ended(.added(let name)) = status {
            ana.membership.activeDevices.append(
                BridgeActiveDevice(id: 3, name: name, isSelf: false, canRemove: true)
            )
            ana.membership.activeDeviceCount += 1
        }
        let shot = peopleLibrary(ana: ana)
        shot.membership = MembershipStore.stub(
            people: BoardPeople.people(ana: ana, ben: BoardPeople.ben()),
            selfIsAdmin: true,
            addDeviceStatus: status
        )
        let code = "CVP1-ABCDEFGHIJKLMNOPQRSTUVWXYZ234567"
        shot.sync = Sync(
            addDevice: AddDeviceCalls(
                start: { BridgeAddDevice(id: "pairing", code: code, qrText: code) }
            )
        )
        return shot.stage(IosSettingsDevices(back: Text("Back"), adding: true))
    }

    /// Listening history, as Ana's choice stands at `sharing`.
    private static func historyPage(_ sharing: BridgeHistorySharing) -> ShotStage {
        let shot = peopleLibrary(ana: BoardPeople.ana(sharing: sharing))
        return shot.stage(IosSettingsListeningHistory(back: Text("Back")))
    }

    /// Ben's page for an admin, with this device's `changes` at his place.
    private static func personPage(
        _ ben: BridgeLibraryMember,
        changes: [BridgeAdminChangePlace: [BridgeAdminChange]] = [:]
    ) -> ShotStage {
        let shot = peopleLibrary(ben: ben, changes: changes)
        let membership = shot.membership
        membership.showPerson(BoardPeople.benId)
        membership.showAdminChanges(at: .member(member: BoardPeople.benId))
        return shot.stage(
            IosSettingsPerson(memberId: BoardPeople.benId, back: Text("Back")),
            isReady: { membership.person.shown != nil }
        )
    }

    /// Making Ben an admin, `state`.
    private static func makeAdmin(_ state: BridgeAdminChangeState)
        -> [BridgeAdminChangePlace: [BridgeAdminChange]]
    {
        [
            .member(member: BoardPeople.benId): [
                BridgeAdminChange(
                    operation: 1,
                    change: .setRole(member: BoardPeople.benId, memberName: "Ben", role: .admin),
                    state: state
                )
            ]
        ]
    }
}
