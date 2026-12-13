import BaeKit
import SwiftUI

/// The dimming behind a Mac alert, the side pause, the document viewer and
/// the audio preview: `Theme.scrim` across the whole window, title bar
/// included. A view inside the window (the app's `MacModal`, `MacSidePause`)
/// draws it as this view, and a window that sits over another one
/// (`MacAlert`'s panel) draws it through `ScrimWindow`. A sheet draws none:
/// every Mac sheet is a system sheet, and macOS dims the window it hangs
/// from.
public struct MacScrim: View {
    @CountsBody(MacScrim.self)
    private var countsBody

    public init() {}

    public var body: some View {
        Theme.scrim.ignoresSafeArea()
            .countsLayout(countsBody)
    }
}
