import AppKit
import SwiftUI

/// The library's heading over its pages other than the album grid,
/// collapsed by `collapse`.
struct LibraryPageHeading: NSViewRepresentable {
    let collapse: Double
    let content: LibraryHeadingContent

    func makeNSView(context: Context) -> LibraryHeadingNSView {
        LibraryHeadingNSView()
    }

    func updateNSView(_ view: LibraryHeadingNSView, context: Context) {
        view.show(content, hosted: context.environment.hostedEnvironment)
        view.collapse = CGFloat(collapse)
        #if DEBUG
            view.recorder = context.environment.motionRecorder
        #endif
    }

    func sizeThatFits(
        _ proposal: ProposedViewSize,
        nsView: LibraryHeadingNSView,
        context: Context
    ) -> CGSize? {
        // The heading has no width of its own: it spans the width it is
        // given, and asked for none it takes SwiftUI's default.
        guard let width = proposal.width else { return nil }
        return CGSize(
            width: width,
            height: nsView.height(collapse: nsView.collapse)
        )
    }
}
