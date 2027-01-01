import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

@testable import Fixtures
@testable import MacServices
@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness
@testable import baeAppTestSupport

extension ShotScene {
    /// People and devices over the Settings window, as the boards draw it:
    /// the first page for an admin and for a member, an invite that is
    /// listed, waiting, joining or refused, a person's page, this person's
    /// devices, the sheet that asks to approve a join request, the sheet
    /// that adds a device and the one that shows it added, the invite form
    /// for each storage, and the invite's sheet sharing, waiting for the
    /// code and showing its code.
    static let peopleScenes: [ShotScene] = [
        ShotScene(
            id: "mac.settings.people",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(invites: [invited])
        },
        ShotScene(
            id: "mac.settings.people.picture",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(ownPicture: true, invites: [invited])
        },
        ShotScene(
            id: "mac.settings.people.invite-waiting",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(invites: [waitingForStorage], shown: .fixtureOffline)
        },
        ShotScene(
            id: "mac.settings.people.invite-failed",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(refusedInvites: [
                BridgeRefusedInvite(
                    operation: 7,
                    address: "dan@example.com",
                    addressInitials: "D",
                    refusal: .invalidAddress,
                    reasonKey: "core.invite.refused.invalid_address"
                )
            ])
        },
        ShotScene(
            id: "mac.settings.people.member",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(asAdmin: false)
        },
        ShotScene(
            id: "mac.settings.invite.joining",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(invites: [joining])
        },
        ShotScene(
            id: "mac.settings.person",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(subpage: .person(memberId: otherMemberId))
        },
        ShotScene(
            id: "mac.settings.devices",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(subpage: .devices, ownRemovedDevices: true)
        },
        ShotScene(
            id: "mac.settings.invite.request",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(
                invites: [invitedDan],
                sheet: {
                    AnyView(
                        MacSettingsInviteRequest(
                            name: "Dan",
                            confirmation: "412 778",
                            busy: false,
                            error: nil,
                            onApprove: {},
                            onDecline: {},
                            onClose: {}
                        )
                    )
                }
            )
        },
        ShotScene(
            id: "mac.settings.add-device",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(
                subpage: .devices,
                sheet: {
                    AnyView(
                        MacSettingsAddDeviceContent(
                            phase: .started(.init(addingDevice)),
                            face: .code,
                            busy: { false },
                            error: nil,
                            onApprove: {},
                            onDecline: {},
                            onDismiss: {}
                        )
                    )
                }
            )
        },
        ShotScene(
            id: "mac.settings.add-device.request",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(
                subpage: .devices,
                sheet: {
                    AnyView(
                        MacSettingsAddDeviceContent(
                            phase: .started(.init(addingDevice)),
                            face: .request(
                                deviceName: "Tablet",
                                confirmation: "412 778"
                            ),
                            busy: { false },
                            error: nil,
                            onApprove: {},
                            onDecline: {},
                            onDismiss: {}
                        )
                    )
                }
            )
        },
        ShotScene(
            id: "mac.settings.add-device.added",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(
                subpage: .devices,
                ownTabletAdded: true,
                sheet: {
                    AnyView(
                        MacSettingsAddDeviceContent(
                            phase: .started(.init(addingDevice)),
                            face: .added(name: "Tablet"),
                            busy: { false },
                            error: nil,
                            onApprove: {},
                            onDecline: {},
                            onDismiss: {}
                        )
                    )
                }
            )
        },
        ShotScene(
            id: "mac.settings.add-device.ended",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(
                subpage: .devices,
                sheet: {
                    AnyView(
                        MacSettingsAddDeviceContent(
                            phase: .started(.init(addingDevice)),
                            face: .expired,
                            busy: { false },
                            error: nil,
                            onApprove: {},
                            onDecline: {},
                            onDismiss: {}
                        )
                    )
                }
            )
        },
        ShotScene(
            id: "mac.settings.invite.dropbox",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(sheet: {
                inviteForm(.dropbox)
            })
            .awaitingTypedText()
        },
        ShotScene(
            id: "mac.settings.invite.onedrive",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(sheet: {
                inviteForm(.oneDrive)
            })
            .awaitingTypedText()
        },
        ShotScene(
            id: "mac.settings.invite.icloud",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(sheet: {
                inviteForm(.iCloud)
            })
            .awaitingTypedText()
        },
        ShotScene(
            id: "mac.settings.invite.s3",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(sheet: {
                inviteForm(.s3)
            })
            .awaitingTypedText()
        },
        ShotScene(
            id: "mac.settings.invite.s3-own-key",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(sheet: {
                inviteForm(.s3, usesOwnKey: true)
            })
        },
        ShotScene(
            id: "mac.settings.invite.sharing",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(sheet: {
                inviteCodeSheet(granting)
            })
        },
        ShotScene(
            id: "mac.settings.invite.no-code-yet",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(sheet: {
                inviteCodeSheet(waitingForStorage)
            })
        },
        ShotScene(
            id: "mac.settings.invite.code",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(sheet: {
                inviteCodeSheet(invitedDan)
            })
        },
    ]

    /// People and devices as its other boards draw it: listening history just
    /// changed to Everyone, an invite listed as sent, an admin's page, a
    /// person's page in an S3 library, and the sheet that renames this
    /// person, as it is being typed in, blank, saved and after a failed save.
    static let peopleNameScenes: [ShotScene] = [
        ShotScene(
            id: "mac.settings.listening-history.changed",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(ownHistory: .household)
        },
        ShotScene(
            id: "mac.settings.people.invite-listed",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(invites: [invitedDan])
        },
        ShotScene(
            id: "mac.settings.person.admin",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(
                subpage: .person(memberId: otherMemberId),
                otherIsAdmin: true
            )
        },
        ShotScene(
            id: "mac.settings.person.s3",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(
                subpage: .person(memberId: otherMemberId),
                storage: PreviewData.previewStorage
            )
        },
        ShotScene(
            id: "mac.settings.your-name.editing",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            nameSheetStage(NameSheetTyping("Annie"))
        },
        ShotScene(
            id: "mac.settings.your-name.blank",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            nameSheetStage(NameSheetTyping(""))
        },
        ShotScene(
            id: "mac.settings.your-name.save-failed",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            nameSheetStage(NameSheetTyping("Annie", saves: true))
        },
        ShotScene(
            id: "mac.settings.your-name.saved",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(ownName: "Annie")
        },
    ]

    /// The sheet that renames this person, Ana, over People and devices,
    /// with `typing` done in it. The stub `Sync` fails each save.
    private static func nameSheetStage(_ typing: NameSheetTyping) -> ShotStage {
        peopleStage(
            sheet: {
                AnyView(
                    MacSettingsYourName(
                        name: "Ana",
                        isPresented: { true },
                        onDismiss: {}
                    )
                    .environment(PreviewData.previewSync())
                    .environment(UiStore())
                )
            },
            isDrawn: typing.isDone(in:)
        )
    }

    /// A person's page while the change that makes them an admin waits for
    /// sync, and once it is done: the change's box above their role, which
    /// reads Member until the library has the change.
    static let adminChangeScenes: [ShotScene] = [
        ShotScene(
            id: "mac.settings.person.make-admin-waiting",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            makeAdmin(
                role: .member,
                roleChange: .init(role: .admin, enabled: true),
                state: .waiting
            )
        },
        ShotScene(
            id: "mac.settings.person.make-admin-done",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            makeAdmin(
                role: .admin,
                roleChange: .init(role: .member, enabled: true),
                state: .done
            )
        },
        ShotScene(
            id: "mac.settings.listening-history.choosing",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            peopleStage(
                menu: {
                    AnyView(
                        MacMenuInPlace(
                            {
                                MacMenu(
                                    BridgeHistorySharing.popUpOptions,
                                    selection: BridgeHistorySharing.private,
                                    select: { _ in }
                                )
                                .entries
                            },
                            highlighted: 1,
                            kind: .popUp
                        )
                        .padding(.leading, 555)
                        .padding(.top, 195)
                    )
                }
            )
        },
    ]

    /// The shot people with the other person named Ben, who has a tablet
    /// and no removed devices, and this person's own removed devices only
    /// when `ownRemovedDevices`: the boards draw them on Your devices alone.
    /// `ownTabletAdded` adds the tablet this person has just added.
    private static func peopleWithBen(
        role: BridgeMemberRole,
        roleChange: BridgeMemberRoleChange,
        ownPicture: Bool = false,
        ownRemovedDevices: Bool = false,
        ownTabletAdded: Bool = false,
        storage: BridgeStorageLocation = PreviewData.previewDropboxStorage
    ) -> BridgeMembersView {
        var people = PreviewData.members(reaching: storage)
        if !ownRemovedDevices {
            people = people.ownRemovedDevicesLeftOut()
        }
        if ownTabletAdded {
            people.own?.membership.activeDevices
                .append(
                    BridgeActiveDevice(
                        id: 8,
                        name: "Tablet",
                        isSelf: false,
                        keepsLibrary: false,
                        canRemove: true
                    )
                )
        }
        if ownPicture {
            people.own?.profile?.avatarVersion = "1"
        }
        people.others = people.others.map { person in
            guard person.membership.id == otherMemberId else {
                return person
            }
            var ben = person
            ben.profile?.name = "Ben"
            ben.profile?.avatarVersion = "1"
            ben.membership.role = role
            if case .s3AccessKey = ben.membership.access {
                ben.membership.access = .s3AccessKey(
                    accessKeyId: "AKIA4EXAMPLEBEN"
                )
            }
            ben.membership.roleChange = roleChange
            ben.membership.activeDevices = [
                BridgeActiveDevice(
                    id: 5,
                    name: "Tablet",
                    isSelf: false,
                    keepsLibrary: false,
                    canRemove: true
                )
            ]
            ben.membership.formerDevices = []
            ben.membership.formerDeviceCount = 0
            return ben
        }
        return people
    }

    private static func makeAdmin(
        role: BridgeMemberRole,
        roleChange: BridgeMemberRoleChange,
        state: BridgeAdminChangeState
    ) -> ShotStage {
        let membership = MembershipStore.stub(
            people: peopleWithBen(role: role, roleChange: roleChange),
            selfIsAdmin: true,
            adminChanges: [
                .member(member: otherMemberId): [
                    BridgeAdminChange(
                        operation: 1,
                        change: .setRole(
                            member: otherMemberId,
                            memberName: "Ben",
                            role: .admin
                        ),
                        state: state
                    )
                ]
            ]
        )
        return ShotStage(
            SettingsWindowShot(
                page: MacSettingsPeople(
                    path: .constant([]),
                    subpage: .person(memberId: otherMemberId)
                )
                .environment(
                    PreviewData.previewSync()
                )
                .environment(
                    PreviewData.connectedConfigStore(
                        storage: PreviewData.previewDropboxStorage
                    )
                )
                .environment(membership)
            )
        ) {
            membership.people != nil && membership.person.shown != nil
        }
    }

    /// An invite sent to another@example.com, which the person it went to
    /// hasn't answered yet.
    private static let invited = BridgeInvite(
        id: "11",
        member: "4a1f2c3d-0000-4000-8000-000000000009",
        label: "another@example.com",
        labelInitials: "A",
        role: .member,
        madeAt: Date(timeIntervalSince1970: 0),
        endsAt: Date(timeIntervalSince1970: 604_800),
        access: .providerAccount(email: "another@example.com"),
        shown: .code(code: "invite-code", progress: .waiting),
        held: nil
    )

    /// An invite sent to dan@example.com, which shows its code and which Dan
    /// hasn't answered yet.
    private static let invitedDan = BridgeInvite(
        id: "11",
        member: "4a1f2c3d-0000-4000-8000-000000000009",
        label: "dan@example.com",
        labelInitials: "D",
        role: .member,
        madeAt: Date(timeIntervalSince1970: 0),
        endsAt: Date(timeIntervalSince1970: 604_800),
        access: .providerAccount(email: "dan@example.com"),
        // Shaped as the Add device scene's code, so both QR codes hold 25
        // modules, as the boards draw them.
        shown: .code(
            code: "CVI1-ABCDEFGHIJKLMNOPQRSTUVWXYZ234567",
            progress: .waiting
        ),
        held: nil
    )

    /// An invite sent to dan@example.com whose access sync has not granted.
    private static let granting = BridgeInvite(
        id: "12",
        member: "4a1f2c3d-0000-4000-8000-000000000009",
        label: "dan@example.com",
        labelInitials: "D",
        role: .member,
        madeAt: Date(timeIntervalSince1970: 0),
        endsAt: Date(timeIntervalSince1970: 604_800),
        access: .providerAccount(email: "dan@example.com"),
        shown: .granting,
        held: nil
    )

    /// [`granting`] while its grant waits for this Mac to reach its storage.
    private static let waitingForStorage = {
        var invite = granting
        invite.shown = .waitingForStorage
        return invite
    }()

    /// An invite whose person Dan is being let in.
    private static let joining = BridgeInvite(
        id: "13",
        member: "4a1f2c3d-0000-4000-8000-000000000009",
        label: "dan@example.com",
        labelInitials: "D",
        role: .member,
        madeAt: Date(timeIntervalSince1970: 0),
        endsAt: Date(timeIntervalSince1970: 604_800),
        access: .providerAccount(email: "dan@example.com"),
        shown: .code(
            code: "invite-code",
            progress: .joining(name: "Dan", initials: "D")
        ),
        held: nil
    )

    /// The shot people's other person.
    static let otherMemberId = "4a1f2c3d-0000-4000-8000-000000000002"

    /// The Settings window on the Library pane, showing People and devices
    /// `subpage` with `sheet`, when there is one, laid over it as the boards
    /// draw it. `edit` changes the boards' people, and `keptHere` says that
    /// this Mac keeps the library, whose sidebar has fewer pages.
    static func peopleStage(
        subpage: MacSettingsPeople.Subpage = .people,
        asAdmin: Bool = true,
        ownPicture: Bool = false,
        ownRemovedDevices: Bool = false,
        ownTabletAdded: Bool = false,
        ownName: String = "Ana",
        ownHistory: BridgeHistorySharing = .private,
        otherIsAdmin: Bool = false,
        storage: BridgeStorageLocation = PreviewData.previewDropboxStorage,
        invites: [BridgeInvite] = [],
        refusedInvites: [BridgeRefusedInvite] = [],
        shown: BridgeSyncShown = .fixtureSynced,
        keptHere: Bool = false,
        edit: (inout BridgeMembersView) -> Void = { _ in },
        sheet: (@MainActor () -> AnyView)? = nil,
        menu: (@MainActor () -> AnyView)? = nil,
        isDrawn: @escaping @MainActor (NSView) -> Bool = { _ in true }
    ) -> ShotStage {
        // A member's board shows Ben as the library's admin.
        let benIsAdmin = otherIsAdmin || !asAdmin
        var people = peopleWithBen(
            role: benIsAdmin ? .admin : .member,
            roleChange: benIsAdmin
                ? .init(role: .member, enabled: asAdmin)
                : .init(role: .admin, enabled: true),
            ownPicture: ownPicture,
            ownRemovedDevices: ownRemovedDevices,
            ownTabletAdded: ownTabletAdded,
            storage: storage
        )
        people.own?.profile?.name = ownName
        people.own?.profile?.historySharing = ownHistory
        if !asAdmin {
            people.own?.membership.role = .member
        }
        edit(&people)
        let membership = MembershipStore.stub(
            people: people,
            selfIsAdmin: asAdmin,
            invites: invites,
            refusedInvites: refusedInvites
        )
        let window = SettingsWindowShot(
            shown: shown,
            keptHere: keptHere,
            page: MacSettingsPeople(path: .constant([]), subpage: subpage)
                .environment(PreviewData.previewSync())
                .environment(
                    PreviewData.connectedConfigStore(storage: storage)
                )
                .environment(membership)
                .environment(boardPictures(of: people))
        )
        let framed =
            sheet.map { AnyView(OverWindow.attachedSheet($0(), over: window)) }
            ?? AnyView(window)
        // An open menu sits in the window at the point the board draws it.
        let content =
            menu.map { openMenu in
                AnyView(
                    ZStack(alignment: .topLeading) {
                        framed
                        openMenu()
                    }
                )
            } ?? framed
        let stage = ShotStage(
            content,
            isReady: {
                if case .person = subpage {
                    return membership.people != nil
                        && membership.person.shown != nil
                }
                return membership.people != nil
            },
            isDrawn: isDrawn
        )
        return sheet == nil ? stage : stage.awaitingSheet()
    }

    /// The pictures of `people`, which the boards draw as the artwork seeded
    /// by each person's name.
    private static func boardPictures(of people: BridgeMembersView)
        -> ImageStore
    {
        let names = Dictionary(
            uniqueKeysWithValues: ([people.own].compactMap { $0 }
                + people.others)
                .compactMap { $0.profile }.map { ($0.id, $0.name) }
        )
        return ImageStore(fetchAvatarBytes: {
            try BoardArtwork.personData(named: names[$0] ?? $0)
        })
    }

    /// The invite form for `storage`, filled in for dan@example.com, as the
    /// boards draw it.
    static func inviteForm(
        _ storage: InviteStorage,
        usesOwnKey: Bool = false
    ) -> AnyView {
        AnyView(
            MacSettingsInviteContent(
                storage: storage,
                email: .constant("dan@example.com"),
                accessKeyId: .constant("AKIAEXAMPLEKEY"),
                secretAccessKey: .constant("abcdefghijkl"),
                usesOwnKey: .constant(usesOwnKey),
                role: .constant(.member),
                lifetime: .constant(.sevenDays),
                error: nil,
                canCreate: true,
                isCreating: false,
                onCreate: {},
                onCancel: {}
            )
        )
    }

    /// The sheet of `invite`.
    private static func inviteCodeSheet(_ invite: BridgeInvite) -> AnyView {
        AnyView(
            MacInvite(
                invite: invite,
                providerName: "Dropbox",
                error: nil,
                busy: false,
                onCancelInvite: {},
                onDone: {}
            )
        )
    }

    /// The pairing the Add device sheets show.
    static let addingDevice = BridgeAddDevice(
        id: "6f1f0ab0-0000-4000-8000-000000000001",
        code: "CVP1 ABCD EFGH IJKL MNOP QRST UVWX YZ23 4567",
        qrText: "CVP1-ABCDEFGHIJKLMNOPQRSTUVWXYZ234567"
    )
}

extension BridgeMembersView {
    /// These people without this person's removed devices, as the boards
    /// draw every devices page but Your devices on its own.
    func ownRemovedDevicesLeftOut() -> BridgeMembersView {
        var people = self
        people.own?.membership.formerDevices = []
        people.own?.membership.formerDeviceCount = 0
        return people
    }
}

/// What a shot does in the sheet that renames this person: types `name` over
/// the field's words, as a person would, then, when
/// `saves`, presses Save's Return and waits for the sheet to say the save failed.
@MainActor
private final class NameSheetTyping {
    private let name: String
    private let saves: Bool
    private var typed = false
    private var pressedReturn = false

    init(_ name: String, saves: Bool = false) {
        self.name = name
        self.saves = saves
    }

    /// Takes the next step in the sheet of `host`'s window; true once the
    /// sheet shows what the board does.
    func isDone(in host: NSView) -> Bool {
        guard let sheet = host.window?.attachedSheet,
            let content = sheet.contentView
        else { return false }
        if !typed {
            guard let field = SearchFocus.textFields(in: content).first,
                sheet.makeFirstResponder(field),
                let editor = field.currentEditor() as? NSTextView
            else { return false }
            editor.insertText(
                name,
                replacementRange: NSRange(
                    location: 0,
                    length: editor.string.utf16.count
                )
            )
            typed = true
            return false
        }
        guard saves else { return true }
        if !pressedReturn {
            do {
                // Return, Save's key, as a person would press it.
                guard try HostedInput.keyEquivalent(.return, in: content)
                else { return false }
                pressedReturn = true
            }
            catch {
                preconditionFailure("Return could not be pressed: \(error)")
            }
            return false
        }
        // The window's accessibility tree holds its sheet's elements.
        return ShotScene.elementLabels(in: host, size: host.bounds.size)
            .contains("Try saving again.")
    }
}
