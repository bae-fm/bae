import BaeKit
import BaeKitViews
import SwiftUI
import UIKit

/// An inset list of `IosRow`s and `IosTextField`s on the grouped background,
/// its corners rounded, with no line between its rows.
///
/// bae draws its own because the system's inset grouped list rounds its
/// corners wider than the design system's card, and is a scroll view of its
/// own where a screen's lists share one.
public struct IosList<Content: View>: View {
    @CountsBody(IosList.self)
    private var countsBody

    private let content: Content

    public init(@ViewBuilder content: () -> Content) {
        self.content = content()
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            content
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(Theme.surface)
        .clipShape(.rect(cornerRadius: ThemeRadius.card))
        .countsLayout(countsBody)
    }
}

#if DEBUG
/// Gives hosted tests the drop action that a list registers with SwiftUI.
public struct IosListDropInput: UIViewRepresentable {
    private let move: ((IndexSet, Int) -> Void)?

    public init(move: ((IndexSet, Int) -> Void)?) {
        self.move = move
    }

    public func makeUIView(context: Context) -> Target {
        let target = Target()
        target.isUserInteractionEnabled = false
        target.accessibilityElementsHidden = true
        return target
    }

    public func updateUIView(_ target: Target, context: Context) {
        target.move = move
    }

    public final class Target: UIView {
        public fileprivate(set) var move: ((IndexSet, Int) -> Void)?
    }
}
#endif
