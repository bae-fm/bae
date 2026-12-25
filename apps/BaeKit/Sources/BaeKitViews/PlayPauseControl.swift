import BaeKit
import SwiftUI

/// The play/pause toggle, shared by the now-playing bar and the queue. While
/// core loads a track it shows pause, and a press lands the load paused.
public struct PlayPauseControl: View {
    @CountsBody(PlayPauseControl.self)
    private var countsBody

    /// How the control is drawn.
    public enum Look {
        /// The glyph alone, in the colours of what contains it.
        case bare
        /// The queue's now-playing card: the glyph in secondary text on a
        /// rounded hover fill.
        case card
        /// The now-playing bar's: the glyph on a circle of the tile colour.
        case disc
    }

    public let isPlaying: Bool
    public let glyphFont: Font
    /// A fixed footprint for the glyph, which also pads the tappable region
    /// out past it. `nil` keeps the intrinsic size.
    public let targetSize: CGFloat?
    public let look: Look
    public let onToggle: () -> Void

    public init(
        isPlaying: Bool,
        glyphFont: Font,
        targetSize: CGFloat? = nil,
        look: Look = .bare,
        onToggle: @escaping () -> Void
    ) {
        self.isPlaying = isPlaying
        self.glyphFont = glyphFont
        self.targetSize = targetSize
        self.look = look
        self.onToggle = onToggle
    }

    public var body: some View {
        Group {
            switch look {
            case .bare:
                button
            case .disc:
                button
                    .background(Theme.tile, in: Circle())
            case .card:
                button
                    .foregroundStyle(Theme.textSecondary)
                    .background(
                        Theme.hover,
                        in: RoundedRectangle(cornerRadius: ThemeRadius.control)
                    )
            }
        }
        .countsLayout(countsBody)
    }

    private var button: some View {
        Button(action: onToggle) {
            Image(systemName: isPlaying ? "pause.fill" : "play.fill")
                .font(glyphFont)
                .frame(width: targetSize, height: targetSize)
                .contentShape(Rectangle())
        }
        .buttonStyle(look == .disc ? .accentRound : .accentPlain)
        .help(isPlaying ? "Pause" : "Play")
        .accessibilityLabel(isPlaying ? "Pause" : "Play")
    }
}
