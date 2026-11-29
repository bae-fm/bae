import BaeKit
import SwiftUI

/// The choice of which of an album's releases its page shows, under the
/// header: a segmented control across the page of the `releases`' names, the
/// shown one (`shown`, its place among them) raised. A pick runs `onPick`
/// with the release's place.
struct IosReleasePicker: View {
    private let releases: [String]
    private let shown: Int
    private let onPick: (Int) -> Void

    init(releases: [String], shown: Int, onPick: @escaping (Int) -> Void) {
        self.releases = releases
        self.shown = shown
        self.onPick = onPick
    }

    var body: some View {
        IosSegmentedControl(
            Text("Release"),
            options: Array(releases.indices),
            selection: Binding(get: { shown }, set: onPick),
            wide: true
        ) { Text(verbatim: releases[$0]) }
        .padding(.horizontal, ThemeSpace.edge)
        .padding(.bottom, ThemeSpace.group)
    }
}
