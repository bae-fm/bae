import BaeKitServices
import BaeKitViews
import SwiftUI

/// Keeps the welcome's lists for as long as this view shows its content, and
/// puts them in the content's environment, so a welcome that comes back within
/// the content starts with the lists that the one before it read.
public struct WelcomeListingsScope<Content: View>: View {
    @CountsBody(WelcomeListingsScope.self)
    private var countsBody

    @State
    private var listings = WelcomeListings()

    /// Built by the caller, so a change to what the content reads runs no
    /// body of this view by itself.
    private let content: Content

    public init(@ViewBuilder content: () -> Content) {
        self.content = content()
    }

    public var body: some View {
        // The body is one view that counts its own work.
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        content.environment(listings)
    }
}
