import BaeKit
import BaeKitViews
import SwiftUI

/// The six digits two devices both show while one lets the other in, large
/// and centred so the person can read them aloud and check they match.
public struct MacMatchCode: View {
    @CountsBody(MacMatchCode.self)
    private var countsBody

    let code: String
    /// Inside a sheet, set a little further from the line above it, so the code
    /// stands apart from the words that ask to check it.
    var dialog = false
    /// The line under the digits that says what this device waits for,
    /// beside a spinner.
    var waiting: String?

    public init(
        code: String,
        dialog: Bool = false,
        waiting: String? = nil
    ) {
        self.code = code
        self.dialog = dialog
        self.waiting = waiting
    }

    public var body: some View {
        VStack(spacing: ThemeSpace.edge) {
            // The tracking is set on the `Text` itself: a selectable text
            // drops the tracking of the view around it.
            Text(verbatim: code)
                .tracking(3)
                .selectableAsOneText(code)
                // After `selectableAsOneText`, so the text VoiceOver reads and the
                // shots measure takes the digits' font and colour too.
                .themeText(.figure)
                .foregroundStyle(Theme.textPrimary)
            if let waiting {
                MacSpinner(Text(verbatim: waiting))
            }
        }
        .frame(maxWidth: .infinity)
        .padding(.top, dialog ? ThemeSpace.related : 0)
        .countsLayout(countsBody)
    }
}
