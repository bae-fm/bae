import BaeKit
import BaeKitViews
import FormFields
import MacComponents
import MacServices
import SwiftUI

/// The Storage Manager window's toolbar: the All / Local / Cloud control, whose
/// last segment is the name of the computer that keeps the library where one
/// does, the Filter field and the Inspector button. The Mac that keeps the
/// library has each release in one place, so its toolbar has no such control.
public struct MacStorageToolbar: ViewModifier {
    /// What the toolbar's controls act on.
    public enum Controls {
        /// No library is open: each control draws its off state and does
        /// nothing.
        case unavailable
        /// The open library's list: which storage it shows, what narrows it
        /// and whether the inspector shows beside it. `unknownSegment` takes
        /// a segment of the control that names no filter, which is a bug.
        case active(
            filter: Binding<BridgeStorageFilter>,
            search: Binding<String>,
            inspectorPresented: Binding<Bool>,
            unknownSegment: @MainActor (Int) -> Void
        )
    }

    @Environment(\.libraryHome)
    private var home

    let controls: Controls

    public init(controls: Controls) {
        self.controls = controls
    }

    public func body(content: Content) -> some View {
        content
            .toolbar {
                if home != .thisComputer {
                    ToolbarItem(placement: .principal) {
                        MacSegmentedControl(
                            selectedIndex: controls.selectedSegment,
                            segments: [
                                .init(
                                    label: String(localized: "All"),
                                    systemImage: nil
                                ),
                                .init(
                                    label: String(localized: "Local"),
                                    systemImage: nil
                                ),
                                .init(label: home.name, systemImage: nil),
                            ],
                            off: controls.isUnavailable
                        )
                    }
                    .unboxed()
                }
                ToolbarItem(placement: .primaryAction) {
                    StorageFilterField(edits: controls.search)
                        .disabled(controls.isUnavailable)
                }
                .unboxed()
                ToolbarItem(placement: .primaryAction) {
                    MacIconButton(
                        symbol: "sidebar.trailing",
                        label: "Inspector",
                        active: controls.inspectorPresented.wrappedValue,
                        iconSize: .medium
                    ) {
                        controls.inspectorPresented.wrappedValue.toggle()
                    }
                    .frame(width: 28, height: 28)
                    .fixedSize()
                    .disabled(controls.isUnavailable)
                }
                .unboxed()
            }
    }
}

/// The Filter field in the toolbar; while the window is off it is dimmed
/// and takes no text.
private struct StorageFilterField: View {
    @CountsBody(StorageFilterField.self)
    private var countsBody

    let edits: TextEdits
    @FocusState
    private var focused: Bool

    var body: some View {
        MacSearchField(
            kind: .filter,
            edits: edits,
            prompt: "Filter",
            focused: $focused,
            onEscape: { focused = false }
        )
        .equatable()
        .countsLayout(countsBody)
    }
}

extension MacStorageToolbar.Controls {
    var isUnavailable: Bool {
        if case .unavailable = self {
            true
        }
        else {
            false
        }
    }

    /// The segment of the filter shown, All while unavailable. Choosing one
    /// that names no filter leaves the filter as it was.
    @MainActor
    var selectedSegment: Binding<Int> {
        switch self {
        case .unavailable:
            .constant(BridgeStorageFilter.all.segmentIndex)
        case .active(let filter, _, _, let unknownSegment):
            Binding(
                get: { filter.wrappedValue.segmentIndex },
                set: { index in
                    if let chosen = BridgeStorageFilter(segmentIndex: index) {
                        filter.wrappedValue = chosen
                    }
                    else {
                        unknownSegment(index)
                    }
                }
            )
        }
    }

    /// What the off field takes. One value, since each `.constant` binding
    /// differs from the one before it and would run the field's body again.
    @MainActor
    private static let noText = TextEdits(.constant(""))

    @MainActor
    var search: TextEdits {
        switch self {
        case .unavailable: Self.noText
        case .active(_, let search, _, _): TextEdits(search)
        }
    }

    var inspectorPresented: Binding<Bool> {
        switch self {
        case .unavailable: .constant(false)
        case .active(_, _, let inspectorPresented, _): inspectorPresented
        }
    }
}

extension BridgeStorageFilter {
    /// The place of this filter among the All / Local / Cloud segments.
    fileprivate var segmentIndex: Int {
        switch self {
        case .all: 0
        case .local: 1
        case .remote: 2
        }
    }

    /// The filter of the segment at `segmentIndex`; nil for a place the
    /// control has no segment.
    fileprivate init?(segmentIndex: Int) {
        switch segmentIndex {
        case 0: self = .all
        case 1: self = .local
        case 2: self = .remote
        default: return nil
        }
    }
}

extension ToolbarContent {
    /// Draws the item with no glass capsule behind it, as the design draws a
    /// toolbar's icon button: the glyph's own 28 point button. macOS before 26
    /// draws no capsule.
    @ToolbarContentBuilder
    fileprivate func unboxed() -> some ToolbarContent {
        if #available(macOS 26, *) {
            self.sharedBackgroundVisibility(.hidden)
        }
        else {
            self
        }
    }
}
