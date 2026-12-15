import BaeKit
import BaeKitViews
import SwiftUI

/// The close control shared by docked panes and expanded detail cards.
public struct MacCloseButton: View {
    @CountsBody(MacCloseButton.self)
    private var countsBody

    let onClose: () -> Void

    public init(
        onClose: @escaping () -> Void
    ) {
        self.onClose = onClose
    }

    public var body: some View {
        Button(action: onClose) {
            Image(systemName: "xmark")
                .themeIcon(.medium)
                .foregroundStyle(Theme.textSecondary)
                .frame(width: ThemeSize.hitTarget, height: ThemeSize.hitTarget)
                .background(Theme.hover, in: Circle())
        }
        .buttonStyle(.accentPlain)
        .help("Close")
        .accessibilityLabel("Close")
        .countsLayout(countsBody)
    }
}
