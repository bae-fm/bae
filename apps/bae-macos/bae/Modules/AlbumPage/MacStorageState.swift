import BaeKit
import BaeKitViews
import MacServices
import SwiftUI

/// A release's storage at rest: the word Local, Pinned or In cloud, the computer
/// that keeps the library in place of the cloud ("On Ana's Mac"), the device
/// that alone has its audio ("Only on Ana's Mac"), or On this Mac, which keeps
/// the library, with the word for an original it can't read in its place. It
/// has no glyph.
struct MacStorageState: View {
    @CountsBody(MacStorageState.self)
    private var countsBody

    @Environment(\.libraryHome)
    private var home

    let state: BridgeReleaseStorageState

    var body: some View {
        Group {
            switch state {
            case .onOtherDevice(let device):
                Text(verbatim: device.localizedLine)
            case .onThisComputer(unavailable: let unavailable?):
                Text(verbatim: unavailable.problem.localizedWord)
            case .onThisComputer(unavailable: nil):
                Text(verbatim: LibraryHome.thisComputer.restingLine)
            case .onOneDevice:
                Text("Local")
            case .inStorage(pinned: true):
                Text("Pinned")
            case .inStorage(pinned: false):
                Text(verbatim: home.restingLine)
            }
        }
        .themeText(.body)
        .foregroundStyle(Theme.textSecondary)
        .countsLayout(countsBody)
    }
}
