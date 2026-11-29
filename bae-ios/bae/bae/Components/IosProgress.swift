import BaeKit
import SwiftUI

/// A wait as a bar: its `label` over a 4-point track, filled to `value` (0 to
/// 1), or a moving fill when the length is unknown. VoiceOver reads the
/// system's progress bar.
///
/// bae draws its own because the system's bar draws at another thickness and
/// has no moving fill for a wait of unknown length.
struct IosProgress: View {
    private let label: Text
    private let value: Double?

    /// The track's thickness.
    private static let thickness: CGFloat = 4

    /// A bar filled to `value`, from 0 to 1; nil is a wait of unknown
    /// length.
    init(_ label: Text, value: Double?) {
        self.label = label
        self.value = value
    }

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            label
                .themeText(.body)
                .foregroundStyle(Theme.textPrimary)
                .multilineTextAlignment(.leading)
            Track(value: value)
                .frame(height: Self.thickness)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .accessibilityRepresentation {
            if let value {
                ProgressView(value: value) { label }
            }
            else {
                ProgressView { label }
            }
        }
    }
}

/// The bar's track and fill. A wait of unknown length moves a fill 30% of
/// the track's width across it, start to end, every 1.4 seconds; with Reduce
/// Motion on, the fill stays still.
private struct Track: View {
    let value: Double?

    @Environment(\.accessibilityReduceMotion)
    private var reduceMotion
    @State
    private var isMoving = false

    private static let movingWidth = 0.3
    /// Where the still fill starts with Reduce Motion on, as the board's
    /// does.
    private static let stillStart = 0.38
    private static let movingDuration = 1.4

    var body: some View {
        GeometryReader { track in
            let width = track.size.width
            let shape = RoundedRectangle(cornerRadius: ThemeRadius.bar)
            ZStack(alignment: .leading) {
                shape.fill(Theme.hairline)
                if let value {
                    shape.fill(Theme.accent)
                        .frame(width: width * value)
                }
                else {
                    shape.fill(Theme.accent)
                        .frame(width: width * Self.movingWidth)
                        .offset(x: width * start)
                }
            }
            .clipShape(shape)
        }
        .onChange(of: value == nil, initial: true) { _, isUnknown in
            guard isUnknown, !reduceMotion else {
                isMoving = false
                return
            }
            withAnimation(
                .easeInOut(duration: Self.movingDuration)
                    .repeatForever(autoreverses: false)
            ) {
                isMoving = true
            }
        }
    }

    /// The moving fill's start, as a share of the track's width.
    private var start: Double {
        if reduceMotion { return Self.stillStart }
        return isMoving ? 1 : -Self.movingWidth
    }
}
