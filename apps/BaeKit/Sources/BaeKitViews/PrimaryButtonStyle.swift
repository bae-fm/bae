import BaeKit
import SwiftUI

extension View {
    /// A small button's words are 11 points, as the design draws them; a
    /// button of another size takes the words' font from where it sits.
    @ViewBuilder
    func buttonWords(_ size: ControlSize) -> some View {
        switch size {
        case .mini, .small: themeText(.cell)
        default: self
        }
    }
}

/// The design's primary button: the palette's readable fill under white
/// words, as high as the control size says. Hover and pressed lay the
/// design's overlays over the fill, and off dims the button as one piece.
public struct PrimaryButtonStyle: ButtonStyle {
    @Environment(\.accentChoice)
    private var accent
    @Environment(\.controlSize)
    private var controlSize
    @Environment(\.isEnabled)
    private var isEnabled

    public init() {}

    public func makeBody(configuration: Configuration) -> some View {
        let metrics = MacButtonMetrics(controlSize: controlSize)
        Face(
            label: configuration.label,
            metrics: metrics
        )
        .background(accent.buttonColor, in: metrics.shape)
        .macButtonStateLayers(
            metrics.shape,
            isPressed: configuration.isPressed,
            enabled: isEnabled
        )
        .contentShape(metrics.shape)
        .compositingGroup()
        .opacity(isEnabled ? 1 : ThemeOpacity.off)
    }

    private struct Face: View {
        @CountsBody(Face.self)
        private var countsBody

        let label: ButtonStyleConfiguration.Label
        let metrics: MacButtonMetrics

        var body: some View {
            label
                .buttonWords(metrics.controlSize)
                .foregroundStyle(Theme.onFill)
                .padding(.horizontal, metrics.padding)
                .frame(height: metrics.height)
                .countsLayout(countsBody)
        }
    }
}
