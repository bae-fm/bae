import BaeKit
import BaeKitViews
import SwiftUI

/// What an `IosCastRow` shows.
public enum IosCastRowReceiver {
    /// A receiver: its name and kind. `active` is the receiver playing, and
    /// `waiting` the words of what bae waits on while it connects to it.
    case receiver(name: String, kind: BridgeRendererKind, active: Bool, waiting: Text?)
    /// No receiver yet: the list's own wait, in these words.
    case looking(Text)
}

/// How an `IosCastRow` ends.
public enum IosCastRowEnd {
    /// In the Play on sheet: a tap on a receiver plays on it, and the one
    /// playing ends in Disconnect.
    case picker(onPlay: () -> Void, onDisconnect: () -> Void)
    /// In the Playback settings: a tap on a receiver plays on it, and every
    /// row ends in More, named for its receiver (Options for Kitchen), whose
    /// menu holds Details… and, on the one playing, Disconnect.
    case menu(onPlay: () -> Void, onDetails: () -> Void, onDisconnect: () -> Void)
}

/// A receiver, in the Play on sheet and the Playback settings: its kind's
/// symbol, its name, and its kind under it (Chromecast, AirPlay, UPnP); or,
/// with no receiver, the list's own wait. The receiver playing says Playing
/// under its name in the accent, with the symbol in the accent. While bae
/// connects to a receiver or waits for its owner to accept, the words of the
/// wait stand in place of its kind, with a spinner before the row's end.
public struct IosCastRow: View {
    @CountsBody(IosCastRow.self)
    private var countsBody

    private let receiver: IosCastRowReceiver
    private let end: IosCastRowEnd

    public init(_ receiver: IosCastRowReceiver, end: IosCastRowEnd) {
        self.receiver = receiver
        self.end = end
    }

    public var body: some View {
        Group {
            switch receiver {
            case .looking(let words):
                IosSpinner(words)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .padding(.vertical, ThemeSpace.group)
                    .padding(.horizontal, ThemeSpace.edge)
            case .receiver(let name, let kind, let isActive, let waiting):
                row(name: name, kind: kind, active: isActive, waiting: waiting)
            }
        }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private func row(
        name: String,
        kind: BridgeRendererKind,
        active isActive: Bool,
        waiting: Text?
    ) -> some View {
        let label = HStack(spacing: ThemeSpace.group) {
            Image(systemName: Self.symbol(kind))
                .themeIcon(.large)
                .foregroundStyle(isActive ? Theme.accent : Theme.textSecondary)
                .frame(width: ThemeSize.lead)
                .accessibilityHidden(true)
            VStack(alignment: .leading, spacing: 0) {
                Text(verbatim: name)
                    .themeText(.body)
                    .foregroundStyle(Theme.textPrimary)
                    .lineLimit(1)
                Group {
                    if let waiting {
                        waiting.foregroundStyle(Theme.textSecondary)
                    }
                    else if isActive {
                        Text("Playing").foregroundStyle(Theme.accent)
                    }
                    else {
                        Text(verbatim: kind.productName).foregroundStyle(Theme.textSecondary)
                    }
                }
                .themeText(.detail)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .padding(.vertical, ThemeSpace.fieldInset)
        .padding(.leading, ThemeSpace.edge)
        .padding(.trailing, hasEnd(active: isActive) || waiting != nil ? 0 : ThemeSpace.edge)
        .frame(minHeight: ThemeSize.hitTarget)
        .contentShape(.rect)
        // A tap on a receiver not playing plays on it; the spinner and the
        // row's end stay elements of their own beside it.
        HStack(spacing: ThemeSpace.group) {
            if isActive {
                // One container, so that its texts are read before the end.
                label
                    .accessibilityElement(children: .contain)
                    .accessibilitySortPriority(2)
            }
            else {
                Button(action: onPlay) { label }
                    .buttonStyle(.plain)
                    .accessibilitySortPriority(2)
            }
            if waiting != nil {
                // Read after the words and before the end, as the board
                // lists them, though the end's frame starts higher.
                IosSpinner()
                    .accessibilitySortPriority(1)
            }
            trailing(name: name, active: isActive)
        }
        .padding(.trailing, hasEnd(active: isActive) || waiting != nil ? ThemeSpace.edge : 0)
        .accessibilityElement(children: .contain)
    }

    /// Whether the row ends in a control of its own.
    private func hasEnd(active isActive: Bool) -> Bool {
        switch end {
        case .picker: isActive
        case .menu: true
        }
    }

    @ViewBuilder
    private func trailing(name: String, active isActive: Bool) -> some View {
        switch end {
        case .picker(_, let onDisconnect):
            if isActive {
                IosButton(Text("Disconnect"), kind: .plain, action: onDisconnect)
            }
        case .menu(_, let onDetails, let onDisconnect):
            IosMoreMenu(label: Text("Options for \(name)")) {
                Button("Details…", action: onDetails)
                if isActive {
                    Button("Disconnect", action: onDisconnect)
                }
            }
        }
    }

    /// What a tap on a receiver not playing does: play on it.
    private var onPlay: () -> Void {
        switch end {
        case .picker(let onPlay, _), .menu(let onPlay, _, _): onPlay
        }
    }

    /// The SF Symbol of a receiver's kind.
    private static func symbol(_ kind: BridgeRendererKind) -> String {
        switch kind {
        case .cast: "hifispeaker"
        case .airPlay: "airplayvideo"
        case .dlna: "tv"
        }
    }
}
