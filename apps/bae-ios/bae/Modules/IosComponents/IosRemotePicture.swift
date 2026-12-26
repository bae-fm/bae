import BaeKit
import BaeKitServices
import BaeKitViews
import IosServices
import SwiftUI
import os.log

private let logger = Logger.bae("IosRemotePicture")

/// A picture a source shows at an address, which core fetches and the app
/// never stores: the missing-art tile with a spinner until the bytes
/// arrive. A fetch that fails shows its error, and the tile stays empty.
public struct IosRemotePicture: View {
    @CountsBody(IosRemotePicture.self)
    private var countsBody

    let address: String
    var cornerRadius: CGFloat = ThemeRadius.artwork

    @Environment(PersonSources.self)
    private var sources
    @Environment(SessionMessages.self)
    private var messages
    @Environment(BugReports.self)
    private var bugReports
    @State
    private var image: UIImage?

    public init(
        address: String,
        cornerRadius: CGFloat = ThemeRadius.artwork
    ) {
        self.address = address
        self.cornerRadius = cornerRadius
    }

    public var body: some View {
        Rectangle()
            .fill(Theme.missingArt)
            .overlay {
                if let image {
                    Image(uiImage: image)
                        .resizable()
                        .scaledToFill()
                        .accessibilityHidden(true)
                }
                else {
                    IosSpinner()
                }
            }
            .aspectRatio(1, contentMode: .fit)
            .clipShape(.rect(cornerRadius: cornerRadius))
            .task(id: address) { await load() }
            .countsLayout(countsBody)
    }

    private func load() async {
        do {
            let bytes = try await sources.pictureBytes(address)
            guard let decoded = UIImage(data: bytes) else {
                BugReports.reportAndTell(
                    "show a source's picture",
                    detail: AppBug(
                        "core gave bytes that are no image",
                        localDetail: "the picture at \(address)"
                    ),
                    reporter: bugReports,
                    messages: messages,
                    logger: logger
                )
                return
            }
            image = decoded
        }
        catch is CancellationError {
            return
        }
        catch {
            guard !Task.isCancelled else { return }
            messages.show(error)
        }
    }
}
