import BaeKit
import SwiftUI

/// The close control shared by docked panes and expanded detail cards.
struct MacCloseButton: View {
    let onClose: () -> Void

    var body: some View {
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
    }
}
