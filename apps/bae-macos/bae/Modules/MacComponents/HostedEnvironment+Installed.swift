import BaeKit
import BaeKitViews
import SwiftUI

extension HostedEnvironment? {
    /// `view` drawn with this host's values, or as it is when no host gives
    /// any.
    @MainActor
    public func installed(on view: some View) -> AnyView {
        guard let hosted = self else { return AnyView(view) }
        return hosted.install(on: AnyView(view))
    }
}
