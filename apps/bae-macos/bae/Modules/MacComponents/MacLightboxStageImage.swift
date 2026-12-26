import BaeKit
import BaeKitServices
import BaeKitViews
import MacServices
import SwiftUI
import VisionKit

/// What the lightbox's stage shows of its image: the picture, a spinner while
/// it loads, or why it did not load. This view reads the load's phase, so a
/// change of the phase runs this view and not the lightbox around it.
struct MacLightboxStageImage: View, @MainActor Equatable {
    @CountsBody(MacLightboxStageImage.self)
    private var countsBody

    let image: ImageContent
    let load: LightboxImageLoad
    /// Ask for the image again, after it failed.
    let retry: () -> Void
    /// A click beside the picture.
    let onDismiss: () -> Void

    @Environment(ImageStore.self)
    private var imageStore
    @Environment(BugReports.self)
    private var bugReports
    @Environment(\.debounceClock)
    private var debounceClock
    /// The picture whose tiles core could not give, which the stage shows as
    /// it shows a picture that did not load, until the person retries or
    /// moves to another picture.
    @State
    private var failedZoom: FailedZoom?

    /// Two stages are equal when they show the same image of the same load.
    /// The closures stay out of the comparison, so a body run of the lightbox
    /// that changes neither runs no body here. SwiftUI compares this view by
    /// `==` with no `.equatable()`, whose wrapper lays the stage out once
    /// more as the lightbox opens.
    static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.image == rhs.image && lhs.load === rhs.load
    }

    var body: some View {
        imageContent
            .countsLayout(countsBody)
    }

    @ViewBuilder
    private var imageContent: some View {
        let phase = load.phase(for: image)
        if let failed = failedZoom, failed.image == image {
            loadFailedView(failed.failure)
        }
        else if let nsImage = phase.image {
            loadedImageView(nsImage, analysis: phase.analysis)
        }
        else if case .failed(let failure) = phase {
            loadFailedView(failure)
        }
        else {
            MacSpinner(
                Text(
                    "Loading the image…",
                    comment:
                        "Lightbox, while bae reads the image shown large, which can come from the library's cloud."
                )
            )
        }
    }

    private func loadedImageView(
        _ nsImage: DecodedImage,
        analysis: ImageAnalysis?
    ) -> some View {
        MacZoomablePicture(
            picture: image.tiledSource,
            fit: nsImage,
            fitAnalysis: analysis,
            images: imageStore,
            bugReporter: bugReports,
            textReader: load.textReader,
            clock: debounceClock,
            onFailure: { [image] failure in
                failedZoom = FailedZoom(image: image, failure: failure)
            },
            onClickBeside: onDismiss
        )
        .background {
            // The picture's shadow, which the picture over it hides.
            Image(nsImage: nsImage.image)
                .resizable()
                .scaledToFit()
                .shadow(color: Theme.shadow, radius: 20)
        }
        .padding(.horizontal, ThemeSpace.page)
        .padding(.vertical, ThemeSpace.edge)
    }

    /// The failed-load and failed-zoom state: core's error, when core said
    /// anything to show, behind Details, and a Retry when trying again can
    /// get past the failure.
    private func loadFailedView(_ failure: LightboxFailure) -> some View {
        MacNotice(
            title: String(localized: "Could not load the image"),
            advice: nil,
            error: failure.error,
            look: .centeredOnStage,
            action: failure.offersRetry
                ? ErrorAction {
                    failedZoom = nil
                    retry()
                } : nil
        )
    }
}

/// A zoom whose tiles core could not give, and why: of which image.
private struct FailedZoom {
    let image: ImageContent
    let failure: LightboxFailure
}
