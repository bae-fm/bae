import BaeKit
import SwiftUI

/// The dimming behind the side pause, the document viewer, the audio preview
/// and the app's `MacModal`: `Theme.scrim` across the whole window, title bar
/// included. A sheet or an alert draws none: every Mac sheet and alert is a
/// system sheet, and macOS dims the window it hangs from.
public struct MacScrim: View {
    @CountsBody(MacScrim.self)
    private var countsBody

    public init() {}

    public var body: some View {
        Theme.scrim.ignoresSafeArea()
            .countsLayout(countsBody)
    }
}
