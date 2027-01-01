import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

/// Libraries on this device in a box of rows: a click opens one, and its ⋯
/// menu, or a right click, holds what finishes the reset or restore of its
/// copy or its removal that stopped partway, then Details for one that opens,
/// then Remove, or Delete for one that never synced. Under the box, Add library… creates one, or opens the
/// code screen to scan a code or enter one.
struct MacWelcomeLibraryList: View {
    @CountsBody(MacWelcomeLibraryList.self)
    private var countsBody

    let libraries: [BridgeLibrary]
    let disabled: Bool
    let canDeleteActiveLibrary: Bool
    /// The count or removal steps the named library's row shows.
    let progress: (String) -> LibraryRemovalProgress?
    /// A failed open of one of `libraries`, shown joined under its row.
    var openFailure: LoadError?
    /// The library whose unfinished join or restore on this Mac can't be
    /// read, as a row after the libraries.
    var unreadableInstallation: String?
    let onDiscardInstallation: (String) -> Void
    /// Offers the reset that loads the library again from where it is stored.
    let onOfferReset: (BridgeLibrary, BridgeStoredAt) -> Void
    let onOpen: (BridgeLibrary) -> Void
    let onFinish: (BridgeLibrary, UnfinishedReplacement) -> Void
    let onFinishRemoving: (BridgeLibrary) -> Void
    let onRemove: (BridgeLibrary) -> Void
    /// Reads how a library stands with its storage, for its details.
    let readStanding:
        @Sendable (_ libraryId: String) async throws ->
            BridgeLibraryStanding
    let onCreate: () -> Void
    let onScanCode: () -> Void
    let onEnterCode: () -> Void

    /// The Add library… menu's items.
    @MacMenuBuilder
    static func addLibraryEntries(
        onCreate: @escaping () -> Void,
        onScanCode: @escaping () -> Void,
        onEnterCode: @escaping () -> Void
    ) -> [MacMenuEntry] {
        MacMenuItem("Create new library…", action: onCreate)
        MacMenuItem("Scan code…", action: onScanCode)
        MacMenuItem("Enter code…", action: onEnterCode)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.compact) {
            Text("Your libraries")
                .themeText(.strong)
                .foregroundStyle(Theme.textSecondary)
                .padding(.horizontal, ThemeSpace.inline)
            VStack(spacing: 0) {
                ForEach(
                    Array(libraries.enumerated()),
                    id: \.element.id
                ) { index, library in
                    if index > 0 {
                        MacDivider(faint: true)
                            .padding(.horizontal, ThemeSpace.group)
                    }
                    LibraryRow(
                        library: library,
                        disabled: disabled,
                        deleteDisabled: library.isActive
                            && !canDeleteActiveLibrary,
                        progress: { progress(library.id) },
                        onOpen: onOpen,
                        onFinish: onFinish,
                        onFinishRemoving: onFinishRemoving,
                        onRemove: onRemove,
                        readStanding: readStanding,
                    )
                    if let openFailure,
                        case .libraryOpen(library.id, _) = openFailure.step
                    {
                        OpenFailureNotice(
                            failure: openFailure,
                            disabled: disabled,
                            onRetry: { onOpen(library) },
                            onOfferReset: { onOfferReset(library, $0) }
                        )
                    }
                }
                if let unreadableInstallation {
                    if !libraries.isEmpty {
                        MacDivider(faint: true)
                            .padding(.horizontal, ThemeSpace.group)
                    }
                    UnreadableInstallationRow(
                        libraryId: unreadableInstallation,
                        disabled: disabled,
                        onDiscard: onDiscardInstallation
                    )
                }
            }
            .card()
            MacSheetFooter {
                MacButton(
                    kind: .secondary,
                    menu: {
                        Self.addLibraryEntries(
                            onCreate: onCreate,
                            onScanCode: onScanCode,
                            onEnterCode: onEnterCode
                        )
                    }
                ) {
                    Text("Add library…")
                }
                .fixedSize()
                .disabled(disabled)
            }
        }
        .frame(maxWidth: WelcomeLayout.columnWidth)
        .countsLayout(countsBody)
    }
}

/// An unfinished join or restore this Mac can't read: its library's id under
/// the name of what it is, with Discard… to delete it. It can't open or
/// resume, so nothing else is offered.
private struct UnreadableInstallationRow: View {
    @CountsBody(UnreadableInstallationRow.self)
    private var countsBody

    let libraryId: String
    let disabled: Bool
    let onDiscard: (String) -> Void

    var body: some View {
        HStack(spacing: ThemeSpace.group) {
            VStack(alignment: .leading, spacing: ThemeSpace.inline) {
                Text("Unfinished join that cannot be read")
                    .themeText(.strong)
                    .foregroundStyle(Theme.textPrimary)
                Text(verbatim: libraryId)
                    .themeText(.detail)
                    .foregroundStyle(Theme.textSecondary)
                    .cutLine(.prose)
            }
            // The title and the id read together, before Discard….
            .accessibilityElement(children: .contain)
            Spacer(minLength: ThemeSpace.group)
            MacButton("Discard…") { onDiscard(libraryId) }
        }
        .padding(.horizontal, ThemeSpace.group)
        .padding(.vertical, ThemeSpace.related + ThemeSpace.line)
        .frame(maxWidth: .infinity, alignment: .leading)
        .disabled(disabled)
        .countsLayout(countsBody)
    }
}

/// Why a library failed to open, joined to its row with no line between
/// them (the row names the library): the title and Details, and, when core
/// says a reset can load the library again (bae can't use this Mac's copy of
/// its data, and the library has storage), what is wrong and the button that
/// offers the reset; else Retry when opening again can get past the failure.
private struct OpenFailureNotice: View {
    @CountsBody(OpenFailureNotice.self)
    private var countsBody

    let failure: LoadError
    let disabled: Bool
    let onRetry: () -> Void
    let onOfferReset: (BridgeStoredAt) -> Void

    /// Where the reset the failure offers loads the library from.
    private var resetFrom: BridgeStoredAt? {
        if case .libraryOpen(_, let resetFrom) = failure.step {
            resetFrom
        }
        else {
            nil
        }
    }

    var body: some View {
        MacNotice(
            title: failure.step.title,
            advice: resetFrom == nil ? nil : LoadError.damagedLibraryLine,
            error: failure.error,
            action: resetFrom.map { from in
                ErrorAction(
                    verbatim: bridgeResetWords(from: from).offer.localizedLine
                ) { onOfferReset(from) }
            }
                ?? failure.error.retryAction(
                    isDisabled: disabled,
                    perform: onRetry
                ),
            buttons: .below
        )
        .padding(.horizontal, ThemeSpace.group)
        .padding(.bottom, ThemeSpace.group)
        .countsLayout(countsBody)
    }
}

/// One library row: its name, and under it why the library doesn't open as
/// it is, when it doesn't: its settings can't be read, a reset or restore of
/// its copy stopped partway, or its removal did. A click opens a library
/// that opens. The ⋯ menu offers to finish what stopped, then Details for a
/// library that opens, which shows in a popover off the ⋯, then Remove, or
/// Delete for a library that doesn't sync. While counting or removing opens
/// the library, a step the open runs shows under the name, and then a step
/// the removal runs, as its name alone since the ring in place of the ⋯
/// shows how far it is; a library that can't open shows the removal's steps
/// alone. A library whose name can't be read has Remove… at the row's end in
/// place of the ⋯.
struct LibraryRow: View {
    @CountsBody(LibraryRow.self)
    private var countsBody

    let library: BridgeLibrary
    let disabled: Bool
    let deleteDisabled: Bool
    /// The library's open or removal while one runs, which the row reads.
    let progress: () -> LibraryRemovalProgress?
    let onOpen: (BridgeLibrary) -> Void
    let onFinish: (BridgeLibrary, UnfinishedReplacement) -> Void
    let onFinishRemoving: (BridgeLibrary) -> Void
    let onRemove: (BridgeLibrary) -> Void
    let readStanding:
        @Sendable (_ libraryId: String) async throws ->
            BridgeLibraryStanding
    /// Whether the details popover shows, hung off the ⋯ button.
    @State
    private var showsDetails = false

    /// Whether this row can't be used now: another library's removal or open
    /// runs. The row that runs it keeps its look.
    private func isOff(_ activity: LibraryRemovalProgress?) -> Bool {
        disabled && activity == nil
    }

    var body: some View {
        let activity = progress()
        return HStack(spacing: ThemeSpace.group) {
            // VoiceOver reads the name and the step under it before what
            // sits at the row's end: the step's line is a native view, which
            // it would otherwise read after the ring.
            label(activity)
                .opacity(isOff(activity) ? ThemeOpacity.off : 1)
                .accessibilitySortPriority(1)
            if let activity {
                removalRing(activity)
                    .frame(
                        width: ThemeSize.hitTarget,
                        height: ThemeSize.hitTarget
                    )
            }
            else if isNameUnreadable {
                removeButton
            }
            else {
                moreMenu
            }
        }
        .accessibilityElement(children: .contain)
        .padding(.horizontal, ThemeSpace.group)
        .padding(.vertical, ThemeSpace.related + ThemeSpace.line)
        .frame(maxWidth: .infinity, alignment: .leading)
        .macContextMenu { menuItems }
        .disabled(disabled)
        .countsLayout(countsBody)
    }

    /// The ring of how far the step of `activity` has got: the removal's, or
    /// until it reports one the open's, turning before either does and for a
    /// step that counts nothing.
    private func removalRing(_ activity: LibraryRemovalProgress) -> some View {
        MacProgressContainer(steps: activity.closing, look: .ring) {
            MacProgressContainer(steps: activity.opening, look: .ring) {
                MacProgressRing(.turning, name: MacProgressRing.waitName)
            }
        }
    }

    /// The name and what's under it; the whole of it, empty space too, opens a
    /// library that opens, unless its removal is running.
    @ViewBuilder
    private func label(_ activity: LibraryRemovalProgress?) -> some View {
        let content = HStack(spacing: ThemeSpace.group) {
            VStack(alignment: .leading, spacing: ThemeSpace.inline) {
                Text(library.title)
                    .themeText(.strong)
                    .foregroundStyle(Theme.textPrimary)
                // The row shows the line under the name only when it has
                // something to show:
                // an empty container still takes the stack's spacing.
                if activity != nil || library.stateLine != nil {
                    MacProgressContainer(
                        steps: activity?.closing,
                        look: .note
                    ) {
                        MacProgressContainer(
                            steps: activity?.opening,
                            look: .note
                        ) {
                            if let line = library.stateLine {
                                Text(line)
                                    .themeText(.detail)
                                    .foregroundStyle(
                                        isUnreadable
                                            ? StatusTone.danger.color
                                            : Theme.textSecondary
                                    )
                            }
                        }
                    }
                }
            }
            Spacer(minLength: ThemeSpace.group)
        }
        .contentShape(Rectangle())
        if library.isOpenable && activity?.closing == nil {
            content
                .onTapGesture { onOpen(library) }
                .accessibilityAddTraits(.isButton)
                .accessibilityAction { onOpen(library) }
        }
        else {
            content
        }
    }

    private var isUnreadable: Bool {
        if case .unreadable = library.state { return true }
        return false
    }

    private var isNameUnreadable: Bool {
        if case .nameUnreadable = library.state { return true }
        return false
    }

    /// Remove… at the row's end, in place of the ⋯ menu, for a library whose
    /// name can't be read: removing is all it offers.
    private var removeButton: some View {
        MacButton(action: { onRemove(library) }) {
            Text(
                verbatim: LibraryRemovalConfirmation.Ending(of: library)
                    .menuItem
            )
        }
        .disabled(deleteDisabled)
    }

    private var moreMenu: some View {
        MacMoreMenu { menuItems }
            .macPopover(isPresented: $showsDetails, arrowEdge: .bottom) {
                MacWelcomeLibraryDetails(
                    library: library,
                    readStanding: readStanding
                )
            }
    }

    private var menuItems: [MacMenuEntry] {
        Self.menuEntries(
            of: library,
            deleteDisabled: deleteDisabled,
            actions: MenuActions(
                details: { showsDetails = true },
                finish: onFinish,
                finishRemoving: onFinishRemoving,
                remove: onRemove
            )
        )
    }

    /// What the ⋯ menu's items do.
    struct MenuActions {
        let details: () -> Void
        let finish: (BridgeLibrary, UnfinishedReplacement) -> Void
        let finishRemoving: (BridgeLibrary) -> Void
        let remove: (BridgeLibrary) -> Void
    }

    /// The ⋯ menu's items for `library`: what finishes its stopped reset,
    /// restore or removal, Details for one that opens, then its removal.
    static func menuEntries(
        of library: BridgeLibrary,
        deleteDisabled: Bool,
        actions: MenuActions
    ) -> [MacMenuEntry] {
        var entries: [MacMenuEntry] = []
        if let stopped = UnfinishedReplacement(library.state) {
            entries.append(
                .item(
                    MacMenuItem(verbatim: finishTitle(stopped)) {
                        actions.finish(library, stopped)
                    }
                )
            )
        }
        switch library.state {
        case .deletionUnfinished:
            entries.append(
                .item(
                    MacMenuItem("Finish removing") {
                        actions.finishRemoving(library)
                    }
                )
            )
        case .openable:
            entries.append(
                .item(MacMenuItem("Details…", action: actions.details))
            )
        case .unreadable, .nameUnreadable, .resetUnfinished,
            .restoreUnfinished:
            break
        }
        entries.append(
            .item(
                MacMenuItem(
                    verbatim: LibraryRemovalConfirmation.Ending(of: library)
                        .menuItem,
                    disabled: deleteDisabled
                ) { actions.remove(library) }
            )
        )
        return entries
    }

    private static func finishTitle(_ stopped: UnfinishedReplacement)
        -> String
    {
        switch stopped {
        case .restore:
            String(localized: "Finish restoring")
        case .reset(let from):
            bridgeResetWords(from: from).finish.localizedLine
        }
    }
}
