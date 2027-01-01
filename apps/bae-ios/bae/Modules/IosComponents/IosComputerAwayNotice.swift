import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

/// Under the code for a new device, while the computer that keeps the library
/// does not answer: the code is good, and works once the computer does.
public struct IosComputerAwayNotice: View {
    @CountsBody(IosComputerAwayNotice.self)
    private var countsBody

    @Environment(SyncStatusStore.self)
    private var status

    public init() {}

    public var body: some View {
        Group {
            if let computer = status.shown?.computerAway {
                IosNotice(
                    Text(verbatim: KeptLibraryWords.noAnswer(computer)),
                    subtitle: Text(verbatim: KeptLibraryWords.newDeviceWaits),
                    tone: .warning,
                    look: .quiet
                )
            }
        }
        .countsLayout(countsBody)
    }
}
