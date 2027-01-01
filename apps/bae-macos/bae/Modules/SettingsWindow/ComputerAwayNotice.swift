import BaeKit
import BaeKitViews
import SwiftUI

/// Under the code for a new device, while the computer that keeps the library
/// does not answer: the code is good, and works once the computer does.
struct ComputerAwayNotice: View {
    @CountsBody(ComputerAwayNotice.self)
    private var countsBody

    /// The computer that keeps the library.
    let computer: String

    var body: some View {
        MacNotice(
            title: KeptLibraryWords.noAnswer(computer),
            advice: KeptLibraryWords.newDeviceWaits,
            error: nil,
            tone: .warning,
            look: .quiet
        )
        .countsLayout(countsBody)
    }
}
