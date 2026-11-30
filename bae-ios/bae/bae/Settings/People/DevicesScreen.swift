import BaeKit
import SwiftUI

/// Your devices: this device first, "This device" under its name, then each
/// other device by name with its menu, which offers Remove…, then Add device;
/// and the removed devices in their own list. Add device opens the Add a
/// device sheet over the screen, which also opens at once when `adding`.
struct DevicesScreen: View {
    let back: Text

    @Environment(MembershipStore.self)
    private var membership
    @Environment(Sync.self)
    private var sync

    @State
    private var removal: DeviceRemoval
    @State
    private var pairing = AddDevicePairing()
    /// Whether the sheet is to open as the screen first shows.
    @State
    private var opensSheet: Bool

    init(back: Text, adding: Bool) {
        self.back = back
        _removal = State(initialValue: DeviceRemoval())
        _opensSheet = State(initialValue: adding)
    }

    #if DEBUG
    // periphery:ignore - called by baeShots
    /// The screen with `removal` at the step a board shows.
    init(back: Text, removal: DeviceRemoval) {
        self.back = back
        _removal = State(initialValue: removal)
        _opensSheet = State(initialValue: false)
    }
    #endif

    var body: some View {
        IosScreen(Text("Your devices"), back: back) {
            ScrollView {
                if membership.people == nil, let error = membership.error {
                    SettingsReadFailure(error: error, retry: membership.retry)
                }
                else {
                    MembershipFailure()
                }
                if let own = membership.people?.own?.membership {
                    IosSection {
                        IosList {
                            DeviceRows(member: own, removal: removal)
                            IosRow(
                                Text("Add device"),
                                look: .action,
                                lead: .symbol("plus"),
                                press: .runs { pairing.open(sync: sync, store: membership) }
                            )
                        }
                    }
                    FormerDevices(member: own)
                }
            }
        }
        .overlay { DeviceRemovalAlerts(removal: removal) }
        .addDeviceSheet(pairing)
        .onAppear {
            guard opensSheet else { return }
            opensSheet = false
            pairing.open(sync: sync, store: membership)
        }
    }
}

/// A member's active devices, in the order core gives them: this device
/// first. A device that can be removed has a menu with Remove….
struct DeviceRows: View {
    let member: BridgeMember
    let removal: DeviceRemoval

    var body: some View {
        ForEach(member.activeDevices, id: \.id) { device in
            if device.canRemove {
                IosRow(Text(verbatim: device.name)) {
                    IosMoreMenu(label: Text("Options for \(device.name)")) {
                        Button("Remove…") { removal.step = .confirm(device) }
                    }
                }
            }
            else {
                IosRow(
                    Text(verbatim: device.name),
                    subtitle: device.isSelf ? Text("This device") : nil
                )
            }
        }
    }
}
