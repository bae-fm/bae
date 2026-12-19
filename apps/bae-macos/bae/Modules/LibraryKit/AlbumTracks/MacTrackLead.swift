import AppKit
import BaeKit
import BaeKitViews
import Combine
import SwiftUI

/// A track row's lead, before the title: the track's number at rest, Play
/// under the pointer (Pause on the current track while it plays), and the
/// speaker, in the accent colour, on the current track, which VoiceOver reads
/// as Paused while the track is paused.
public struct MacTrackLead: View {
    @CountsBody(MacTrackLead.self)
    private var countsBody

    let text: String
    /// What playback does with the track, on the current track's row; `nil`
    /// on every other row.
    let current: BridgeCurrentTrackState?
    /// Whether the pointer is over the row.
    let hover: Bool
    /// The lead's width, which the track list sets to the widest number.
    let width: CGFloat
    let onPlay: () -> Void
    let onTogglePlayPause: () -> Void

    /// The lead reads first in its row. Each piece carries the priority, since
    /// one on the lead as a whole makes VoiceOver give each piece the lead's
    /// own box.
    static let sortPriority: Double = 4

    /// A track's position as the track list draws it, on one line.
    private static func number(_ text: String) -> some View {
        Text(text)
            .themeText(.detail)
            .monospacedDigit()
            .lineLimit(1)
            .fixedSize()
    }

    /// The width of the widest of `texts` drawn as `number`: the width of
    /// the leads' number column.
    public static func widestNumber(of texts: [String]) -> CGFloat {
        texts.reduce(0) { max($0, numberWidth($1)) }
    }

    /// The width of `text` drawn as `number`, which SwiftUI lays out once
    /// for each text: a text's width never changes while the app runs.
    private static func numberWidth(_ text: String) -> CGFloat {
        if let width = numberWidths[text] { return width }
        let width = NSHostingView(rootView: number(text)).fittingSize.width
        numberWidths[text] = width
        return width
    }

    private static var numberWidths: [String: CGFloat] = [:]

    public var body: some View {
        let isCurrent = current != nil
        let isCurrentPlaying = current.drawnOnMac == .playing
        // Every state stays in the layout, opacity-toggled, so the row's size
        // never changes.
        ZStack(alignment: .trailing) {
            Self.number(text)
                .foregroundStyle(Theme.textTertiary)
                .opacity(!isCurrent && !hover ? 1 : 0)
                .accessibilitySortPriority(Self.sortPriority)

            Button(action: isCurrent ? onTogglePlayPause : onPlay) {
                Image(
                    systemName: isCurrentPlaying
                        ? "pause.fill" : "play.fill"
                )
                .themeIcon(.medium)
            }
            .buttonStyle(.accentPlain)
            .opacity(hover ? 1 : 0)
            .allowsHitTesting(hover)
            .accessibilitySortPriority(Self.sortPriority)

            Image(systemName: "speaker.wave.2.fill")
                .themeIcon(.small)
                .foregroundStyle(Theme.accent)
                .opacity(isCurrent && !hover ? 1 : 0)
                .accessibilityLabel(
                    current == .paused ? "Paused" : "Now playing"
                )
                // Under the pointer the button takes the speaker's place.
                .accessibilityHidden(!isCurrent || hover)
                .accessibilitySortPriority(Self.sortPriority)
        }
        // The Play icon is wider than a one-digit number's column: the extra
        // width hangs to the left, so the number ends where the column ends.
        .frame(width: width, alignment: .trailing)
        .countsLayout(countsBody)
    }
}

extension BridgeCurrentTrackState? {
    /// The mark the Mac draws for the state: a track that loads draws as
    /// playing, as the transport does through a track change, so a row draws
    /// the same before and after its track starts.
    public var drawnOnMac: BridgeCurrentTrackState? {
        self == .loading ? .playing : self
    }
}
