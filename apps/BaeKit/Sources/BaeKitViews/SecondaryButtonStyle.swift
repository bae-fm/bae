import BaeKit
import SwiftUI

/// The design's secondary button: the control fill (with a thin edge in
/// light, as macOS draws its push buttons) under
/// the primary text colour, as high as the control size says. Hover and
/// pressed lay the design's overlays over the fill.
public struct SecondaryButtonStyle: ButtonStyle {
    @Environment(\.controlSize)
    private var controlSize
    @Environment(\.colorScheme)
    private var colorScheme
    @Environment(\.isEnabled)
    private var isEnabled

    /// The edge a white button needs on a pale sheet; none in dark, where the
    /// fill is lighter than everything around it.
    private static let lightEdge = Color.black.opacity(0.12)

    /// The corner radius to draw with in place of the control size's own.
    private let cornerRadius: CGFloat?
    private let height: CGFloat?

    /// Whether the fill is the primary text colour at 12%, so the button
    /// reads on a filled notice of every tone.
    private let tinted: Bool

    public init(
        cornerRadius: CGFloat? = nil,
        height: CGFloat? = nil,
        tinted: Bool = false
    ) {
        self.cornerRadius = cornerRadius
        self.height = height
        self.tinted = tinted
    }

    public func makeBody(configuration: Configuration) -> some View {
        Face(
            label: configuration.label,
            height: height,
            cornerRadius: cornerRadius,
            tinted: tinted,
            size: controlSize
        )
        .macButtonStateLayers(
            shape,
            isPressed: configuration.isPressed,
            enabled: isEnabled
        )
        .overlay {
            shape.stroke(Self.lightEdge, lineWidth: 0.5)
                .opacity(colorScheme == .dark ? 0 : 1)
        }
        .contentShape(shape)
        .opacity(isEnabled ? 1 : ThemeOpacity.off)
    }

    private var shape: AnyShape {
        Self.shape(cornerRadius: cornerRadius, size: controlSize)
    }

    private static func shape(
        cornerRadius: CGFloat?,
        size: ControlSize
    ) -> AnyShape {
        if let cornerRadius {
            return AnyShape(RoundedRectangle(cornerRadius: cornerRadius))
        }
        return MacButtonMetrics(controlSize: size).shape
    }

    private struct Face: View {
        @CountsBody(Face.self)
        private var countsBody

        let label: ButtonStyleConfiguration.Label
        let height: CGFloat?
        let cornerRadius: CGFloat?
        let tinted: Bool
        let size: ControlSize

        var body: some View {
            let metrics = MacButtonMetrics(controlSize: size)
            label
                .buttonWords(size)
                .foregroundStyle(Theme.textPrimary)
                .padding(.horizontal, metrics.padding)
                .frame(height: height ?? metrics.height)
                .background(
                    fill,
                    in: SecondaryButtonStyle.shape(
                        cornerRadius: cornerRadius,
                        size: size
                    )
                )
                .countsLayout(countsBody)
        }

        private var fill: AnyShapeStyle {
            if tinted { return AnyShapeStyle(Theme.textPrimary.opacity(0.12)) }
            return AnyShapeStyle(Theme.control)
        }
    }
}
