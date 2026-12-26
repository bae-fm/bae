import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

/// A completed import: the saved release's editable metadata and files, with
/// the source folder's images as its scan read them. It cannot change the
/// candidate, which holds no draft once imported.
public struct MacImportFolderImported: View {
    @CountsBody(MacImportFolderImported.self)
    private var countsBody

    let candidate: Candidate
    /// Whether the candidate is the selected folder. The window keeps drawing
    /// the previous folder until the selected one's reads have answered.
    let isSelected: Reading<Bool>
    let releaseId: String
    let albumId: String
    @Environment(\.commandCount)
    private var commandCount
    let editCommands: ReleaseEditCommands
    let onViewInLibrary: (String) -> Void
    let onOpenImages: (String) -> Void
    let onPlayTrack: (String) -> Void

    public init(
        candidate: Candidate,
        isSelected: Reading<Bool>,
        releaseId: String,
        albumId: String,
        editCommands: ReleaseEditCommands,
        onViewInLibrary: @escaping (String) -> Void,
        onOpenImages: @escaping (String) -> Void,
        onPlayTrack: @escaping (String) -> Void
    ) {
        self.candidate = candidate
        self.isSelected = isSelected
        self.releaseId = releaseId
        self.albumId = albumId
        self.editCommands = editCommands
        self.onViewInLibrary = onViewInLibrary
        self.onOpenImages = onOpenImages
        self.onPlayTrack = onPlayTrack
    }

    /// The height the loading and failed states hold.
    private static let placeholderHeight: CGFloat = 280

    /// The folder's images, as its scan read them: the candidate holds no
    /// draft once imported, so no mapping table. `nil` when the folder holds
    /// no image.
    private var images: [BridgeMappingImage]? {
        candidate.importedImages
    }

    @State
    private var session: ReleaseMetadataEditSession?
    @State
    private var loadError: DisplayError?
    /// The load Retry started, which another release and leaving the pane
    /// cancel.
    @State
    private var retry = CancellableTaskSlot()

    public var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.group) {
            MacImportFolderLine(
                tab: candidate.tab,
                folderName: candidate.displayName,
                folderPaths: candidate.sourceFolderPaths,
                onNavigateToPlacement: {}
            )
            if let session {
                importedLine
                ReleaseEditorView(
                    session: session,
                    displayName: candidate.displayName,
                    onPlayTrack: onPlayTrack,
                    images: .folder(images, open: onOpenImages),
                    onSaved: { _ in }
                )
                .enabled(while: isSelected)
            }
            else if let loadError {
                MacNotice(
                    error: loadError,
                    look: .centered,
                    action: loadError.retryAction {
                        retry.replace(counting: commandCount) {
                            await load()
                        }
                    }
                )
                .frame(
                    maxWidth: .infinity,
                    minHeight: Self.placeholderHeight
                )
            }
            else {
                // Opening the release's form reads the library; nothing
                // shows until it lands.
                Color.clear
                    .frame(
                        maxWidth: .infinity,
                        minHeight: Self.placeholderHeight
                    )
            }
        }
        .padding(.horizontal, ThemeSpace.section)
        .padding(.top, ThemeSpace.section)
        .padding(.bottom, ThemeSpace.page)
        .readTask(id: releaseId) { await load() }
        .onChange(of: releaseId) { retry.cancel() }
        // When someone deletes the release while its editor is open, the
        // pane drops the editor; the import list then shows the folder as
        // found.
        .onChange(of: session?.releaseGone == true) { _, gone in
            if gone {
                session?.cancelTasks()
                session = nil
            }
        }
        .onDisappear {
            retry.cancel()
            session?.cancelTasks()
        }
        .countsLayout(countsBody)
    }

    private var importedLine: some View {
        MacNotice(
            title: String(localized: "Imported"),
            advice: nil,
            error: nil,
            tone: .success,
            action: ErrorAction("View in library") {
                onViewInLibrary(albumId)
            }
        )
    }
}

extension MacImportFolderImported {
    @MainActor
    private func load() async {
        session?.cancelTasks()
        session = nil
        loadError = nil
        do {
            let opened = try await editCommands.open(releaseId)
            try Task.checkCancellation()
            session = ReleaseMetadataEditSession(
                releaseId: releaseId,
                opened: opened,
                commands: editCommands
            )
        }
        catch is CancellationError {}
        catch {
            // A newer load shows its own failure.
            guard !Task.isCancelled else { return }
            loadError = DisplayError(error)
        }
    }
}

/// A candidate being imported, shown read-only while the import runs.
public struct MacImportFolderImporting: View {
    @CountsBody(MacImportFolderImporting.self)
    private var countsBody

    let candidate: Candidate
    let step: BridgeImportStep
    let coverContent: ImageContent?

    @Environment(BugReports.self)
    private var bugReports

    public init(
        candidate: Candidate,
        step: BridgeImportStep,
        coverContent: ImageContent?
    ) {
        self.candidate = candidate
        self.step = step
        self.coverContent = coverContent
    }

    private static let coverSize: CGFloat = 200

    public var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: ThemeSpace.group) {
                MacImportFolderLine(
                    tab: candidate.tab,
                    folderName: candidate.displayName,
                    folderPaths: candidate.sourceFolderPaths,
                    onNavigateToPlacement: {}
                )
                switch step {
                case .preparing(step: .queued):
                    MacImportQueuedLine()
                case .preparing, .running:
                    // Reads the percent itself, so a percent tick redraws
                    // the line and not the pane.
                    ImportProgressContainer(key: candidate.key, step: step)
                }
                HStack(alignment: .top, spacing: ThemeSpace.edge) {
                    Artwork(
                        content: coverContent,
                        pointSize: Self.coverSize,
                        cornerRadius: nil
                    )
                    .frame(width: Self.coverSize, height: Self.coverSize)
                    .clipShape(
                        RoundedRectangle(cornerRadius: ThemeRadius.artwork)
                    )
                    if let summary = candidate.draft.summary {
                        MacImportReleaseSummary(
                            summary: ImportReleaseSummary(
                                summary: summary,
                                reportingTo: bugReports
                            ),
                            style: .card
                        )
                    }
                }
            }
            .padding(.horizontal, ThemeSpace.section)
            .padding(.top, ThemeSpace.section)
            .padding(.bottom, ThemeSpace.page)
        }
        .countsLayout(countsBody)
    }
}

/// The line that says a release waits in the queue to import.
struct MacImportQueuedLine: View {
    @CountsBody(MacImportQueuedLine.self)
    private var countsBody

    var body: some View {
        HStack(spacing: ThemeSpace.inline) {
            Image(systemName: "clock")
                .accessibilityHidden(true)
            Text("Queued to import")
        }
        .foregroundStyle(Theme.textSecondary)
        .countsLayout(countsBody)
    }
}
