import AppKit
import BaeKit
import SwiftUI

@testable import MacComponents
@testable import SettingsWindow

/// A `MacBox`: the box of rows the settings panes draw, as the design's
/// preview shows a row among others. A box outside a form is a `MacBox`,
/// the form style's own rows and surface without its page margin.
struct ShotBox<Content: View>: View {
    @ViewBuilder
    let content: Content

    var body: some View {
        MacBox { content }
    }
}

/// A settings form drawn in a component's frame: the form style's sections
/// without the page margin a pane puts round them. A board draws a section
/// with the gap a form puts above each section after the first, so
/// `afterSection` draws the form's first section with that gap above it.
struct ShotForm<Content: View>: View {
    var afterSection = false
    @ViewBuilder
    let content: Content

    var body: some View {
        Form { content }
            .formStyle(
                SettingsFormStyle(
                    sideInset: 0,
                    topInset: afterSection ? RowMetrics.sectionGap : 0
                )
            )
            .scrollDisabled(true)
    }
}
