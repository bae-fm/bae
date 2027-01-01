import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosAddDevice
import IosComponents
import SwiftUI

/// Your devices: this device first, "This device" under its name, then each
/// other device by name with its menu, which offers Remove…, then Add device;
/// the computer that keeps the library says so and has no menu;
/// and the removed devices in their own list. Add device opens the Add a
/// device sheet over the screen, which also opens at once when `adding`.
public struct IosSettingsDevices: View {
    @CountsBody(IosSettingsDevices.self)
    private var countsBody

    let back: Text

    @Environment(MembershipStore.self)
    private var membership
    @Environment(Sync.self)
    private var sync
    @Environment(\.commandCount)
    private var commandCount

    @State
    private var removal: DeviceRemoval
    @State
    private var pairing = AddDevicePairing()
    /// Whether the screen opens with Add a device open.
    private let adding: Bool

    public init(back: Text, adding: Bool) {
        self.back = back
        self.adding = adding
        _removal = State(initialValue: DeviceRemoval())
    }

    public var body: some View {
        IosScreen(Text("Your devices"), back: back) {
            iosSectionScroll {
                MembershipFailure()
                if let own = membership.people?.own?.membership {
                    IosSection {
                        IosList {
                            DeviceRows(member: own, removal: removal)
                            IosRow(
                                Text("Add device"),
                                look: .action,
                                lead: .symbol("plus"),
                                press: .runs { open() }
                            )
                        }
                    }
                    FormerDevices(member: own)
                }
            }
        }
        .overlay { DeviceRemovalAlerts(removal: removal) }
        .addDeviceSheet(pairing)
        .task {
            if adding { open() }
        }
        .countsLayout(countsBody)
    }

    private func open() {
        pairing.open(sync: sync, store: membership, counting: commandCount)
    }
}

/// A member's active devices, in the order core gives them: this device
/// first. A device that can be removed has a menu with Remove….
struct DeviceRows: View {
    @CountsBody(DeviceRows.self)
    private var countsBody

    let member: BridgeMember
    let removal: DeviceRemoval

    var body: some View {
        ForEach(member.activeDevices, id: \.id) { device in
            if device.canRemove {
                IosRow(Text(verbatim: device.name)) {
                    IosMoreMenu(label: Text("Options for \(device.name)")) {
                        Button("Remove…") { removal.asked = device }
                    }
                }
            }
            else {
                IosRow(
                    Text(verbatim: device.name),
                    subtitle: device.note.map { Text(verbatim: $0) }
                )
            }
        }
        .countsLayout(countsBody)
    }
}
