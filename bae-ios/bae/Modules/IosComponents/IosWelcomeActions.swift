import BaeKit
import BaeKitViews
import SwiftUI

/// The welcome screen's two ways into a library, each a large button across
/// the screen: Scan code, filled, and Enter code, neutral words in the
/// text colour, so one button has colour.
public struct IosWelcomeActions: View {
    @CountsBody(IosWelcomeActions.self)
    private var countsBody

    let onScanCode: () -> Void
    let onEnterCode: () -> Void
    var off = false

    public init(
        onScanCode: @escaping () -> Void,
        onEnterCode: @escaping () -> Void,
        off: Bool = false
    ) {
        self.onScanCode = onScanCode
        self.onEnterCode = onEnterCode
        self.off = off
    }

    public var body: some View {
        VStack(spacing: ThemeSpace.group) {
            IosButton(Text("Scan code"), large: true, off: off, action: onScanCode)
            IosButton(
                Text("Enter code"),
                kind: .neutral,
                large: true,
                off: off,
                action: onEnterCode
            )
        }
        .padding(.horizontal, ThemeSpace.edge)
        .countsLayout(countsBody)
    }
}
