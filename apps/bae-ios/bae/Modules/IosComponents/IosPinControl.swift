import BaeKit
import BaeKitStore
import BaeKitViews
import SwiftUI

/// Where a release's pin stands while the album page shows its control.
public enum IosPinState {
    /// The pin waits in the download queue.
    case queued
    /// The release's files download; `progress` follows their bytes.
    case downloading(progress: LatestSource<BridgeDownloadTransferProgress>)
    /// The pin waits for an original on the computer that keeps the library:
    /// `line` says what is wrong with it, and `retry` asks for it again.
    case waiting(line: String, retry: () -> Void)
    /// The pin failed: `details` opens why, and `retry` asks for it again.
    case failed(details: () -> Void, retry: () -> Void)
}

/// The album page's pin control for one release while a pin is under way or
/// has failed, under the header: Queued to pin with Cancel; the bar over
/// Pinning and its bytes with Cancel pinning; the quiet notice Waiting to pin
/// with the file the pin waits for and Retry, over Cancel pinning; or the quiet
/// notice Could not pin with Details and Retry, over Cancel. Cancel runs
/// `onCancel`. The bar and the bytes follow each value of the download the
/// stream hands them.
public struct IosPinControl: View {
    @CountsBody(IosPinControl.self)
    private var countsBody

    private let state: IosPinState
    private let onCancel: () -> Void

    /// The bar's thickness, as `IosProgress` draws its track.
    private static var thickness: CGFloat { 4 }

    public init(_ state: IosPinState, onCancel: @escaping () -> Void) {
        self.state = state
        self.onCancel = onCancel
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.compact) {
            switch state {
            case .queued:
                line {
                    Text("Queued to pin")
                        .themeText(.detail)
                        .foregroundStyle(Theme.textSecondary)
                } button: {
                    IosButton(Text("Cancel"), kind: .plain, action: onCancel)
                }
            case .downloading(let progress):
                IosFollowingBar(
                    source: progress,
                    thickness: Self.thickness,
                    name: String(localized: "Pinning")
                ) {
                    $0?.fraction
                }
                .frame(height: Self.thickness)
                line {
                    IosFollowingText(source: progress, shown: { $0?.shownBytes }) {
                        bytes,
                        locale in
                        FactList.joined([
                            String(localized: "Pinning"), bytes?.text(locale: locale),
                        ])
                    }
                } button: {
                    IosButton(Text("Cancel pinning"), kind: .plain, action: onCancel)
                }
            case .waiting(let line, let retry):
                IosNotice(
                    Text(verbatim: BridgeAwaitedOriginal.waitingTitle),
                    subtitle: Text(verbatim: line),
                    tone: .warning,
                    look: .quiet,
                    primary: IosNoticeButton(label: Text("Retry"), action: retry)
                )
                IosButton(Text("Cancel pinning"), kind: .neutral, action: onCancel)
            case .failed(let details, let retry):
                IosNotice(
                    Text("Could not pin"),
                    tone: .danger,
                    look: .quiet,
                    primary: IosNoticeButton(label: Text("Retry"), action: retry),
                    secondary: IosNoticeButton(label: Text("Details"), action: details)
                )
                IosButton(Text("Cancel"), kind: .neutral, action: onCancel)
            }
        }
        .padding(.horizontal, ThemeSpace.edge)
        .padding(.bottom, ThemeSpace.group)
        .countsLayout(countsBody)
    }

    private func line(
        @ViewBuilder words: () -> some View,
        @ViewBuilder button: () -> some View
    ) -> some View {
        HStack(spacing: ThemeSpace.related) {
            words()
                .frame(maxWidth: .infinity, alignment: .leading)
                // The words are read before the button, whose hit target
                // reaches above them.
                .accessibilitySortPriority(1)
            button()
        }
        .accessibilityElement(children: .contain)
    }
}
