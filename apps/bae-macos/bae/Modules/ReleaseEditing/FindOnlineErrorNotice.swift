import BaeKit
import BaeKitViews
import SwiftUI

/// A run that broke on bae's side, as the board draws it: a quiet centred
/// notice, with the error's own words behind Details and Retry beside it.
struct FindOnlineErrorNotice: View {
    @CountsBody(FindOnlineErrorNotice.self)
    private var countsBody

    let failure: BridgeInternalFailure
    let onRetry: () -> Void

    var body: some View {
        let title = String(
            localized: "Could not identify this folder.",
            comment:
                "Find online, when a run broke on bae's side: the notice's title, under which Details shows the error and Retry runs the lookup again."
        )
        MacNotice(
            title: title,
            advice: nil,
            error: DisplayError(line: title, detail: failure.detail),
            tone: .warning,
            look: .centered,
            action: ErrorAction(perform: onRetry)
        )
        // The centred notice pads itself and fills the section, so the
        // section's own height sets it, and Search stays under it.
        .padding(.horizontal, ThemeSpace.edge)
        .countsLayout(countsBody)
    }
}
