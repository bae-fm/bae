import BaeKit
import BaeKitViews
import SwiftUI

/// The welcome screen's two ways into a library, each a large button across
/// the screen: Scan code, filled, and Enter code, plain words in the accent,
/// so one button has colour.
struct IosWelcomeActions: View {
    @CountsBody(IosWelcomeActions.self)
    private var countsBody

    let onScanCode: () -> Void
    let onEnterCode: () -> Void
    var off = false

    var body: some View {
        VStack(spacing: ThemeSpace.group) {
            IosButton(Text("Scan code"), large: true, off: off, action: onScanCode)
            IosButton(
                Text("Enter code"),
                kind: .plain,
                large: true,
                off: off,
                action: onEnterCode
            )
        }
        .padding(.horizontal, ThemeSpace.edge)
        .countsLayout(countsBody)
    }
}
