import BaeKit
import BaeKitViews
import SwiftUI

/// A release's storage at rest: the word Local, Pinned or In cloud, or the
/// device that alone has its audio ("Only on Ana's Mac"), with no glyph.
struct MacStorageState: View {
    @CountsBody(MacStorageState.self)
    private var countsBody

    let state: BridgeReleaseStorageState

    var body: some View {
        Group {
            switch state {
            case .onOtherDevice(let device):
                Text(verbatim: device.localizedLine)
            case .onOneDevice:
                Text("Local")
            case .inStorage(pinned: true):
                Text("Pinned")
            case .inStorage(pinned: false):
                Text("In cloud")
            }
        }
        .themeText(.body)
        .foregroundStyle(Theme.textSecondary)
        .countsLayout(countsBody)
    }
}
