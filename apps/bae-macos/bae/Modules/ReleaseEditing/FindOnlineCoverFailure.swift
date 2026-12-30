import BaeKit
import BaeKitServices
import BaeKitViews
import MacServices
import SwiftUI

/// The pick's cover could not be fetched: why, with the retry of that fetch
/// alone, which is off while the release imports. A catalog that did not
/// answer reads as a failed lookup does, and any other failure as the cover
/// gallery's does.
struct FindOnlineCoverFailure: View {
    @CountsBody(FindOnlineCoverFailure.self)
    private var countsBody

    let failure: BridgeCoverFailure
    let isImporting: Bool
    let onRetry: () -> Void

    var body: some View {
        Group {
            switch failure {
            case .lookup(let failure):
                FindOnlineFailureLines(
                    failures: [failure],
                    followsBand: true,
                    onRetry: onRetry
                )
                .disabled(isImporting)
                // The list pads what closes it by a group, which the lines
                // take in, as the board's section body does.
                .padding(-ThemeSpace.group)
            case .other(let error):
                if let shown = CoverGalleryState.lookupFailure(error) {
                    MacNotice(
                        error: shown,
                        action: ErrorAction(
                            isDisabled: isImporting,
                            perform: onRetry
                        )
                    )
                    .fixedSize(horizontal: false, vertical: true)
                }
            }
        }
        .countsLayout(countsBody)
    }
}
