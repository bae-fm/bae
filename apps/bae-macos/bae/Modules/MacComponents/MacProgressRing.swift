import BaeKit
import BaeKitStore
import SwiftUI

/// The progress ring: it fills as far as a stream of shares has come or as a
/// plain share says, or turns its arc, in the window's accent unless a `tint`
/// is given, as on a highlighted menu line. SwiftUI hands the ring what it
/// shows and its colour, never a stream's value. A ring with a `name` is a
/// progress indicator that VoiceOver calls so; what surrounds a ring without
/// one names it. `onStage` draws the ring in the dark colours, on the
/// lightbox's stage, which stays dark in both appearances.
public struct MacProgressRing: NSViewRepresentable {
    @Environment(\.accentChoice)
    private var accent
    @Environment(\.colorScheme)
    private var colorScheme
    @Environment(\.accessibilityReduceMotion)
    private var reducesMotion
    private let content: RingShare
    private let tint: Color?
    private let name: String?
    private let onStage: Bool

    /// What VoiceOver calls a ring that stands alone for a wait, as it calls
    /// the spinner: *Loading*.
    public static var waitName: String {
        String(localized: "Loading", table: "Controls", bundle: .baeKit)
    }

    public init(
        _ content: RingShare,
        tint: Color? = nil,
        name: String? = nil,
        onStage: Bool = false
    ) {
        self.content = content
        self.tint = tint
        self.name = name
        self.onStage = onStage
    }

    public func makeNSView(context _: Context) -> ProgressRingNSView {
        let view = ProgressRingNSView(color: color)
        view.appearance = appearance
        view.reducesMotion = reducesMotion
        view.name = name
        view.show(content)
        return view
    }

    public func updateNSView(_ view: ProgressRingNSView, context _: Context) {
        view.color = color
        view.appearance = appearance
        view.reducesMotion = reducesMotion
        view.name = name
        view.show(content)
    }

    public static func dismantleNSView(
        _ view: ProgressRingNSView,
        coordinator _: ()
    ) {
        view.stopFollowing()
    }

    public func sizeThatFits(
        _: ProposedViewSize,
        nsView _: ProgressRingNSView,
        context _: Context
    ) -> CGSize? {
        CGSize(
            width: ProgressRingLayers.side,
            height: ProgressRingLayers.side
        )
    }

    private var color: NSColor {
        NSColor(tint ?? accent.color(in: onStage ? .dark : colorScheme))
    }

    /// The appearance the ring's track is drawn in: the window's, but on the
    /// stage.
    private var appearance: NSAppearance? {
        onStage ? NSAppearance(named: .darkAqua) : nil
    }
}
