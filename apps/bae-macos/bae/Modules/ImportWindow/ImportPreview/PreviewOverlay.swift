import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import SwiftUI

public struct PreviewOverlay: View {
    @CountsBody(PreviewOverlay.self)
    private var countsBody

    @Environment(PreviewAudio.self)
    var previewAudio
    /// The previewed file's name, as core shows it.
    let name: String
    let isPlaying: Bool

    public init(
        name: String,
        isPlaying: Bool
    ) {
        self.name = name
        self.isPlaying = isPlaying
    }

    public var body: some View {
        MacModal(
            onDismiss: {
                previewAudio.previewStop()
            },
            content: {
                VStack(spacing: ThemeSpace.group) {
                    HStack {
                        Text(name)
                            .themeText(.body)
                            .cutLine(.fileName)
                        Spacer()
                        Button {
                            previewAudio.previewStop()
                        } label: {
                            Image(systemName: "xmark")
                                .themeIcon(.medium)
                                .foregroundStyle(Theme.textSecondary)
                        }
                        .buttonStyle(.accentPlain)
                        .accessibilityLabel("Close")
                    }
                    HStack {
                        Button {
                            previewAudio.previewSetPaused(isPlaying)
                        } label: {
                            Image(
                                systemName: isPlaying
                                    ? "pause.fill" : "play.fill"
                            )
                            .themeIcon(.medium)
                        }
                        .buttonStyle(.accentPlain)
                        PreviewProgressView(
                            onSeek: { previewAudio.previewSeekByRatio($0) },
                        )
                        .frame(height: 20)
                    }
                }
                .padding()
                .frame(width: 400)
                .background(Theme.surface)
            },
        )
        .countsLayout(countsBody)
    }
}
