import BaeKit

#if canImport(AppKit)
    import AppKit
    import SwiftUI

    /// A modal presentation that bae draws itself over a view: the document
    /// viewer, the audio preview or a lightbox. It is a window over the presenting view
    /// (`ModalWindows`), so Tab, VoiceOver and the pointer reach only what it
    /// holds.
    public struct MacLayer {
        /// What a layer covers.
        public enum Cover {
            /// The whole window of the presenting view, title bar included.
            case window
            /// The frame of the presenting view.
            case presentingView
        }

        let id: AnyHashable
        let cover: Cover
        let fades: Bool
        let content: () -> AnyView

        /// A layer named `id`, which stays the same layer while the id stays.
        public init<ID: Hashable, Content: View>(
            id: ID,
            cover: Cover = .window,
            fades: Bool = false,
            @ViewBuilder content: @escaping () -> Content
        ) {
            self.id = AnyHashable(id)
            self.cover = cover
            self.fades = fades
            self.content = { AnyView(content()) }
        }
    }

    /// The values that a layer's content draws with, which whoever hosts the
    /// window installs: the app's stores, or a test's or shot's own. A
    /// layer's panel is a window of its own, so its content inherits nothing
    /// from the view that presents it.
    struct LayerEnvironment: Equatable {
        /// One host's values.
        fileprivate struct Installation {
            /// Made as the host's body installs the values, so it stays the
            /// same when SwiftUI runs the transform again for that run of the
            /// body.
            let id: UUID
            let install: @MainActor (AnyView) -> AnyView
        }

        /// Each host's installation, the outermost host's first.
        fileprivate var installations: [Installation] = []

        /// Equal values have the same installations in the same order. A
        /// host's closure can't be compared, and without this SwiftUI takes
        /// each new value as a change, so an open layer draws again when
        /// nothing it shows changed.
        static func == (lhs: Self, rhs: Self) -> Bool {
            lhs.installations.elementsEqual(rhs.installations) {
                $0.id == $1.id
            }
        }

        /// `content` with every host's values, the nearest host's winning.
        @MainActor
        func install(on content: AnyView) -> AnyView {
            installations.reversed().reduce(content) { $1.install($0) }
        }
    }

    extension EnvironmentValues {
        @Entry
        var layerEnvironment = LayerEnvironment()
    }

    /// What a view that the window hosts apart from its own SwiftUI tree draws
    /// with: the values the window's host installs, its modal stack, its look
    /// and its layout direction, as a layer's content gets them. Copying a
    /// whole `EnvironmentValues` into such a view instead hides the view's
    /// content from accessibility.
    public struct HostedEnvironment: Equatable {
        let layers: LayerEnvironment
        let modals: ModalWindows?
        /// The tone and accent the window draws in.
        public let appearance: HostedAppearance
        let scheme: ColorScheme
        /// The direction an AppKit view places its subviews in.
        public let layoutDirection: LayoutDirection

        /// Equal values install the same, so SwiftUI runs no view that reads
        /// them again while its hosts and its look stay.
        public static func == (lhs: Self, rhs: Self) -> Bool {
            lhs.installsTheSame(as: rhs)
        }

        /// Whether a view that `other` installed draws the same once these
        /// values install it: the same modal stack, look, colour scheme,
        /// layout direction and hosts' installations.
        public func installsTheSame(as other: HostedEnvironment?) -> Bool {
            guard let other else { return false }
            return modals === other.modals && appearance == other.appearance
                && scheme == other.scheme
                && layoutDirection == other.layoutDirection
                && layers == other.layers
        }

        /// `content` drawn with these values.
        @MainActor
        public func install(on content: AnyView) -> AnyView {
            let installed = layers.install(on: content)
                .environment(\.layerEnvironment, layers)
                .hostedAppearance(appearance)
                .environment(\.colorScheme, scheme)
                .environment(\.layoutDirection, layoutDirection)
            guard let modals else { return AnyView(installed) }
            return AnyView(installed.modalWindows(modals))
        }
    }

    extension EnvironmentValues {
        /// What a view hosted apart from this view's tree draws with.
        public var hostedEnvironment: HostedEnvironment {
            HostedEnvironment(
                layers: layerEnvironment,
                modals: modalWindows,
                appearance: HostedAppearance(
                    tone: surfaceTone,
                    accent: accentChoice
                ),
                scheme: colorScheme,
                layoutDirection: layoutDirection
            )
        }
    }

    extension EnvironmentValues {
        /// The stack of modal panels that this window's host made, which
        /// every alert and layer presented from the window sits on.
        @Entry
        var modalWindows: ModalWindows?
    }

    /// A view with the stack that every alert and layer it presents sits on.
    /// A window's host type takes one (`HostingWindowController`), so no
    /// window of the app lacks a stack.
    public struct ModalHosted<Content: View>: View {
        @CountsBody(ModalHosted.self)
        private var countsBody

        let stack: ModalWindows
        let content: Content

        public var body: some View {
            // swiftlint:disable:next redundant_discardable_let
            let _ = countsBody
            content.environment(\.modalWindows, stack)
        }
    }

    extension View {
        /// This view with `stack` as the stack that every alert and layer it
        /// presents sits on. Whoever hosts a window makes the stack and gives
        /// it here; a stack serves every window of one host.
        public func modalWindows(_ stack: ModalWindows) -> ModalHosted<Self> {
            ModalHosted(stack: stack, content: self)
        }

        /// Shows `layers` over this view, the first of the ones that are new
        /// first, each over the one before. A layer is withdrawn when it
        /// leaves `layers` or this view disappears. Each draws with the values
        /// the window's host installs (`layerEnvironment(_:)`), in this view's
        /// tone, accent and colour scheme, which it follows while it is up.
        public func macLayers(_ layers: [MacLayer]) -> some View {
            background(LayerAnchor(layers: layers))
        }

        /// This view with what `install` sets, which every layer that this
        /// view's content presents draws with too.
        public func layerEnvironment<Installed: View>(
            _ install: @escaping @MainActor (AnyView) -> Installed
        ) -> some View {
            // SwiftUI runs an environment transform on its render thread
            // when it draws a window off the main thread, so the transform
            // is `@Sendable`, which takes it off the main actor; a
            // main-actor closure traps there.
            let id = UUID()
            return install(
                AnyView(
                    transformEnvironment(\.layerEnvironment) { @Sendable in
                        $0.installations.append(
                            .init(id: id) { AnyView(install($0)) }
                        )
                    }
                )
            )
        }
    }

    /// The view the layers are presented from, which knows its window and
    /// frame.
    private final class LayerAnchorView: NSView {
        weak var coordinator: LayerCoordinator?

        override func viewWillMove(toWindow newWindow: NSWindow?) {
            super.viewWillMove(toWindow: newWindow)
            // A layer is withdrawn before its view leaves the window it
            // covers part of, and shown again once the view is in one.
            guard newWindow == nil else { return }
            MainActor.assumeIsolated { coordinator?.withdrawShown() }
        }

        override func viewDidMoveToWindow() {
            super.viewDidMoveToWindow()
            guard window != nil else { return }
            MainActor.assumeIsolated { coordinator?.schedule() }
        }
    }

    @MainActor
    private final class LayerCoordinator {
        private struct Live {
            let id: UUID
            let model: LayerModel
        }

        weak var view: NSView?
        var modals: ModalWindows?
        /// What the presenting view asked for last: its layers, the values
        /// they draw with and the look of the window they sit on.
        private struct Wanted {
            let layers: [MacLayer]
            let environment: LayerEnvironment
            let appearance: HostedAppearance
            let scheme: ColorScheme
        }

        private var latest: Wanted?
        private var live: [AnyHashable: Live] = [:]
        private var order: [AnyHashable] = []
        private var scheduled = false
        private var gone = false

        func update(
            layers: [MacLayer],
            environment: LayerEnvironment,
            appearance: HostedAppearance,
            scheme: ColorScheme
        ) {
            latest = Wanted(
                layers: layers,
                environment: environment,
                appearance: appearance,
                scheme: scheme
            )
            schedule()
        }

        /// Shows what `latest` lists after the view update that asked.
        func schedule() {
            guard !scheduled else { return }
            scheduled = true
            Task { @MainActor [weak self] in
                self?.scheduled = false
                self?.flush()
            }
        }

        private func flush() {
            guard !gone, let latest, let view, view.window != nil else {
                return
            }
            guard let modals else {
                preconditionFailure(
                    "A layer is presented in a window whose host gave no modal stack (modalWindows(_:))"
                )
            }
            modals.change { show(latest, over: view, on: modals) }
        }

        /// Takes down the layers that `latest` no longer lists and shows or
        /// refreshes the ones it lists.
        private func show(
            _ latest: Wanted,
            over view: NSView,
            on modals: ModalWindows
        ) {
            let wanted = Set(latest.layers.map(\.id))
            for key in order.reversed() where !wanted.contains(key) {
                if let layer = live.removeValue(forKey: key) {
                    modals.withdraw(id: layer.id)
                }
            }
            order.removeAll { !wanted.contains($0) }
            for layer in latest.layers {
                let placement = LayerPlacement(view: view, cover: layer.cover)
                if let shown = live[layer.id], modals.isShowing(id: shown.id) {
                    shown.model.content = layer.content
                    shown.model.environment = latest.environment
                    shown.model.look.appearance = latest.appearance
                    shown.model.look.scheme = latest.scheme
                    modals.refreshLayer(id: shown.id, placement: placement)
                    continue
                }
                let model = LayerModel(
                    content: layer.content,
                    environment: latest.environment,
                    look: PanelLook(
                        appearance: latest.appearance,
                        scheme: latest.scheme
                    ),
                    fades: layer.fades,
                    shown: !(layer.fades && modals.animates)
                )
                let id = live[layer.id]?.id ?? UUID()
                live[layer.id] = Live(id: id, model: model)
                if !order.contains(layer.id) { order.append(layer.id) }
                modals.presentLayer(
                    id: id,
                    over: view.window,
                    placement: placement,
                    model: model
                )
            }
        }

        /// Withdraws the layers showing now, the last first.
        func withdrawShown() {
            modals?
                .change {
                    for key in order.reversed() {
                        if let layer = live[key] {
                            modals?.withdraw(id: layer.id)
                        }
                    }
                }
            live = [:]
            order = []
        }

        /// Withdraws the layers for good, once the view that presents them is
        /// gone.
        func withdrawAll() {
            gone = true
            withdrawShown()
        }
    }

    private struct LayerAnchor: NSViewRepresentable {
        let layers: [MacLayer]
        @Environment(\.modalWindows)
        private var modals
        @Environment(\.layerEnvironment)
        private var environment
        @Environment(\.surfaceTone)
        private var tone
        @Environment(\.accentChoice)
        private var accent
        @Environment(\.colorScheme)
        private var scheme

        func makeCoordinator() -> LayerCoordinator { LayerCoordinator() }

        func makeNSView(context: Context) -> NSView {
            let view = LayerAnchorView()
            view.coordinator = context.coordinator
            context.coordinator.view = view
            // Out of the key-view loop and the view tree's drawing: it only
            // knows its window and frame.
            view.isHidden = true
            return view
        }

        func updateNSView(_ view: NSView, context: Context) {
            context.coordinator.view = view
            context.coordinator.modals = modals
            context.coordinator.update(
                layers: layers,
                environment: environment,
                appearance: HostedAppearance(tone: tone, accent: accent),
                scheme: scheme
            )
        }

        static func dismantleNSView(
            _ view: NSView,
            coordinator: LayerCoordinator
        ) {
            MainActor.assumeIsolated { coordinator.withdrawAll() }
        }
    }
#endif
