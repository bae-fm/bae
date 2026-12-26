import AppKit
import Foundation
import SwiftUI
import Testing

@testable import BaeKit
@testable import BaeKitConcurrency
@testable import BaeKitServices
@testable import BaeKitStore
@testable import BaeKitViews
@testable import ImportWindow
@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

@Suite("Import list entry cell")
@MainActor
struct ImportListEntryCellTests {
    @Test("a redraw of the same cover keeps its load running")
    func redrawKeepsTheCoverLoad() async throws {
        let fetches = Counter()
        let ended = Counter()
        let images = ImageStore(fetchLibraryImageBytes: { _, _ in
            fetches.increment()
            defer { ended.increment() }
            // Held until the load is cancelled.
            try await Task.sleep(for: .seconds(600))
            return nil
        })
        let cell = ImportListEntryCell(
            identifier: NSUserInterfaceItemIdentifier("candidate")
        )
        cell.frame = NSRect(x: 0, y: 0, width: 420, height: 70)
        let first = Self.entry(cover: "cover-1", images: images)

        try await AppHostedWindow.with(
            HostedCell(cell: cell),
            in: .mainWindow,
            size: cell.frame.size
        ) { _, host in
            cell.show(first)
            try await Wait.until { fetches.count == 1 }
            cell.show(first)
            cell.show(Self.entry(cover: "cover-1", images: images))
            try await SnapshotTestSupport.settle(host)
            #expect(fetches.count == 1)
            #expect(ended.count == 0, "the redraws left the load alone")

            cell.show(Self.entry(cover: "cover-2", images: images))
            try await Wait.until { fetches.count == 2 && ended.count == 1 }

            cell.removeFromSuperview()
            try await Wait.until { ended.count == 2 }
        }
    }

    @Test("a row's spinner holds still in a window that holds spinners still")
    func spinnerHoldsStillWithItsWindow() async throws {
        let cell = ImportListEntryCell(
            identifier: NSUserInterfaceItemIdentifier("candidate")
        )
        let window = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: 420, height: 70),
            styleMask: [.titled],
            backing: .buffered,
            defer: true
        )
        window.isReleasedWhenClosed = false
        window.holdsSpinnersStill = true
        cell.frame = NSRect(x: 0, y: 0, width: 420, height: 70)
        window.contentView?.addSubview(cell)
        cell.show(
            Self.entry(
                cover: "cover-1",
                images: ImageStore(fetchLibraryImageBytes: { _, _ in nil }),
                identifying: .running
            )
        )
        // SwiftUI builds the spinner when the cell lays out.
        try await Wait.until {
            cell.layoutSubtreeIfNeeded()
            return cell.firstDescendant(ofType: MacSpinner.NativeIndicator.self)
                != nil
        }
        let indicator = try #require(
            cell.firstDescendant(ofType: MacSpinner.NativeIndicator.self)
        )
        #expect(!indicator.animating)
        window.holdsSpinnersStill = false
        #expect(indicator.animating)
    }

    @Test(
        "a new percent of one import moves that row's bar and draws no row again"
    )
    func aStepOfOneImportRendersItsLineOnceAndNoOtherRow() async throws {
        let percents = LatestStream<UInt32>.written()
        let counter = ViewWorkCounter()
        let images = ImageStore(fetchLibraryImageBytes: { _, _ in nil })
        let importing = BridgeImportStep.running(phase: .readingFiles)
        func row(_ folder: String) -> ImportListEntryView {
            let entry = Self.entry(
                cover: "cover-1",
                images: images,
                folder: folder,
                status: .line(line: .importing(step: importing)),
                percents: percents.stream
            )
            return ImportListEntryView(entry: entry)
        }
        percents.set(20, for: Data("/library/first".utf8))

        try await AppHostedWindow.with(
            VStack(spacing: 0) {
                row("first").frame(height: 70)
                row("other").frame(height: 70)
            }
            .environment(\.viewWorkCounter, counter),
            in: .mainWindow,
            size: NSSize(width: 420, height: 140)
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let bars = SnapshotTestSupport.descendants(of: host)
                .compactMap { $0 as? ImportPercentBarNSView }
                .sorted {
                    $0.convert($0.bounds, to: nil).maxY
                        > $1.convert($1.bounds, to: nil).maxY
                }
            try #require(bars.map(\.progress) == [0.2, nil])

            counter.startInteraction()
            percents.set(60, for: Data("/library/first".utf8))
            try await SnapshotTestSupport.settle(host)

            #expect(bars.map(\.progress) == [0.6, nil])
            #expect(counter.allWork.isEmpty, "\(counter.allWork)")
        }
    }

    private static func entry(
        cover: String,
        images: ImageStore,
        identifying: BridgeIdentifyingStep? = nil,
        folder: String = "release",
        status: BridgeTriageRowStatus? = nil,
        percents: LatestStream<UInt32>? = nil
    ) -> ImportListEntry {
        var row = BridgeTriageRow(
            candidateKey: Data("/library/\(folder)".utf8),
            folderName: "Release",
            watchedFolderPath: Data("/library".utf8),
            actionable: true,
            placement: .skipped,
            live: PreviewData.triageLive([], identifying: identifying),
            cover: nil,
            importStatus: nil,
            metadataProvenance: nil,
            reading: .unidentified
        )
        row.live.status = status
        return ImportListEntry(
            item: PreviewData.candidateItem(row),
            coverContent: .libraryImage(
                BridgeImageRef(id: cover, version: "1", imageType: .cover)
            ),
            actions: ImportListEntryActions(
                onSetGroupExpanded: { _, _ in },
                onCombineFolder: { _ in },
                onSeparate: { _ in },
                onRevealFolder: { _ in },
                onShowInLibrary: { _ in },
                onPerform: { _ in },
                onShowError: { _ in },
                menuOffers: { _ in
                    CandidateActionMenu(offers: [], isSelection: false)
                }
            ),
            environment: ImportListRowEnvironment(
                imageStore: images,
                importer: nil,
                importPercents: percents,
                outboxStore: OutboxStore(uploadsPaused: false),
                hosted: EnvironmentValues().hostedEnvironment,
                bugReports: nil
            )
        )
    }
}

/// A table cell on its own in a hosted window.
private struct HostedCell: NSViewRepresentable {
    let cell: ImportListEntryCell

    func makeNSView(context _: Context) -> NSView {
        let view = NSView()
        view.addSubview(cell)
        return view
    }

    func updateNSView(_: NSView, context _: Context) {}
}
