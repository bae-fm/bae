import BaeKit
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

/// The "Identifying [bar] N / total" line in
/// `IdentificationProgressIndicator`'s popover; tapping it goes to the first
/// candidate still being identified.
struct IdentificationProgressView: View {
    @CountsBody(IdentificationProgressView.self)
    private var countsBody

    let progress: IdentificationProgress
    /// Go to the first candidate the count is still waiting on.
    let onGoToUnidentified: () -> Void
    /// Take every candidate off the identification queue.
    let onCancelAll: () -> Void

    var body: some View {
        VStack(alignment: .trailing, spacing: ThemeSpace.related) {
            Button {
                onGoToUnidentified()
            } label: {
                MacProgressLine(
                    String(localized: "Identifying"),
                    progress: progress.fraction,
                    detail: Self.count(progress.identified, of: progress.total),
                    widestDetail: widestCount
                )
                .themeText(.body)
                .contentShape(Rectangle())
            }
            .buttonStyle(.accentPlain)
            .help("Go to a candidate still being identified")
            MacButton("Cancel all", action: onCancelAll)
                .controlSize(.small)
                .help(
                    "Stop identifying every candidate still waiting or running"
                )
        }
        .countsLayout(countsBody)
    }

    /// The count with as many nines in each number as the batch's total has
    /// digits. The count's digits are as wide as each other, so no count of
    /// this batch is wider.
    private var widestCount: String {
        var nines = 9 as UInt32
        while nines < progress.total {
            nines = nines * 10 + 9
        }
        return Self.count(nines, of: nines)
    }

    private static func count(_ identified: UInt32, of total: UInt32) -> String
    {
        String(localized: "\(identified.formatted()) of \(total.formatted())")
    }
}

/// The filter row's identification progress ring; clicking it opens
/// `IdentificationProgressView`.
struct IdentificationProgressIndicator: View {
    @CountsBody(IdentificationProgressIndicator.self)
    private var countsBody

    let progress: IdentificationProgress
    let onGoToUnidentified: () -> Void
    let onCancelAll: () -> Void

    @State
    private var lineShown = false

    var body: some View {
        Button {
            lineShown = true
        } label: {
            ring
                .foregroundStyle(Theme.textSecondary)
                .filterBarControl()
        }
        .buttonStyle(.accentPlain)
        .help("Identifying")
        .accessibilityLabel(Text("Identifying"))
        .macPopover(isPresented: $lineShown, arrowEdge: .bottom) {
            IdentificationProgressView(
                progress: progress,
                onGoToUnidentified: onGoToUnidentified,
                onCancelAll: {
                    lineShown = false
                    onCancelAll()
                }
            )
            .frame(width: 220)
            .padding(ThemeSpace.group)
        }
        .countsLayout(countsBody)
    }

    /// The ring's stroke, and its diameter down the stroke's middle: the
    /// board's 14-point drawing of a 16-unit ring 12 across and 2 wide.
    private static let ringStroke: CGFloat = 1.75
    private static let ringDiameter: CGFloat = 10.5

    private var ring: some View {
        ZStack {
            Circle()
                .stroke(Theme.hairlineStrong, lineWidth: Self.ringStroke)
            Circle()
                .trim(from: 0, to: progress.fraction)
                .stroke(
                    Theme.accent,
                    style: StrokeStyle(
                        lineWidth: Self.ringStroke,
                        lineCap: .round
                    )
                )
                .rotationEffect(.degrees(-90))
        }
        .frame(width: Self.ringDiameter, height: Self.ringDiameter)
    }
}

/// The filter row's place for the identification indicator, shown while a
/// batch is identifying. It reads the batch's progress itself, so each
/// identification that ends redraws this alone, not the list beside it.
struct IdentificationProgressSlot: View {
    @CountsBody(IdentificationProgressSlot.self)
    private var countsBody

    let importStore: ImportStore
    let onGoToUnidentified: () -> Void
    let onCancelAll: () -> Void

    var body: some View {
        Group {
            if let progress = importStore.identificationProgress,
                progress.total > 0
            {
                IdentificationProgressIndicator(
                    progress: progress,
                    onGoToUnidentified: onGoToUnidentified,
                    onCancelAll: onCancelAll
                )
            }
        }
        .countsLayout(countsBody)
    }
}

/// The filter row's place for the import indicator, shown while imports
/// run. It reads their count itself, so an import that starts or ends
/// redraws this alone.
struct ImportActivitySlot: View {
    @CountsBody(ImportActivitySlot.self)
    private var countsBody

    let importStore: ImportStore
    let onCancelAll: () -> Void

    var body: some View {
        Group {
            if importStore.importsInFlight > 0 {
                ImportActivityIndicator(
                    count: importStore.importsInFlight,
                    onCancelAll: onCancelAll
                )
            }
        }
        .countsLayout(countsBody)
    }
}

/// The filter row's place for the scan indicator, shown while a root is
/// scanning. The slot reads the folder scans itself, so a scan that starts or
/// ends redraws the slot alone and nothing around it.
struct FolderScanActivitySlot: View {
    @CountsBody(FolderScanActivitySlot.self)
    private var countsBody

    let importStore: ImportStore

    var body: some View {
        Group {
            if importStore.folderScans?.scanning == true {
                FolderScanProgressIndicator(importStore: importStore)
            }
        }
        .countsLayout(countsBody)
    }
}

/// The filter row's watched-folder scan indicator. A click on it lists each
/// folder bae is scanning, with its found count.
struct FolderScanProgressIndicator: View {
    @CountsBody(FolderScanProgressIndicator.self)
    private var countsBody

    let importStore: ImportStore

    @State
    private var detailsShown = false

    var body: some View {
        Button {
            detailsShown = true
        } label: {
            // The board's 12-point spinner.
            MacSpinner.sized(12)
                .foregroundStyle(Theme.textSecondary)
                .filterBarControl()
        }
        .buttonStyle(.accentPlain)
        .help(localizedCoreString("ui.import.scan.activity"))
        .accessibilityLabel(localizedCoreString("ui.import.scan.activity"))
        .macPopover(isPresented: $detailsShown, arrowEdge: .bottom) {
            ScanningFoldersList(importStore: importStore)
                .themeText(.body)
                .frame(width: 240)
                .padding(ThemeSpace.group)
        }
        .countsLayout(countsBody)
    }
}

/// Each folder bae is scanning, with its found count, in the scan
/// indicator's popover. The list reads the scanning folders itself, so each
/// folder a scan stores redraws the list alone, and only while the popover is
/// open.
private struct ScanningFoldersList: View {
    @CountsBody(ScanningFoldersList.self)
    private var countsBody

    let importStore: ImportStore

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            ForEach(importStore.scanningFolders, id: \.folder.path) { scan in
                HStack(spacing: ThemeSpace.group) {
                    Text(verbatim: scan.folder.name)
                        .cutLine(.fileName)
                    Spacer(minLength: ThemeSpace.group)
                    Text(
                        verbatim: localizedCoreString(
                            "ui.import.scan.found",
                            Int(scan.found)
                        )
                    )
                    .monospacedDigit()
                    .foregroundStyle(Theme.textSecondary)
                }
            }
        }
        .countsLayout(countsBody)
    }
}
