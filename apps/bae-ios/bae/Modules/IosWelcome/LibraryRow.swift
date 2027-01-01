import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import SwiftUI

/// What a library's row offers beyond opening it: Details…, for a library
/// that opens, and Remove….
@MainActor
public struct LibraryRowActions {
    let removal: ClosedLibraryRemoval
    let onOpen: (BridgeLibrary) -> Void
    let onDetails: (BridgeLibrary) -> Void
    let onRemove: (BridgeLibrary) -> Void

    public init(
        removal: ClosedLibraryRemoval,
        onOpen: @escaping (BridgeLibrary) -> Void,
        onDetails: @escaping (BridgeLibrary) -> Void,
        onRemove: @escaping (BridgeLibrary) -> Void
    ) {
        self.removal = removal
        self.onOpen = onOpen
        self.onDetails = onDetails
        self.onRemove = onRemove
    }
}

/// One library on this iPhone: its name, storage or error, and the actions
/// available before a removal starts.
public struct LibraryRow: View, Equatable {
    @CountsBody(LibraryRow.self)
    private var countsBody

    private let library: BridgeLibrary
    private let subtitle: Text?
    private let actions: LibraryRowActions

    /// The row is disabled while another library is busy. The busy library
    /// shows its progress in place of the title's actions.
    public static func presenting(
        library: BridgeLibrary,
        subtitle: Text? = nil,
        removals: LibraryRemovals,
        actions: LibraryRowActions
    ) -> some View {
        LibraryRow(library: library, subtitle: subtitle, actions: actions)
            .equatable()
            .modifier(LibraryActionAvailability(removals: removals, action: .library(library)))
    }

    /// The action handlers refer to the same screen while its removal model
    /// stays the same. The full record matters because the actions use it.
    public nonisolated static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.library == rhs.library && lhs.subtitle == rhs.subtitle
            && lhs.actions.removal === rhs.actions.removal
    }

    /// Red for what went wrong. A library whose name can't be read shows its
    /// id there, which is no error message.
    static func stateTone(_ state: BridgeLibraryState) -> StatusTone? {
        switch state {
        case .openable, .nameUnreadable: nil
        case .unreadable, .resetUnfinished, .restoreUnfinished,
            .deletionUnfinished:
            .danger
        }
    }

    public var body: some View {
        IosRow(
            Text(verbatim: library.title),
            subtitle: library.stateLine.map { Text(verbatim: $0) } ?? subtitle,
            tone: Self.stateTone(library.state),
            press: library.offersOpen ? .runs { actions.onOpen(library) } : nil
        ) {
            if case .nameUnreadable = library.state {
                IosButton(Text("Remove…"), kind: .plain) {
                    actions.onRemove(library)
                }
            }
            else {
                IosMoreMenu(label: Text("Options for \(library.title)")) {
                    if library.isOpenable {
                        Button {
                            actions.onDetails(library)
                        } label: {
                            Text("Details…")
                        }
                    }
                    Button {
                        actions.onRemove(library)
                    } label: {
                        Text("Remove…")
                    }
                }
            }
        }
        .countsLayout(countsBody)
    }
}

/// Shows progress on the library that runs a count or removal, and disables
/// the other actions while it runs. A code deletion also disables saved codes.
struct LibraryActionAvailability: ViewModifier {
    @CountsBody(LibraryActionAvailability.self)
    private var countsBody

    enum Action {
        case library(BridgeLibrary)
        case savedCodes(SavedRestoreCodes)
        case other
    }

    let removals: LibraryRemovals
    var action: Action = .other

    @ViewBuilder
    func body(content: Content) -> some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        if case .library(let library) = action, let progress = removals.progress(for: library.id) {
            LibraryRowProgress(library: library, progress: progress)
        }
        else {
            let isOff = removals.isBusy || isDeletingCode
            content
                .disabled(isOff)
                .opacity(isOff ? ThemeOpacity.off : 1)
        }
    }

    private var isDeletingCode: Bool {
        if case .savedCodes(let codes) = action { return codes.deletingLibraryId != nil }
        return false
    }
}

/// The busy row names the step under the library's name, and its ring at the
/// row's end fills with what the step counts, while the opening and removal
/// report their steps independently.
private struct LibraryRowProgress: View {
    @CountsBody(LibraryRowProgress.self)
    private var countsBody

    let library: BridgeLibrary
    let progress: LibraryRemovalProgress

    var body: some View {
        HStack(spacing: ThemeSpace.group) {
            VStack(alignment: .leading, spacing: 0) {
                Text(verbatim: library.title)
                    .themeText(.body)
                    .foregroundStyle(Theme.textPrimary)
                if let closing = progress.closing {
                    IosProgressContainer(steps: closing, look: .note) {
                        openingProgress(leaving: true)
                    }
                }
                else {
                    openingProgress(leaving: false)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            // The words and ring are sibling accessibility elements.
            .accessibilityElement(children: .contain)
            .accessibilitySortPriority(1)
            // VoiceOver reads the ring, which is decoration, as the wait it
            // shows.
            ring
                .accessibilityRepresentation {
                    ProgressView {
                        Text("Loading")
                    }
                }
        }
        .padding(.vertical, ThemeSpace.fieldInset)
        .padding(.horizontal, ThemeSpace.edge)
        .frame(minHeight: ThemeSize.hitTarget)
        .accessibilityElement(children: .contain)
        .countsLayout(countsBody)
    }

    /// The ring of how far the step has got: the removal's, or until it
    /// reports one the open's, turning before either does and for a step that
    /// counts nothing.
    private var ring: some View {
        IosProgressContainer(steps: progress.closing, look: .ring) {
            IosProgressContainer(steps: progress.opening, look: .ring) {
                IosProgressRing(.turning)
            }
        }
    }

    @ViewBuilder
    private func openingProgress(leaving: Bool) -> some View {
        if let opening = progress.opening {
            IosProgressContainer(steps: opening, look: .note) {
                waiting(leaving: leaving)
            }
        }
        else {
            waiting(leaving: leaving)
        }
    }

    private func waiting(leaving: Bool) -> some View {
        Text(leaving ? "Leaving the library…" : "Opening the library…")
            .themeText(.detail)
            .foregroundStyle(Theme.textSecondary)
    }
}
