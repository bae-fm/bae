import BaeKit
import SwiftUI

/// A rounded face (in the elevated surface unless `fill` says otherwise) with
/// its shadow below it.
public struct ShadowedFace: View {
    @CountsBody(ShadowedFace.self)
    private var countsBody

    private let cornerRadius: CGFloat
    private let blur: CGFloat
    private let offset: CGFloat
    private let fill: AnyShapeStyle

    /// `blur` and `offset` are the board's `box-shadow` blur and its distance
    /// below the face.
    public init(
        cornerRadius: CGFloat,
        blur: CGFloat,
        offset: CGFloat,
        fill: AnyShapeStyle = AnyShapeStyle(Theme.surfaceElevated)
    ) {
        self.cornerRadius = cornerRadius
        self.blur = blur
        self.offset = offset
        self.fill = fill
    }

    /// How far the shadow reaches beyond the face on its widest side.
    public nonisolated static func shadowRoom(blur: CGFloat, offset: CGFloat)
        -> CGFloat
    {
        2 * blur + offset
    }

    /// A CSS blur of B is a Gaussian of deviation B / 2. SwiftUI's shadow
    /// radius is the Gaussian's deviation itself, so the radius is B / 2.
    public var body: some View {
        RoundedRectangle(cornerRadius: cornerRadius)
            .fill(fill)
            .shadow(
                color: Theme.shadow,
                radius: blur / 2,
                y: offset
            )
            .countsLayout(countsBody)
    }
}
