import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import SwiftUI

/// The rows of a receiver list, wherever bae lists them: the one playback is
/// cast to first, then the rest, the receiver of the cast `connecting` reads
/// saying so on its row.
public struct MacCastRows: View {
    @CountsBody(MacCastRows.self)
    private var countsBody

    let place: MacCastRow.Place
    let receivers: [BridgeListedCastReceiver]
    let connecting: () -> CastStart.Connecting?
    let onCast: (BridgeCastReceiver) -> Void
    let onDisconnect: () -> Void

    public init(
        place: MacCastRow.Place,
        receivers: [BridgeListedCastReceiver],
        connecting: @escaping () -> CastStart.Connecting?,
        onCast: @escaping (BridgeCastReceiver) -> Void,
        onDisconnect: @escaping () -> Void
    ) {
        self.place = place
        self.receivers = receivers
        self.connecting = connecting
        self.onCast = onCast
        self.onDisconnect = onDisconnect
    }

    public var body: some View {
        ForEach(receivers, id: \.receiver.id) { listed in
            MacCastRow(
                receiver: listed.receiver,
                role: listed.isCasting
                    ? .casting(onDisconnect: onDisconnect)
                    : .found(
                        wait: { wait(on: listed.receiver) },
                        onCast: { onCast(listed.receiver) }
                    ),
                place: place
            )
        }
        .countsLayout(countsBody)
    }

    /// What the row of `receiver` waits on, when the cast connecting is to
    /// it.
    private func wait(on receiver: BridgeCastReceiver) -> MacCastRow.Wait? {
        guard let connecting = connecting(),
            connecting.receiver.id == receiver.id
        else {
            return nil
        }
        return connecting.ownerDeciding ? .ownerDeciding : .connecting
    }
}

/// A receiver, wherever bae lists them: the Play on popover and Settings →
/// Playback. Its kind's glyph, its name, then its kind under it; the receiver
/// playing says "Playing" in the accent instead. In the popover it ends in
/// Disconnect; in the Playback settings every row ends in a ⋯ menu holding
/// Details and, on the receiver playing, Disconnect. Any other row plays on
/// its receiver when clicked. While bae connects to the receiver, the row
/// says what it waits on in italic in place of its kind, with a spinner at
/// its end, until playback is on it.
public struct MacCastRow: View {
    @CountsBody(MacCastRow.self)
    private var countsBody

    /// Where receivers are listed, which decides how a row ends.
    public enum Place {
        /// The Play on popover, opened to pick a receiver or stop.
        case picker
        /// Settings → Playback.
        case page
    }

    /// Where the row's receiver stands in the list, and what the row offers.
    enum Role {
        /// Playback is on it; the row offers Disconnect.
        case casting(onDisconnect: () -> Void)
        /// Discovery found it; clicking the row plays on it. While bae
        /// connects to it, the row says what bae waits on, which `wait` reads.
        case found(wait: () -> Wait?, onCast: () -> Void)
    }

    /// What bae waits on while it connects to the row's receiver.
    enum Wait {
        /// The receiver to answer.
        case connecting
        /// The receiver's owner to accept bae on it: an AirPlay 2 receiver
        /// has held bae's request for five seconds.
        case ownerDeciding
    }

    let receiver: BridgeCastReceiver
    let role: Role
    let place: Place

    @State
    private var showsDetails = false

    public var body: some View {
        Group {
            switch role {
            case .casting:
                ownOrder(item)
            case .found(let wait, let onCast):
                switch place {
                case .picker:
                    Button(action: onCast) {
                        item.contentShape(Rectangle())
                    }
                    .buttonStyle(.accentPlain)
                    // Named as macOS names a row button: its name and its second
                    // line, without the spinner of a wait.
                    .accessibilityLabel(buttonName(waitingOn: wait()))
                case .page:
                    // The row holds the ⋯ menu, which a button around the row
                    // would take in as part of its own label.
                    ownOrder(item)
                        .contentShape(Rectangle())
                        .onTapGesture(perform: onCast)
                        .accessibilityAction(named: Text("Play on"), onCast)
                }
            }
        }
        .countsLayout(countsBody)
    }

    /// Whether the row's elements are read on their own, and not as a
    /// button's label.
    private var readsOwnElements: Bool {
        if case .found = role, place == .picker {
            false
        }
        else {
            true
        }
    }

    /// The row read in its own order: name, kind, then what ends it. The
    /// end sits centred on the two lines, and VoiceOver orders a window's
    /// elements by where they are, so it would read the end between them.
    private func ownOrder(_ row: some View) -> some View {
        row.accessibilityElement(children: .contain)
    }

    private var casting: Bool {
        if case .casting = role {
            true
        }
        else {
            false
        }
    }

    private var item: some View {
        MacItem(centered: true, wide: true) {
            Image(systemName: receiver.kind.symbol)
                .themeIcon(.medium)
                .foregroundStyle(
                    casting ? Theme.accent : Theme.textSecondary
                )
                .accessibilityHidden(true)
        } content: {
            VStack(alignment: .leading, spacing: 0) {
                Text(verbatim: receiver.name)
                    .themeText(.rowTitle)
                    .lineLimit(2)
                    .truncationMode(.tail)
                switch role {
                case .casting:
                    Text(
                        LocalizedStringResource(
                            "cast.receiver.playing",
                            defaultValue: "Playing",
                            comment:
                                "Under the name of the receiver playback is on, in the Play on popover and the Playback settings."
                        )
                    )
                    .themeText(.detail)
                    .foregroundStyle(Theme.accent)
                case .found(let wait, _):
                    FoundReceiverLine(receiver: receiver, wait: wait)
                }
            }
            // Read before the row's end in a row read in its own order.
            .accessibilitySortPriority(readsOwnElements ? 1 : 0)
        } trail: {
            if case .found(let wait, _) = role {
                CastWaitSpinner(wait: wait)
            }
            switch place {
            case .picker:
                if case .casting(let onDisconnect) = role {
                    MacButton(
                        "Disconnect",
                        kind: .borderless,
                        action: onDisconnect
                    )
                    .small()
                    .accent()
                }
            case .page:
                MacMoreMenu {
                    MacMenuItem("Details…") { showsDetails = true }
                    if case .casting(let onDisconnect) = role {
                        MacMenuItem("Disconnect", action: onDisconnect)
                    }
                }
                .macPopover(isPresented: $showsDetails, arrowEdge: .bottom) {
                    CastReceiverDetails(receiver: receiver)
                }
            }
        }
        .padding(.vertical, rowPadding)
        .padding(.horizontal, rowInset)
    }

    /// The name VoiceOver reads for a row the person clicks to play on: the
    /// receiver's name and its second line, what bae waits on or its kind.
    private func buttonName(waitingOn wait: Wait?) -> Text {
        let line = wait?.words(for: receiver) ?? receiver.kind.productName
        return Text(
            LocalizedStringResource(
                "cast.receiver.button",
                defaultValue: "\(receiver.name), \(line)",
                comment:
                    "VoiceOver's name for a receiver's row in the Play on popover: the receiver's name, then the line under it (its kind, or what bae waits on while it connects)."
            )
        )
    }

    /// The room beside a row's glyph and Disconnect: the picker's rows sit in
    /// from the popover's padding; a settings box insets its own.
    private var rowInset: CGFloat {
        switch place {
        case .picker: ThemeSpace.group
        case .page: 0
        }
    }

    /// The space over and under a row's two lines: the picker's list gives
    /// none of its own; a settings box's rows already have theirs.
    private var rowPadding: CGFloat {
        switch place {
        case .picker: ThemeSpace.related + ThemeSpace.line
        case .page: 0
        }
    }
}

extension MacCastRow.Wait {
    /// The words under `receiver`'s name.
    fileprivate func words(for receiver: BridgeCastReceiver) -> String {
        switch self {
        case .connecting:
            String(
                localized: LocalizedStringResource(
                    "cast.receiver.connecting",
                    defaultValue: "Connecting…",
                    comment:
                        "Under a receiver's name in the Play on popover and the Playback settings, in place of its kind, while bae connects to it."
                )
            )
        case .ownerDeciding:
            String(
                localized: "Accept on \(receiver.name)…",
                comment:
                    "Under a receiver's name in the Play on popover and the Playback settings, and the Play on button's tooltip, once the receiver has held bae's request for five seconds: its owner may have to accept bae on it. The argument is the receiver's name."
            )
        }
    }
}

/// The line under the name of a receiver discovery found: its kind, or while
/// bae connects to it, what bae waits on. The line reads the wait itself, so a
/// row that shows Playing, which has no such line, draws nothing as the
/// connection ends.
private struct FoundReceiverLine: View {
    @CountsBody(FoundReceiverLine.self)
    private var countsBody

    let receiver: BridgeCastReceiver
    let wait: () -> MacCastRow.Wait?

    var body: some View {
        Group {
            if let wait = wait() {
                Text(verbatim: wait.words(for: receiver))
                    .themeText(.detail)
                    .italic()
            }
            else {
                Text(verbatim: receiver.kind.productName)
                    .themeText(.detail)
            }
        }
        .foregroundStyle(Theme.textSecondary)
        .countsLayout(countsBody)
    }
}

/// The spinner at the end of a found receiver's row while bae connects to it.
private struct CastWaitSpinner: View {
    @CountsBody(CastWaitSpinner.self)
    private var countsBody

    let wait: () -> MacCastRow.Wait?

    var body: some View {
        Group {
            if wait() != nil {
                MacSpinner()
            }
        }
        .countsLayout(countsBody)
    }
}
