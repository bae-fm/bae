import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitViews
import SwiftUI
import UIKit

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
    @State
    private var retry = 0
    @State
    private var failedContent: ImageContent?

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
            .aspectRatio(1, contentMode: .fit)
            .overlay {
                if let content {
                    ArtworkImage(
                        request: ArtworkImage.Request(
                            content: content,
                            displayScale: displayScale,
                            retry: retry
                        ),
                        images: imageStore,
                        failed: { failed in
                            if failed {
                                if failedContent != content { failedContent = content }
                            }
                            else if failedContent == content {
                                failedContent = nil
                            }
                        }
                    )
                    .accessibilityHidden(true)
                    .allowsHitTesting(false)
                }
                if let content, failedContent == content {
                    retryButton
                }
            }
            .clipShape(shape)
            .opacity(isDimmed ? ThemeOpacity.dimmed : 1)
            .countsLayout(countsBody)
    }

    /// A failed load's tile: a tap asks for the picture again.
    private var retryButton: some View {
        Button {
            retry += 1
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
            : AnyShape(RoundedRectangle(cornerRadius: cornerRadius, style: .circular))
    }

}

/// The image view reads its own width in layout and asks for the corresponding
/// decode. UIKit scales the current image as its bounds change.
private struct ArtworkImage: UIViewRepresentable {
    struct Request: Equatable {
        let content: ImageContent
        let displayScale: CGFloat
        let retry: Int
    }

    let request: Request
    let images: ImageStore
    let failed: (Bool) -> Void

    func makeUIView(context: Context) -> Tile {
        let view = Tile()
        view.contentMode = .scaleAspectFill
        view.isAccessibilityElement = false
        return view
    }

    func updateUIView(_ view: Tile, context: Context) {
        view.configure(request, images: images, failed: failed)
    }

    static func dismantleUIView(_ view: Tile, coordinator: ()) {
        view.stop()
    }

    private struct Configuration {
        let request: Request
        let images: ImageStore
        let failed: (Bool) -> Void
    }

    final class Tile: UIImageView {
        private var configuration: Configuration?
        private var pixels: Int?
        private var loading = false
        private let load = CancellableTaskSlot()

        func configure(_ request: Request, images: ImageStore, failed: @escaping (Bool) -> Void) {
            let previous = configuration
            configuration = Configuration(request: request, images: images, failed: failed)
            let storeChanged = previous?.images !== images
            guard previous?.request != request || storeChanged else { return }
            if previous?.request.content != request.content || storeChanged {
                image = nil
            }
            load.cancel()
            loading = false
            pixels = nil
            setNeedsLayout()
        }

        func stop() {
            load.cancel()
        }

        override var intrinsicContentSize: CGSize {
            CGSize(width: UIView.noIntrinsicMetric, height: UIView.noIntrinsicMetric)
        }

        override func layoutSubviews() {
            super.layoutSubviews()
            loadAtCurrentSize()
        }

        private func loadAtCurrentSize() {
            guard !loading, let configuration, bounds.width > 0 else { return }
            let request = configuration.request
            let images = configuration.images
            let side = bounds.width
            let pixels = ImageStore.pixelWidth(pointSize: side, displayScale: request.displayScale)
            guard self.pixels != pixels else { return }
            self.pixels = pixels
            loading = true
            // The ask counts from here, before the task runs, until the
            // slot shows what the load gave.
            let ask = images.ask()
            load.replace { [weak self] in
                defer { withExtendedLifetime(ask) {} }
                let outcome = await images.load(
                    request.content,
                    pointSize: side,
                    displayScale: request.displayScale,
                    ask: ask
                )
                guard !Task.isCancelled, let self else { return }
                switch outcome {
                case .loaded(let decoded):
                    image = decoded.image
                    self.configuration?.failed(false)
                case .noBytes:
                    image = nil
                    self.configuration?.failed(false)
                case .failed:
                    image = nil
                    self.configuration?.failed(true)
                case nil:
                    break
                }
                loading = false
                loadAtCurrentSize()
            }
        }
    }
}
