import BaeKit
import BaeKitViews
import SwiftUI

/// A grey bar where a line of text will be, or with a `radius` of a picture's
/// corners, a grey square where a picture will be.
public struct MacPlaceholderLine: View {
    @CountsBody(MacPlaceholderLine.self)
    private var countsBody

    let width: CGFloat
    let height: CGFloat
    var radius = ThemeRadius.bar

    public init(
        width: CGFloat,
        height: CGFloat,
        radius: CGFloat = ThemeRadius.bar
    ) {
        self.width = width
        self.height = height
        self.radius = radius
    }

    public var body: some View {
        RoundedRectangle(cornerRadius: radius)
            .fill(Theme.missingArt)
            .frame(width: width, height: height)
            .countsLayout(countsBody)
    }
}
