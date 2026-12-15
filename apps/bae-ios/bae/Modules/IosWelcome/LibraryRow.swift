import BaeKit
import BaeKitStore
import BaeKitViews
import IosComponents
import SwiftUI

/// What a library's row offers beyond opening it: Details…, for a library
/// that opens, and Remove….
public struct LibraryRowActions {
    let onDetails: (BridgeLibrary) -> Void
    let onRemove: (BridgeLibrary) -> Void

    public init(
        onDetails: @escaping (BridgeLibrary) -> Void,
        onRemove: @escaping (BridgeLibrary) -> Void
    ) {
        self.onDetails = onDetails
        self.onRemove = onRemove
    }
}

/// One library on this iPhone, where the welcome and the Libraries screen
/// list them: its name, and under it `subtitle` or, in red, why it doesn't
/// open, with its More menu of Details…, for a library that opens, and
/// Remove…, which VoiceOver names by the library; a library whose name can't be read has Remove… alone, a button
/// at the row's end. A tap runs `press`. While counting or removing opens
/// the library, the step the open runs shows under the name, then the
/// steps the removal runs, with a spinner in place of the menu; `off` dims
/// the row while another library's removal runs.
public struct LibraryRow: View {
    @CountsBody(LibraryRow.self)
    private var countsBody

    let library: BridgeLibrary
    var subtitle: Text?
    let press: IosRowPress?
    let off: Bool
    let opening: LatestSource<BridgeOpenProgress>?
    let removing: LatestSource<BridgeClosingProgress>?
    let actions: LibraryRowActions

    public init(
        library: BridgeLibrary,
        subtitle: Text? = nil,
        press: IosRowPress?,
        off: Bool,
        opening: LatestSource<BridgeOpenProgress>?,
        removing: LatestSource<BridgeClosingProgress>?,
        actions: LibraryRowActions
    ) {
        self.library = library
        self.subtitle = subtitle
        self.press = press
        self.off = off
        self.opening = opening
        self.removing = removing
        self.actions = actions
    }

    public var body: some View {
        Group {
            if isRunning {
                running
            }
            else {
                IosRow(
                    Text(verbatim: library.title),
                    subtitle: library.stateLine.map { Text(verbatim: $0) } ?? subtitle,
                    tone: library.stateLine == nil ? nil : .danger,
                    press: press,
                    off: off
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
            }
        }
        .countsLayout(countsBody)
    }

    private var isRunning: Bool { opening != nil || removing != nil }

    /// The row while counting or removing runs: the removal's step, else
    /// the open's, else what the row waits on, as words alone under the
    /// name, with a spinner where the menu was.
    private var running: some View {
        HStack(spacing: ThemeSpace.group) {
            VStack(alignment: .leading, spacing: 0) {
                Text(verbatim: library.title)
                    .themeText(.body)
                    .foregroundStyle(Theme.textPrimary)
                IosProgressContainer(steps: removing, look: .note) {
                    IosProgressContainer(steps: opening, look: .note) {
                        Text(removing == nil ? "Opening the library…" : "Leaving the library…")
                            .themeText(.detail)
                            .foregroundStyle(Theme.textSecondary)
                    }
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            // The words are one container, read before the spinner, whose box
            // is taller: a sort priority reaches only a sibling element, not
            // the progress view's label inside the container.
            .accessibilityElement(children: .contain)
            .accessibilitySortPriority(1)
            IosSpinner()
                .frame(minWidth: ThemeSize.hitTarget, minHeight: ThemeSize.hitTarget)
        }
        .padding(.vertical, ThemeSpace.fieldInset)
        .padding(.horizontal, ThemeSpace.edge)
        .frame(minHeight: ThemeSize.hitTarget)
        .accessibilityElement(children: .contain)
    }
}
