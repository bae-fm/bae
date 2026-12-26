import BaeKitViews
import SwiftUI

/// The addresses a screen opens through `\.openURL`, which a test reads in
/// place of the person's browser opening them.
@MainActor
final class OpenedLinks {
    private(set) var addresses: [URL] = []

    fileprivate var action: OpenURLAction {
        OpenURLAction { url in
            self.addresses.append(url)
            return .handled
        }
    }
}

extension View {
    /// Records in `links` what this view and the sheets it presents open.
    func recordingOpenedLinks(in links: OpenedLinks) -> some View {
        let action = links.action
        return layerEnvironment { $0.environment(\.openURL, action) }
            .environment(\.openURL, action)
    }
}
