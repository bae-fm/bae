import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import MacServices
import SettingsWindow
import SwiftUI

/// The person's picture at the end of the title bar, which opens their menu
/// (`MacLibraryAvatarMenu`). A library with no cloud home yet starts the menu with
/// Set up sync…, and Add device and Invite someone each open a sheet
/// that says sync comes first. While a setup that has recorded no
/// storage runs, Invite someone… is disabled. The sheets the menu opens are the
/// window's. While the person has no profile, a plain tile stands in the
/// picture, so the menu stays reachable. The button draws nothing until the
/// sync state has been read, because the menu's first items come from it.
struct MacAvatarButton: View {
    @CountsBody(MacAvatarButton.self)
    private var countsBody

    @Environment(MembershipStore.self)
    private var membership
    @Environment(SyncStatusStore.self)
    private var syncStatus
    @Environment(UiStore.self)
    private var uiStore
    @Environment(\.openSettingsWindow)
    private var openSettings

    @State
    private var sheet: PersonMenuSheet?
    /// The pairing of the Add a device sheet. The button has it, so the
    /// button ends it as the sheet is dismissed.
    @State
    private var pairing = AddDevicePairing()
    /// The code of the Invite someone sheet, which the button ends the same
    /// way.
    @State
    private var inviteCode = ShownInviteCode()

    var body: some View {
        Group {
            if let cloudHome = syncStatus.snapshot?.cloudHome {
                MacButton(
                    kind: .plain,
                    menu: { items(cloudHome: cloudHome) }
                ) {
                    picture
                        .frame(
                            width: ThemeSize.hitTarget,
                            height: ThemeSize.hitTarget
                        )
                        .contentShape(Rectangle())
                }
                .help("Your menu")
                .accessibilityLabel("Your menu")
                .sheet(item: $sheet, onDismiss: sheetDismissed) { shown in
                    sheetContent(shown)
                }
            }
        }
        .onDisappear {
            pairing.close()
            inviteCode.close()
        }
        .countsLayout(countsBody)
    }

    /// End the work of the sheet that was dismissed. SwiftUI may call this as
    /// the invite form makes way for the new invite's code, which leaves the
    /// code open.
    private func sheetDismissed() {
        pairing.close()
        if case .inviteCode = sheet { return }
        inviteCode.close()
    }

    /// The person's picture, or a plain tile while they have no profile.
    @ViewBuilder
    private var picture: some View {
        if let profile = membership.selfProfile {
            Avatar(profile: profile, size: 22, isDecorative: false)
        }
        else {
            Avatar(initials: "", size: 22, isDecorative: false)
        }
    }

    @ViewBuilder
    private func sheetContent(_ shown: PersonMenuSheet) -> some View {
        switch shown {
        case .addDevice:
            MacSettingsAddDevice(
                pairing: pairing,
                onDismiss: { sheet = nil }
            )
        case .invite(let storage):
            MacSettingsInvite(
                storage: storage,
                isPresented: { sheet?.id == shown.id },
                onCreated: { sheet = .inviteCode($0) },
                onDismiss: { sheet = nil }
            )
        case .inviteCode(let inviteId):
            MacSettingsInviteCode(
                inviteId: inviteId,
                shownCode: inviteCode,
                isPresented: { sheet?.id == shown.id },
                onDismiss: { sheet = nil }
            )
        case .cloudHomeFirst(let reason):
            MacLibraryAvatarMenuNoCloudHome(
                reason: reason,
                onCancel: { sheet = nil },
                onSetUp: { sheet = .cloudHomeSetup }
            )
        case .cloudHomeSetup:
            MacSettingsSyncSetup(
                onCancel: { sheet = nil },
                onDone: { sheet = nil }
            )
        }
    }

    private func items(cloudHome: BridgeCloudHome) -> [MacMenuEntry] {
        let hasCloudHome = cloudHome != .absent
        let invitation = invitation(cloudHome: cloudHome)
        return MacLibraryAvatarMenu(
            hasCloudHome: hasCloudHome,
            isAdmin: membership.selfIsAdmin,
            canInvite: invitation != nil,
            onSetUpCloudHome: { sheet = .cloudHomeSetup },
            onAddDevice: {
                sheet = hasCloudHome ? .addDevice : .cloudHomeFirst(.addDevice)
            },
            onInvite: { sheet = invitation },
            onPlaylists: { uiStore.openSidePane(.playlists) },
            onHistory: { uiStore.openSidePane(.history) },
            onSettings: { openSettings() }
        )
        .entries
    }

    /// The sheet Invite someone… opens: the form for the library's storage, or
    /// the one that says sync comes first. A setup that still runs
    /// has recorded no storage to invite to, so it opens none.
    private func invitation(cloudHome: BridgeCloudHome) -> PersonMenuSheet? {
        switch cloudHome {
        case .absent: .cloudHomeFirst(.invite)
        case .settingUp: nil
        case .recorded(let location): .invite(InviteStorage(location))
        case .keptHere, .keptOn: .invite(.ownComputer)
        }
    }
}

/// The sheet the person's menu has up.
private enum PersonMenuSheet: Identifiable {
    case addDevice
    case invite(InviteStorage)
    /// An open invite's code, once the invite form created it.
    case inviteCode(String)
    /// Add device or Invite someone on a library with no cloud home yet.
    case cloudHomeFirst(MacLibraryAvatarMenuNoCloudHome.Reason)
    case cloudHomeSetup

    var id: String {
        switch self {
        case .addDevice: "add-device"
        case .invite: "invite"
        case .inviteCode(let inviteId): "invite-code-\(inviteId)"
        case .cloudHomeFirst(let reason): "cloud-home-first-\(reason)"
        case .cloudHomeSetup: "cloud-home-setup"
        }
    }
}
