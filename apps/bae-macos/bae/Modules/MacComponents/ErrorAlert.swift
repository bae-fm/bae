import AppKit
import BaeKit
import BaeKitServices
import BaeKitViews
import MacServices
import SwiftUI

private struct ErrorAlert: View {
    @CountsBody(ErrorAlert.self)
    private var countsBody

    let uiStore: UiStore
    let window: ErrorAlertWindow

    var body: some View {
        Color.clear
            .allowsHitTesting(false)
            .macAlert(
                item: uiStore.error(in: window),
                replacingIn: uiStore.errorAlertGroup,
                dismiss: uiStore.dismissError
            ) { shown in
                ErrorAlertContent.alert(
                    title: shown.title ?? String(localized: "Error"),
                    error: shown.error
                )
            }
            .onAppear { uiStore.placePendingAlerts() }
            .onReceive(
                NotificationCenter.default.publisher(
                    for: NSWindow.didBecomeKeyNotification
                )
            ) { _ in uiStore.placePendingAlerts() }
            .countsLayout(countsBody)
    }
}

/// The app's cut-off question, in the window the store asks it in.
private struct CutOffQuestionAlert: View {
    @CountsBody(CutOffQuestionAlert.self)
    private var countsBody

    let uiStore: UiStore
    let window: ErrorAlertWindow

    var body: some View {
        Color.clear
            .allowsHitTesting(false)
            .macAlert(
                item: uiStore.cutOffQuestion(in: window),
                replacingIn: uiStore.cutOffAlertGroup,
                dismiss: uiStore.dismissCutOffQuestion
            ) { question in
                CutOffAlerts.alert(
                    for: question.step,
                    confirm: question.confirm
                )
            }
            .countsLayout(countsBody)
    }
}

/// `playbackFailureAlert`'s host. SwiftUI reads a `Binding(get:set:)` as it
/// is built, so this view builds it, and a failure runs this body again and
/// not the one of the view the alert is on.
private struct PlaybackFailureAlert: View {
    @CountsBody(PlaybackFailureAlert.self)
    private var countsBody

    let playbackStore: PlaybackStore
    let pairAgain: @MainActor (BridgeCastReceiver) -> Void
    let dismiss: @MainActor () -> Void

    var body: some View {
        Color.clear
            .allowsHitTesting(false)
            .macAlert(
                item: Binding(
                    get: {
                        playbackStore.failure.map { failure in
                            (failure, DisplayError(failure))
                        }
                    },
                    set: { if $0 == nil { dismiss() } }
                )
            ) { shown in
                let (failure, error) = shown
                if case .audioOutput(.airPlayPairingLost(let receiver)) =
                    failure
                {
                    return CastAlertContent.pairingLost(error: error) {
                        pairAgain(receiver)
                    }
                }
                return ErrorAlertContent.alert(
                    title: String(localized: "Error"),
                    error: error
                )
            }
            .countsLayout(countsBody)
    }
}

/// `castRefusalAlert`'s host, which reads the refusal in its own body as
/// `PlaybackFailureAlert` reads the failure.
private struct CastRefusalAlert: View {
    @CountsBody(CastRefusalAlert.self)
    private var countsBody

    let castStart: CastStart

    var body: some View {
        Color.clear
            .allowsHitTesting(false)
            .macAlert(
                item: Binding(
                    get: { castStart.refusal },
                    set: { if $0 == nil { castStart.dismissRefusal() } }
                )
            ) { refusal in
                CastAlertContent.refused(
                    by: refusal.receiver,
                    error: refusal.error
                )
            }
            .countsLayout(countsBody)
    }
}

/// Makes each copy button under it say on `window`'s error alert that its text
/// was not copied. A modifier and not a `transformEnvironment`, which makes a
/// new action on every change of the environment and so redraws each view that
/// reads it.
private struct RefusedCopyErrors: ViewModifier {
    let uiStore: UiStore
    let window: ErrorAlertWindow
    @Environment(\.copyText)
    private var copyText

    func body(content: Content) -> some View {
        content.environment(
            \.copyText,
            copyText.reportingRefusal {
                uiStore.showError(.copyRefused, in: window)
            }
        )
    }
}

extension View {
    /// Hosts the app's own alerts in this window: the shared error alert when
    /// the error belongs to it, and the cut-off questions asked in it. The
    /// shared error alert also says when a copy button in this window, or in a
    /// layer over it, could not copy its text.
    public func errorAlert(_ uiStore: UiStore, in window: ErrorAlertWindow)
        -> some View
    {
        background { ErrorAlert(uiStore: uiStore, window: window) }
            .background {
                CutOffQuestionAlert(uiStore: uiStore, window: window)
            }
            .layerEnvironment {
                $0.modifier(
                    RefusedCopyErrors(uiStore: uiStore, window: window)
                )
            }
    }

    /// Shows an alert for why playback last failed while
    /// `PlaybackStore.failure` is set, on any screen. A later failure replaces
    /// the one shown. An AirPlay receiver that no longer accepts this device
    /// gets Could not play on the receiver with Pair again…, which calls
    /// `pairAgain` with the receiver; any other failure gets the shared Error
    /// alert. Each button calls `dismiss`, which asks core to clear the
    /// failure, and the alert closes when `PlaybackStore.failure` is `nil`
    /// again.
    public func playbackFailureAlert(
        _ playbackStore: PlaybackStore,
        pairAgain: @escaping @MainActor (BridgeCastReceiver) -> Void,
        dismiss: @escaping @MainActor () -> Void
    ) -> some View {
        background {
            PlaybackFailureAlert(
                playbackStore: playbackStore,
                pairAgain: pairAgain,
                dismiss: dismiss
            )
        }
    }

    /// Shows why the receiver of the last cast refused it, titled with the
    /// receiver's name, until the person dismisses it or casts again.
    public func castRefusalAlert(_ castStart: CastStart) -> some View {
        background { CastRefusalAlert(castStart: castStart) }
    }

    /// An alert titled `title` for whichever failure `error` holds, shaped like
    /// the shared one: core's line, the concrete fault under it, and "Copy
    /// details" for the whole chain. Dismissing it clears `error`.
    public func errorAlert(
        _ title: LocalizedStringResource,
        error: Binding<DisplayError?>
    ) -> some View {
        macAlert(item: error) { error in
            ErrorAlertContent.alert(
                title: String(localized: title),
                error: error
            )
        }
    }
}

/// What the alert for a failure says: core's line, the concrete fault under it
/// when there is one, and OK with Copy details for the whole chain.
enum ErrorAlertContent {
    static func alert(
        title: String,
        error: DisplayError
    ) -> (MacAlertWords, [MacAlertButton]) {
        var buttons = [MacAlertButton(String(localized: "OK"))]
        if let detail = error.detail {
            buttons.append(
                MacAlertButton(String(localized: "Copy details")) {
                    // This button confirms no copy, and its alert is closed
                    // by now, so the person could not try again.
                    _ = Pasteboard.copy(detail)
                }
            )
        }
        // Verbatim: both halves are already resolved — core's localized line
        // and its untranslated fault — so this is a join, not prose for a
        // translator.
        let message =
            error.detailSummary.map { "\(error.line)\n\n\($0)" }
            ?? error.line
        return (
            MacAlertWords(title, message: message, statesFailure: true),
            buttons
        )
    }
}

/// What the alerts for a cast that failed say.
enum CastAlertContent {
    /// A receiver refused the cast: titled with its name, over core's line.
    static func refused(
        by receiver: String,
        error: DisplayError
    ) -> (MacAlertWords, [MacAlertButton]) {
        ErrorAlertContent.alert(
            title: String(localized: "Could not play on \(receiver)"),
            error: error
        )
    }

    /// The AirPlay receiver playback was on no longer accepts this device:
    /// core's line, with Pair again…, which runs `pairAgain`, and Cancel.
    static func pairingLost(
        error: DisplayError,
        pairAgain: @escaping @MainActor () -> Void
    ) -> (MacAlertWords, [MacAlertButton]) {
        (
            MacAlertWords(
                String(localized: "Could not play on the receiver"),
                message: error.line,
                statesFailure: true
            ),
            [
                MacAlertButton(
                    String(localized: "Pair again…"),
                    action: pairAgain
                ),
                MacAlertButton(String(localized: "Cancel"), role: .cancel),
            ]
        )
    }
}
