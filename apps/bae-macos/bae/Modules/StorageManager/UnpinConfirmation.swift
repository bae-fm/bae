import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

/// The releases an Unpin alert is asking about.
public struct PendingUnpin: Equatable {
    /// How the alert names the releases it asks about.
    public enum Naming: Equatable {
        /// One release, by its album's title.
        case release(title: String)
        /// Several releases, as many as core counted.
        case releases(count: Int64)
    }

    let releaseIds: [String]
    let naming: Naming

    public init(
        releaseIds: [String],
        naming: Naming
    ) {
        self.releaseIds = releaseIds
        self.naming = naming
    }

    var alertTitle: String {
        switch naming {
        case .release(let title):
            String(localized: "Unpin \(title)?")
        case .releases(let count):
            String(localized: "Unpin \(count) releases?")
        }
    }

    /// What the alert says of the releases, in a library kept at `home`. The
    /// Mac that keeps the library pins none.
    func alertMessage(home: LibraryHome) -> String {
        switch (naming, home) {
        case (.release, .computer(let name)):
            String(
                localized:
                    "bae will remove its files from this Mac now. The release stays on \(name) and plays from there while it answers."
            )
        case (.releases, .computer(let name)):
            String(
                localized:
                    "bae will remove their files from this Mac now. The releases stay on \(name) and play from there while it answers."
            )
        case (.release, _):
            String(
                localized:
                    "bae will remove its files from this Mac now. The release stays in the cloud and plays from there while you are online."
            )
        case (.releases, _):
            String(
                localized:
                    "bae will remove their files from this Mac now. The releases stay in the cloud and play from there while you are online."
            )
        }
    }
}

/// The alert that asks before Unpin removes releases' files from this Mac,
/// with a box that stops it asking. It shows while `pending` names releases;
/// either button clears `pending`, and `onAnswer` hears how it closed.
struct UnpinConfirmation: ViewModifier {
    @Environment(\.libraryHome)
    private var home

    @Binding
    var pending: PendingUnpin?
    let onAnswer: (PendingUnpin, UnpinAsk.Answer) -> Void

    /// The suppression box, which the alert writes whichever button closes it;
    /// the Unpin button reads it and Cancel ignores it.
    @State
    private var dontShowAgain = false

    func body(content: Content) -> some View {
        content
            .macAlert(
                item: Binding(
                    get: { pending },
                    set: { presented in
                        if presented == nil {
                            pending = nil
                            dontShowAgain = false
                        }
                    }
                )
            ) { pending in
                Self.alert(
                    for: pending,
                    home: home,
                    dontShowAgain: $dontShowAgain,
                    onAnswer: { onAnswer(pending, $0) }
                )
            }
    }

    /// The alert for `pending`, in a library kept at `home`. Unpin answers `.unpin` with the box as it
    /// stands; Cancel answers `.cancel`.
    static func alert(
        for pending: PendingUnpin,
        home: LibraryHome,
        dontShowAgain: Binding<Bool>,
        onAnswer: @escaping @MainActor (UnpinAsk.Answer) -> Void
    ) -> (MacAlertWords, [MacAlertButton]) {
        (
            MacAlertWords(
                pending.alertTitle,
                message: pending.alertMessage(home: home),
                suppression: MacAlertWords.Suppression(
                    String(localized: "Do not show this again"),
                    isOn: dontShowAgain
                )
            ),
            [
                MacAlertButton(String(localized: "Unpin")) {
                    onAnswer(.unpin(dontShowAgain: dontShowAgain.wrappedValue))
                },
                MacAlertButton(String(localized: "Cancel"), role: .cancel) {
                    onAnswer(.cancel)
                },
            ]
        )
    }
}

extension View {
    /// Ask before Unpin removes the releases `pending` names; see
    /// `UnpinConfirmation`.
    public func unpinConfirmation(
        pending: Binding<PendingUnpin?>,
        onAnswer: @escaping (PendingUnpin, UnpinAsk.Answer) -> Void
    ) -> some View {
        modifier(UnpinConfirmation(pending: pending, onAnswer: onAnswer))
    }
}
