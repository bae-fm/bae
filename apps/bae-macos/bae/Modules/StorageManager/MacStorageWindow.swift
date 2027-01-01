import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import ReleaseEditing
import StorageCells
import SwiftUI
import os.log

private let storageWindowLogger = Logger.bae("MacStorageWindow")

/// The Storage Manager window's least size, which its list and inspector
/// fit, and which the window keeps while no library is open. The height is
/// the content's: under the 52-point title bar and toolbar, the smallest
/// window is 400 points tall, as its board draws it.
public enum StorageManagerWindowSize {
    public static let minimumWidth: CGFloat = 700
    public static let minimumHeight: CGFloat = 348
}

/// What the Storage Manager window shows around its content: the toolbar
/// that `MacStorageWindow` declares, and the window's title, which the Window
/// menu and VoiceOver read.
public enum StorageManagerWindowFrame {
    public static let bridging: NSHostingSceneBridgingOptions = .toolbars

    @MainActor
    public static func configure(_ window: NSWindow) {
        window.title = String(localized: "Storage manager")
    }
}

/// The Storage Manager window: the release list, and beside it, while the
/// inspector is shown, the `Inspector` it hosts.
public struct MacStorageWindow<Inspector: View>: View {
    @CountsBody(MacStorageWindow.self)
    private var countsBody

    @Environment(\.filePanels)
    private var filePanels
    @Environment(\.libraryHome)
    private var home
    @Environment(StorageManagerStore.self)
    private var storageManagerStore
    @Environment(ReleaseEditor.self)
    private var releaseEditor
    @Environment(Sync.self)
    private var sync
    @Environment(Downloads.self)
    private var downloads
    @Environment(Outputs.self)
    private var outputs
    @Environment(ConfigStore.self)
    private var configStore
    @Environment(UiStore.self)
    private var uiStore
    @Environment(BugReports.self)
    private var bugReports

    @State
    private var query: StorageListQuery
    @State
    private var selection = StorageListSelection()
    @State
    private var inspectorPresented: Bool
    /// Runs row context-menu transitions, built once the environment is up.
    @Environment(SettingsNavigation.self)
    private var settingsNavigation
    @Environment(\.commandCount)
    private var commandCount
    @Environment(\.openSettingsWindow)
    private var openSettings
    @State
    private var runner: StorageActionRunner?

    /// What the window shows beside the list while the inspector is shown.
    private let inspector: () -> Inspector

    public init(
        initialFilter: BridgeStorageFilter = .all,
        initialSearch: String = "",
        initialSelection: Set<String> = [],
        initialInspectorPresented: Bool = false,
        @ViewBuilder inspector: @escaping () -> Inspector
    ) {
        _query = State(
            initialValue: StorageListQuery(
                filter: initialFilter,
                search: initialSearch
            )
        )
        _selection = State(
            initialValue: StorageListSelection(initialSelection)
        )
        _inspectorPresented = State(
            initialValue: initialInspectorPresented
        )
        self.inspector = inspector
    }

    /// The filter control chose a segment that names no filter: the filter
    /// stays as it was.
    private func reportUnknownSegment(_ index: Int) {
        storageWindowLogger.reportBug(
            operation: "choose a storage filter",
            detail: AppBug(
                "the storage filter control chose a segment that names no filter",
                localDetail: "segment \(index)"
            ),
            to: bugReports
        )
        uiStore.showError(
            DisplayError(
                line: localizedCoreString("core.error.category.internal")
            )
        )
    }

    public var body: some View {
        HSplitView {
            StorageReleaseList(
                selection: $selection,
                query: query,
                inspectorPresented: $inspectorPresented,
                runner: runner
            )
            .frame(minWidth: 440, maxHeight: .infinity)

            if inspectorPresented {
                inspector()
            }
        }
        .frame(
            minWidth: StorageManagerWindowSize.minimumWidth,
            minHeight: StorageManagerWindowSize.minimumHeight
        )
        .windowBackground()
        .modifier(
            MacStorageToolbar(
                controls: .active(
                    filter: $query.filter,
                    search: $query.search,
                    inspectorPresented: $inspectorPresented,
                    unknownSegment: reportUnknownSegment
                )
            )
        )
        .onAppear {
            if runner == nil {
                runner = StorageActionRunner(
                    releaseEditor: releaseEditor,
                    sync: sync,
                    downloads: downloads,
                    outputs: outputs,
                    configStore: configStore,
                    uiStore: uiStore,
                    panels: filePanels,
                    bugReporter: bugReports,
                    openSaveAsSettings: {
                        settingsNavigation.open(
                            .saveAs,
                            present: { openSettings() }
                        )
                    },
                    counting: commandCount
                )
            }
        }
        .moveToCloudConfirmation(
            isPresented: Binding(
                get: { runner?.pendingMoveToCloud != nil },
                set: { if !$0 { runner?.cancelMoveToCloud() } }
            )
        ) {
            runner?.confirmMoveToCloud()
        }
        .unpinConfirmation(
            pending: Binding(
                get: { runner?.pendingUnpin },
                set: { runner?.pendingUnpin = $0 }
            )
        ) { pending, answer in
            runner?.answerUnpin(pending, answer)
        }
        .readTask {
            storageManagerStore.select(selection.ids)
            query.open(in: storageManagerStore)
        }
        .onChange(of: selection.ids) { _, ids in
            storageManagerStore.select(ids)
        }
        .onChange(of: home, initial: true) {
            // The Mac that keeps the library has no filter to choose another
            // storage with, so the window shows each release.
            if home == .thisComputer { query.filter = .all }
        }
        .onChange(of: query.filter) { _, _ in
            // Selection is scoped to the visible tab.
            selection = StorageListSelection()
        }
        .onDisappear {
            storageManagerStore.cancel()
        }
        .countsLayout(countsBody)
    }
}

/// The window's release list, its footer, and what shows while the list
/// loads or fails. A view of its own, so that a new list, its count and its
/// search answer run this body and not the window's, whose toolbar shows
/// none of them.
private struct StorageReleaseList: View {
    @CountsBody(StorageReleaseList.self)
    private var countsBody

    @Binding
    var selection: StorageListSelection
    /// The window's query, whose sort the table's headings set.
    let query: StorageListQuery
    @Binding
    var inspectorPresented: Bool
    /// Runs the rows' context-menu actions; nil until the window appears.
    let runner: StorageActionRunner?

    @Environment(StorageManagerStore.self)
    private var storageManagerStore
    @Environment(\.commandCount)
    private var commandCount

    var body: some View {
        VStack(spacing: 0) {
            if let list = storageManagerStore.list, let runner {
                if let error = list.initialLoadError {
                    MacNotice(
                        error: error,
                        look: .centered,
                        action: error.retryAction {
                            UnansweredCommand.task(counting: commandCount) {
                                await list.loadInitial()
                            }
                        }
                    )
                }
                else {
                    StorageListTable(
                        list: list,
                        selection: $selection,
                        query: query,
                        inspectorPresented: $inspectorPresented,
                        runner: runner
                    )
                    // The table's rows and header sit this far in from
                    // the pane's edges, as the board draws them.
                    .padding(.horizontal, ThemeSpace.related + ThemeSpace.line)
                    .overlay {
                        // Until the list's count answers, the list is not
                        // empty and `searching` is nil.
                        if list.isEmpty,
                            let searching = list.searching
                        {
                            // VoiceOver reads the table's column headings,
                            // then the words over the empty list, then the
                            // footer, as the board lists them.
                            MacContentUnavailable(
                                title: searching ? "No matches" : "No releases"
                            )
                            .accessibilitySortPriority(-1)
                        }
                    }
                    MacStorageFooterContainer(
                        list: list,
                        store: storageManagerStore
                    )
                    .accessibilitySortPriority(-2)
                }
            }
            else {
                // The first page is a local read; nothing shows until it lands.
                Color.clear
            }
        }
        .countsLayout(countsBody)
    }
}

/// The list's table in the columns the person last arranged. A view of its
/// own: SwiftUI finds a view that holds a stored setting changed each time
/// its parent builds it, so the list around the table holds none and runs
/// only when what it shows changes.
private struct StorageListTable: View {
    @CountsBody(StorageListTable.self)
    private var countsBody

    let list: StorageList
    @Binding
    var selection: StorageListSelection
    @Bindable
    var query: StorageListQuery
    @Binding
    var inspectorPresented: Bool
    let runner: StorageActionRunner

    /// The table's columns as the person last arranged them.
    @AppStorage("storageManager.columnLayout")
    private var layout = StorageTableLayout.standard

    var body: some View {
        MacTable(
            list: list,
            selection: $selection,
            sort: $query.sort,
            inspectorPresented: $inspectorPresented,
            layout: $layout,
            runner: runner,
        )
        .countsLayout(countsBody)
    }
}

extension MacStorageWindow where Inspector == StorageInspector {
    /// The window with the storage inspector, which opens on the details of
    /// `initialSelectedFileId` for the release it first shows.
    public init(
        initialSearch: String = "",
        initialSelection: Set<String> = [],
        initialInspectorPresented: Bool = false,
        initialSelectedFileId: String? = nil
    ) {
        self.init(
            initialSearch: initialSearch,
            initialSelection: initialSelection,
            initialInspectorPresented: initialInspectorPresented
        ) {
            StorageInspector(initialSelectedFileId: initialSelectedFileId)
        }
    }
}
