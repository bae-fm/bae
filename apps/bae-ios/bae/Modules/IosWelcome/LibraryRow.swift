import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import SwiftUI

/// What a library's row offers beyond opening it: Details…, for a library
/// that opens, and Remove….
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
    private let opens: Bool
    private let actions: LibraryRowActions

    /// The row is disabled while another library is busy. The busy library
    /// shows its progress in place of the title's actions.
    public static func presenting(
        library: BridgeLibrary,
        subtitle: Text? = nil,
        opens: Bool,
        removals: LibraryRemovals,
        actions: LibraryRowActions
    ) -> some View {
        LibraryRow(library: library, subtitle: subtitle, opens: opens, actions: actions)
            .equatable()
            .modifier(LibraryRowAvailability(library: library, removals: removals))
    }

    /// The action handlers refer to the same screen while its removal model
    /// stays the same. The full record matters because the actions use it.
    public nonisolated static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.library == rhs.library && lhs.subtitle == rhs.subtitle && lhs.opens == rhs.opens
            && lhs.actions.removal === rhs.actions.removal
    }

    public var body: some View {
        IosRow(
            Text(verbatim: library.title),
            subtitle: library.stateLine.map { Text(verbatim: $0) } ?? subtitle,
            tone: library.stateLine == nil ? nil : .danger,
            press: opens ? .runs { actions.onOpen(library) } : nil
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

/// Presentation changes with the operation on the device; the ordinary
/// row reads no removal state.
private struct LibraryRowAvailability: ViewModifier {
    let library: BridgeLibrary
    let removals: LibraryRemovals

    @ViewBuilder
    func body(content: Content) -> some View {
        let opening = removals.opening
        let removing = removals.removing
        if removing?.libraryId == library.id || opening?.libraryId == library.id {
            LibraryRowProgress(
                library: library,
                opening: opening?.libraryId == library.id ? opening : nil,
                removing: removing?.libraryId == library.id ? removing : nil
            )
        }
        else {
            let busy = opening != nil || removing != nil
            content
                .disabled(busy)
                .opacity(busy ? ThemeOpacity.off : 1)
        }
    }
}

/// The busy row keeps the spinner while the opening and removal report their
/// steps independently.
private struct LibraryRowProgress: View {
    @CountsBody(LibraryRowProgress.self)
    private var countsBody

    let library: BridgeLibrary

    let opening: ClosedLibraryOpening?
    let removing: RunningRemoval?

    var body: some View {
        HStack(spacing: ThemeSpace.group) {
            VStack(alignment: .leading, spacing: 0) {
                Text(verbatim: library.title)
                    .themeText(.body)
                    .foregroundStyle(Theme.textPrimary)
                if let removing {
                    IosProgressContainer(steps: removing.steps.steps, look: .note) {
                        openingProgress(leaving: true)
                    }
                }
                else {
                    openingProgress(leaving: false)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            // The words and spinner are sibling accessibility elements.
            .accessibilityElement(children: .contain)
            .accessibilitySortPriority(1)
            IosSpinner().equatable()
                .frame(minWidth: ThemeSize.hitTarget, minHeight: ThemeSize.hitTarget)
        }
        .padding(.vertical, ThemeSpace.fieldInset)
        .padding(.horizontal, ThemeSpace.edge)
        .frame(minHeight: ThemeSize.hitTarget)
        .accessibilityElement(children: .contain)
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private func openingProgress(leaving: Bool) -> some View {
        if let opening {
            IosProgressContainer(steps: opening.progress.steps, look: .note) {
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
