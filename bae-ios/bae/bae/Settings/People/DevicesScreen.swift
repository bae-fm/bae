import BaeKit
import SwiftUI

/// Your devices: this device first, "This device" under its name, then each
/// other device by name, and the removed devices in their own list.
struct DevicesScreen: View {
    let back: Text

    @Environment(MembershipStore.self)
    private var membership

    var body: some View {
        IosScreen(Text("Your devices"), back: back) {
            ScrollView {
                MembershipFailure()
                if let own = membership.people?.own?.membership {
                    IosSection {
                        IosList {
                            DeviceRows(member: own)
                        }
                    }
                    FormerDevices(member: own)
                }
            }
        }
    }
}

/// A member's active devices, this one first.
struct DeviceRows: View {
    let member: BridgeMember

    var body: some View {
        ForEach(
            member.activeDevices.filter(\.isSelf) + member.activeDevices.filter { !$0.isSelf },
            id: \.id
        ) { device in
            IosRow(
                Text(verbatim: device.name),
                subtitle: device.isSelf ? Text("This device") : nil
            )
        }
    }
}
