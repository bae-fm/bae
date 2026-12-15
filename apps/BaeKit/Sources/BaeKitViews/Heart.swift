import BaeKit
import SwiftUI

/// A rating in a library whose rating system is Heart, read-only: one heart,
/// filled in the accent when `on` (the person gave three stars or more), an
/// outline otherwise.
public struct Heart: View {
    @CountsBody(Heart.self)
    private var countsBody

    private let on: Bool
    private let size: CGFloat

    public init(on: Bool = false, size: CGFloat) {
        self.on = on
        self.size = size
    }

    public var body: some View {
        Image(systemName: on ? "heart.fill" : "heart")
            .font(.system(size: size))
            .foregroundStyle(on ? Theme.accent : Theme.hairlineStrong)
            .frame(width: size, height: size)
            .accessibilityElement(children: .ignore)
            .accessibilityLabel(String(localized: "Hearted"))
            .accessibilityAddTraits(.isImage)
            .accessibilityHidden(!on)
            .countsLayout(countsBody)
    }
}
