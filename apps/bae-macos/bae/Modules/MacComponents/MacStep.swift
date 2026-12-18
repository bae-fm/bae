import AppKit
import BaeKit
import BaeKitViews
import SwiftUI

/// One step of creating, joining or adding a device, centred in the welcome
/// window: a headline, an optional line under it in secondary text, then the
/// step's own content (a field, a code) and its buttons in `MacStepActions`,
/// a section apart. The welcome window has no title bar text, so the headline
/// is the only place that says where you are.
public struct MacStep<Content: View>: View {
    @CountsBody(MacStep.self)
    private var countsBody

    let title: String
    let text: String?
    private let content: Content

    public init(
        _ title: String,
        text: String? = nil,
        @ViewBuilder content: () -> Content
    ) {
        self.title = title
        self.text = text
        self.content = content()
    }

    /// The widest the headline and its line grow.
    private static var headWidth: CGFloat { 440 }

    public var body: some View {
        VStack(spacing: ThemeSpace.section) {
            VStack(spacing: ThemeSpace.compact) {
                MacBalancedText(
                    text: title,
                    role: .title,
                    color: NSColor(Theme.textPrimary),
                    alignment: .center,
                    maxWidth: Self.headWidth,
                    balances: true
                )
                if let text {
                    MacBalancedText(
                        text: text,
                        role: .body,
                        color: NSColor(Theme.textSecondary),
                        alignment: .center,
                        maxWidth: Self.headWidth,
                        balances: false
                    )
                }
            }
            content
        }
        .padding(.top, 56)
        .padding([.horizontal, .bottom], ThemeSpace.page)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .countsLayout(countsBody)
    }
}

/// A step's buttons, side by side and centred under what they act on, the
/// default on the right: list it last.
public struct MacStepActions<Content: View>: View {
    @CountsBody(MacStepActions.self)
    private var countsBody

    private let content: Content

    public init(@ViewBuilder content: () -> Content) {
        self.content = content()
    }

    public var body: some View {
        HStack(spacing: ThemeSpace.related) {
            content
        }
        .countsLayout(countsBody)
    }
}
