import BaeKit
import SwiftUI

@testable import bae

extension View {
    /// The view as the main window hosts the album grid: with a bug reporter
    /// that records its reports, and no side pane, so the grid lays out for
    /// the width it has.
    public func hostedAsMainContent() -> some View {
        environment(BugReports.recording())
    }
}
