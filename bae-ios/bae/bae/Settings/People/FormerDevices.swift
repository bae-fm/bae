import BaeKit
import SwiftUI

/// A person's removed and replaced devices, in a disclosure that starts
/// closed. They no longer have access, so their rows offer no actions. The
/// section shows only while the member has any.
struct FormerDevices: View {
    let member: BridgeMember

    @State
    private var isOpen = false

    var body: some View {
        if member.formerDeviceCount > 0 {
            IosSection {
                IosDisclosure(
                    Text("Removed devices (\(Int(member.formerDeviceCount)))"),
                    isOpen: $isOpen
                ) {
                    ForEach(member.formerDevices, id: \.id) { device in
                        IosRow(
                            Text(verbatim: device.name),
                            subtitle: Text(verbatim: device.state.label)
                        )
                    }
                }
            }
        }
    }
}
