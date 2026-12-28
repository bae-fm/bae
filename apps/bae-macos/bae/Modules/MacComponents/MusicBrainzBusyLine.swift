import BaeKit
import BaeKitViews
import MacServices
import SwiftUI

/// What a place where a person waits for MusicBrainz says while it turns
/// everyone away: the words an import's line has, over a bar that shows no
/// fraction.
public struct MusicBrainzBusyLine: View {
    @CountsBody(MusicBrainzBusyLine.self)
    private var countsBody

    public init() {}

    public var body: some View {
        MacProgress(
            title: BridgeImportStep.preparing(step: .musicBrainzBusy)
                .localizedText,
            bar: ProgressTrackBar(progress: nil)
        )
        .countsLayout(countsBody)
    }
}
