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
                if membership.people == nil, let error = membership.error {
                    SettingsReadFailure(error: error, retry: membership.retry)
                }
                else {
                    MembershipFailure()
                }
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

/// A member's active devices, in the order core gives them: this device first.
struct DeviceRows: View {
    let member: BridgeMember

    var body: some View {
        ForEach(member.activeDevices, id: \.id) { device in
            IosRow(
                Text(verbatim: device.name),
                subtitle: device.isSelf ? Text("This device") : nil
            )
        }
    }
}
