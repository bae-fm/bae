import AppKit
import BaeKit
import BaeKitServices
import BaeKitViews
import MacServices
import SwiftUI
import VisionKit

private let navButtonDiameter: CGFloat = 48

/// The close button's circle, which the top row of the stage is as tall as,
/// with the space round it.
private let lightboxCloseButtonDiameter: CGFloat = 36
private let lightboxStageTopInset =
    lightboxCloseButtonDiameter + 2 * ThemeSpace.group

/// The lightbox over the window: the shown picture on its stage, with the
/// arrows, its caption and the strip. With no picture, its stage has the
/// spinner or the words of `content`, with Close alone round it.
public struct MacLightbox<Item: LightboxImage>: View {
    @CountsBody(MacLightbox.self)
    private var countsBody

    let content: LightboxContent<Item>
    /// The current item's image as it loads, owned by whoever shows the
    /// lightbox.
    let load: LightboxImageLoad
    /// Show the image `id` names.
    let onSelect: (Item.ID) -> Void
    let onDismiss: () -> Void

    public init(
        place: LightboxPlace<Item>,
        load: LightboxImageLoad,
        onSelect: @escaping (Item.ID) -> Void,
        onDismiss: @escaping () -> Void
    ) {
        self.init(
            content: .place(place),
            load: load,
            onSelect: onSelect,
            onDismiss: onDismiss
        )
    }

    public init(
        content: LightboxContent<Item>,
        load: LightboxImageLoad,
        onSelect: @escaping (Item.ID) -> Void,
        onDismiss: @escaping () -> Void
    ) {
        self.content = content
        self.load = load
        self.onSelect = onSelect
        self.onDismiss = onDismiss
    }

    @Environment(ImageStore.self)
    private var imageStore
    @Environment(BugReports.self)
    private var bugReports
    @Environment(\.displayScale)
    private var displayScale
    /// How many times the person retried a failed load or zoom; part of the
    /// load's identity, so a retry restarts it.
    @State
    private var attempt = 0
    @FocusState
    private var focused: Bool

    public var body: some View {
        ZStack {
            Theme.backdrop
                .ignoresSafeArea()
                .contentShape(Rectangle())
                .onTapGesture { onDismiss() }

            VStack(spacing: 0) {
                // The stage takes the space left to it whatever it shows,
                // so a change of what it shows lays out nothing around it.
                Color.clear
                    .overlay {
                        ZStack {
                            // The stage under the row that holds the close
                            // button: the image, its messages and the arrows
                            // share its middle.
                            stage
                                .padding(.top, lightboxStageTopInset)
                                .accessibilityElement(children: .contain)
                                .accessibilitySortPriority(2)
                            if place?.canCycle == true {
                                navButton(
                                    "chevron.backward",
                                    alignment: .leading,
                                    action: goPrevious
                                )
                                .accessibilitySortPriority(3)
                                navButton(
                                    "chevron.forward",
                                    alignment: .trailing,
                                    action: goNext
                                )
                                .accessibilitySortPriority(1)
                            }
                            closeButtonOverlay
                                .accessibilitySortPriority(4)
                        }
                        .frame(maxWidth: .infinity, maxHeight: .infinity)
                    }
                    .background {
                        if let place {
                            LightboxStageLoad(
                                image: place.current.image,
                                attempt: attempt,
                                load: load,
                                images: imageStore,
                                displayScale: displayScale,
                                bugReporter: bugReports
                            )
                        }
                    }

                if let place { foot(place) }
            }
            // The foot keeps its inset with or without the strip.
            .padding(.bottom, ThemeSpace.group)
            .allowsHitTesting(true)
        }
        // VoiceOver reads the top row, the back arrow, what the stage
        // shows, the forward arrow, then the label and the strip. By where
        // they sit, a message at the stage's middle reads before or after
        // the back arrow as the stage's height moves it by a half point.
        .accessibilityElement(children: .contain)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .focusable()
        .focusEffectDisabled()
        .focused($focused)
        .onKeyPress(.escape) {
            onDismiss()
            return .handled
        }
        .onPictureArrowKeys(
            previous: {
                goPrevious()
                return .handled
            },
            next: {
                goNext()
                return .handled
            }
        )
        .onAppear { focused = true }
        .onDisappear { load.close() }
        .countsLayout(countsBody)
    }
}

// MARK: - Overlay chrome

extension MacLightbox {
    fileprivate var place: LightboxPlace<Item>? { content.place }

    /// What the stage shows at its middle.
    @ViewBuilder
    fileprivate var stage: some View {
        switch content {
        case .place(let place):
            MacLightboxStageImage(
                image: place.current.image,
                load: load,
                retry: { attempt += 1 },
                onDismiss: onDismiss
            )
        case .waiting:
            MacSpinner()
                // The stage is dark in both appearances.
                .environment(\.colorScheme, .dark)
        case .message(let title, let detail):
            MacNotice(
                title: title,
                advice: detail,
                error: nil,
                tone: .neutral,
                look: .centeredOnStage,
                action: ErrorAction("Done", perform: onDismiss)
            )
        }
    }

    /// The caption of the shown picture over the strip.
    @ViewBuilder
    fileprivate func foot(_ place: LightboxPlace<Item>) -> some View {
        MacLightboxCaption(
            label: place.current.label,
            discogsLine: place.discogsLine
        )
        .contentShape(Rectangle())
        .onTapGesture { onDismiss() }

        if place.showsStrip {
            MacThumbnailStrip(
                groups: place.groups,
                current: place.current.id,
                onSelect: onSelect,
                onClickBeside: onDismiss
            ) { item in
                Artwork(
                    content: item.image,
                    contentMode: .fit,
                    pointSize: 2 * MacThumbnailStripLayout.thumbnailHeight,
                    cornerRadius: nil,
                    turn: item.id == place.current.id ? .focused : .visible,
                    pulsesWhileLoading: true
                )
            }
        }
    }

    fileprivate func goPrevious() {
        if let previous = place?.neighbors?.previous { onSelect(previous) }
    }

    fileprivate func goNext() {
        if let next = place?.neighbors?.next { onSelect(next) }
    }

    /// An arrow at one side of the stage.
    fileprivate func navButton(
        _ systemName: String,
        alignment: Alignment,
        action: @escaping () -> Void
    ) -> some View {
        circleIconButton(
            systemName: systemName,
            diameter: navButtonDiameter,
            icon: .stageArrow,
            action: action
        )
        .frame(maxWidth: .infinity, alignment: alignment)
        .padding(.horizontal, ThemeSpace.edge)
        // The arrows sit level with the middle of the stage under the row
        // that holds the close button.
        .padding(.top, lightboxStageTopInset)
    }

    fileprivate var closeButtonOverlay: some View {
        VStack {
            HStack {
                Spacer()
                closeButton
                    .padding(ThemeSpace.group)
            }
            Spacer()
        }
    }

    /// Close, in the scrim's circle: a thin X, thinner than the symbol the
    /// arrows' siblings use, so that it reads on a white scan.
    fileprivate var closeButton: some View {
        Button(action: onDismiss) {
            ZStack {
                Circle()
                    .fill(Theme.scrim)
                    .frame(
                        width: lightboxCloseButtonDiameter,
                        height: lightboxCloseButtonDiameter
                    )
                ThinCross()
                    .stroke(
                        Theme.onFillSecondary,
                        style: StrokeStyle(lineWidth: 1.1, lineCap: .round)
                    )
                    .frame(width: 10, height: 10)
            }
        }
        .buttonStyle(.accentRound)
        .accessibilityLabel(Text("Close"))
    }

    fileprivate func circleIconButton(
        systemName: String,
        diameter: CGFloat,
        icon: ThemeIcon,
        action: @escaping () -> Void
    ) -> some View {
        Button(action: action) {
            ZStack {
                Circle()
                    .fill(Theme.scrim)
                    .frame(width: diameter, height: diameter)
                Image(systemName: systemName)
                    .themeIcon(icon)
                    .foregroundStyle(Theme.onFillSecondary)
            }
        }
        .buttonStyle(.accentRound)
    }
}

/// An X of two diagonal lines.
private struct ThinCross: Shape {
    func path(in rect: CGRect) -> Path {
        var path = Path()
        path.move(to: CGPoint(x: rect.minX, y: rect.minY))
        path.addLine(to: CGPoint(x: rect.maxX, y: rect.maxY))
        path.move(to: CGPoint(x: rect.maxX, y: rect.minY))
        path.addLine(to: CGPoint(x: rect.minX, y: rect.maxY))
        return path
    }
}
