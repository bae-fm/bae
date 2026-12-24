import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import SwiftUI

/// The playback bar's Play on control: a speaker glyph, accent while playing on a
/// receiver, that opens the receiver picker.
struct CastButton: View {
    @CountsBody(CastButton.self)
    private var countsBody

    @Environment(Cast.self)
    private var cast
    @Environment(CastStore.self)
    private var castStore
    @Environment(CastStart.self)
    private var start

    @State
    private var showPicker = false

    var body: some View {
        let castingName = castStore.castingDeviceName
        let active = castingName != nil
        return MacIconButton(
            symbol: active ? "hifispeaker.fill" : "hifispeaker",
            label: "Play on…",
            help: help(casting: castingName, connecting: start.connecting),
            active: active
        ) {
            showPicker.toggle()
        }
        .macPopover(isPresented: $showPicker, arrowEdge: .top) {
            MacCastPopover(
                receivers: castStore.receivers,
                listsNothing: castStore.listsNothing,
                endedFailure: castStore.endedFailure,
                onDisconnect: {
                    cast.stopCasting()
                    showPicker = false
                }
            )
        }
        // Discovery is not always-on: browse only while the picker is open.
        .onChange(of: showPicker) { _, isOpen in
            if isOpen {
                cast.startDiscovery(.picker)
            }
            else {
                cast.stopDiscovery(.picker)
            }
        }
        // The bar drops this control when casting turns off, taking an open
        // picker with it and leaving `showPicker` as it was. A cast still
        // connecting is the app's, not the picker's: core calls it off as
        // casting turns off.
        .onDisappear {
            cast.stopDiscovery(.picker)
        }
        .countsLayout(countsBody)
    }

    /// The receiver bae is connecting to, and what to do on it while its
    /// owner decides, else the one playing, else what the button does.
    private func help(casting: String?, connecting: CastStart.Connecting?)
        -> LocalizedStringKey
    {
        if let connecting {
            let name = connecting.receiver.name
            return connecting.ownerDeciding
                ? "Accept on \(name)…" : "Connecting to \(name)…"
        }
        if let casting {
            return "Playing on \(casting)"
        }
        return "Play on…"
    }
}

/// The device picker, headed Play on: why the last device stopped when its
/// link was lost, then each receiver once, the one cast to first with
/// Disconnect, the one the app's cast start is connecting to saying so on
/// its row.
struct MacCastPopover: View {
    @CountsBody(MacCastPopover.self)
    private var countsBody

    let receivers: [BridgeListedCastReceiver]
    /// Whether the picker lists nothing, as its own read says.
    let listsNothing: Bool
    let endedFailure: DisplayError?
    let onDisconnect: () -> Void

    @Environment(CastStart.self)
    private var start
    @Environment(\.dismiss)
    private var dismiss
    /// The start this popover began. It closes when that one connects, not
    /// when one an earlier popover began does.
    @State
    private var asked: CastStart.Attempt?

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.compact) {
            MacEyebrow("Play on")
                .padding([.top, .horizontal], ThemeSpace.group)
            if let endedFailure {
                MacNotice(error: endedFailure, tone: .warning)
                    .padding(.vertical, ThemeSpace.line)
                MacDivider()
            }
            if listsNothing {
                Text("No receivers found")
                    .themeText(.body)
                    .foregroundStyle(Theme.textSecondary)
                    .padding(.vertical, ThemeSpace.compact)
                    .padding(.horizontal, ThemeSpace.group)
            }
            else {
                MacCastRows(
                    place: .picker,
                    receivers: receivers,
                    connecting: { start.connecting },
                    onCast: { receiver in asked = start.cast(to: receiver) },
                    onDisconnect: onDisconnect
                )
            }
        }
        .padding(.top, ThemeSpace.compact)
        .padding(.horizontal, ThemeSpace.inline)
        .padding(.bottom, ThemeSpace.group)
        .frame(width: 260, alignment: .leading)
        .onChange(of: start.started) {
            if start.didStart(asked) {
                dismiss()
            }
        }
        .countsLayout(countsBody)
    }
}
