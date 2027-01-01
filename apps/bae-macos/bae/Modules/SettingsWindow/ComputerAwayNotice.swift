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
            title: String(localized: "\(computer) does not answer"),
            advice: String(
                localized: "The new device cannot connect until it does."
            ),
            error: nil,
            tone: .warning,
            look: .quiet
        )
        .countsLayout(countsBody)
    }
}

extension BridgeSyncShown {
    /// The computer that keeps the library, while it does not answer.
    var computerAway: String? {
        guard case .computerNotReached(let computer, _, _) = cause else {
            return nil
        }
        return computer
    }
}
