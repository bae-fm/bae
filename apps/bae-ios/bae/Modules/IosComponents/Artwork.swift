import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

/// A square picture, a cover or a person's picture, read from the image
/// store at the size it takes: the plain missing-art tile while it has none
/// or before it loads, and a retry button when its load fails. `round` crops
/// it to a circle, else to `cornerRadius`; `dimmed` draws it at the dimmed
/// opacity, as an album this iPhone can't play.
public struct Artwork: View {
    @CountsBody(Artwork.self)
    private var countsBody

    private let content: ImageContent?
    private let cornerRadius: CGFloat
    private let isRound: Bool
    private let isDimmed: Bool

    @Environment(ImageStore.self)
    private var imageStore
    @Environment(\.displayScale)
    private var displayScale
    /// The side the picture takes on screen; 0 until it is laid out.
    @State
    private var side: CGFloat = 0
    /// The load the retry button started.
    @State
    private var retrying: Task<Void, Never>?
    /// The last load's outcome and the content it is of.
    @State
    private var lastLoad: Load?

    public init(
        _ content: ImageContent?,
        cornerRadius: CGFloat = ThemeRadius.artwork,
        round: Bool = false,
        dimmed: Bool = false
    ) {
        self.content = content
        self.cornerRadius = cornerRadius
        self.isRound = round
        self.isDimmed = dimmed
    }

    public var body: some View {
        Rectangle()
            .fill(Theme.missingArt)
            .overlay {
                if let lastLoad, lastLoad.content == content {
                    switch lastLoad.outcome {
                    case .loaded(let image):
                        Image(uiImage: image.image)
                            .resizable()
                            .scaledToFill()
                            .accessibilityHidden(true)
                    case .failed:
                        retryButton
                    }
                }
            }
            .aspectRatio(1, contentMode: .fit)
            .clipShape(shape)
            .opacity(isDimmed ? ThemeOpacity.dimmed : 1)
            .onGeometryChange(for: CGFloat.self) { [hasImage = content != nil] in
                hasImage ? $0.size.width : 0
            } action: {
                side = $0
            }
            .task(id: Request(content: content, side: side)) {
                retrying?.cancel()
                await load()
            }
            .onDisappear { retrying?.cancel() }
            .countsLayout(countsBody)
    }

    /// A failed load's tile: a tap asks for the picture again.
    private var retryButton: some View {
        Button {
            retrying?.cancel()
            retrying = Task { await load() }
        } label: {
            Theme.accentSoft
                .overlay {
                    Image(systemName: "arrow.clockwise.circle.fill")
                        .font(ThemeIcon.large.font)
                        .foregroundStyle(Theme.accent)
                }
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityLabel(Text("Try loading the image again"))
    }

    private var shape: AnyShape {
        isRound
            ? AnyShape(Circle())
            : AnyShape(RoundedRectangle(cornerRadius: cornerRadius))
    }

    private func load() async {
        guard let content, side > 0 else { return }
        switch await imageStore.load(content, pointSize: side, displayScale: displayScale) {
        case .loaded(let image):
            lastLoad = Load(content: content, outcome: .loaded(image))
        case .noBytes:
            lastLoad = nil
        case .failed:
            lastLoad = Load(content: content, outcome: .failed)
        case nil:
            return
        }
    }

    private struct Request: Hashable {
        let content: ImageContent?
        let side: CGFloat
    }

    private struct Load {
        let content: ImageContent
        let outcome: Outcome
    }

    private enum Outcome {
        case loaded(DecodedImage)
        case failed
    }
}
