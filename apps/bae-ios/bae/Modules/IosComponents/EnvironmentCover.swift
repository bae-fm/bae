import BaeKitViews
import SwiftUI

extension View {
    /// `fullScreenCover(isPresented:content:)`, with the screens' objects
    /// installed over the cover's content (`SheetEnvironment`). While the
    /// cover shows, the screens and sheets under it are covered
    /// (`ScreenCovers`): they stop their reads, keep what they show, and read
    /// again when it closes, as when a push hides a screen. SwiftUI leaves
    /// them in the window under a cover, so their tasks would go on.
    public func environmentCover(
        isPresented: Binding<Bool>,
        @ViewBuilder content: @escaping () -> some View
    ) -> some View {
        modifier(EnvironmentCover(isPresented: isPresented, cover: content))
    }

    /// `fullScreenCover(item:content:)`, as
    /// `environmentCover(isPresented:content:)` shows it.
    public func environmentCover<Item: Identifiable>(
        item: Binding<Item?>,
        @ViewBuilder content: @escaping (Item) -> some View
    ) -> some View {
        modifier(EnvironmentItemCover(item: item, cover: content))
    }

    /// The open library's screens, which full-screen covers can cover
    /// (`environmentCover`): this view and every sheet it presents read
    /// while no cover shows over them.
    public func coveredByScreenCovers() -> some View {
        modifier(ScreenCoversRoot())
    }
}

/// Makes the covers that this view's screens share.
private struct ScreenCoversRoot: ViewModifier {
    @State
    private var covers = ScreenCovers()

    func body(content: Content) -> some View {
        content.environment(\.coverPlace, CoverPlace(covers: covers, level: 0))
    }
}

/// A cover's content one level over its presenter: it says while it shows,
/// and is covered only by a cover over it.
private struct CoverContent<Cover: View>: View {
    @CountsBody(CoverContent.self)
    private var countsBody

    let cover: Cover
    let place: CoverPlace

    @State
    private var shown = ShownCover()

    var body: some View {
        Group {
            if let covers = place.covers {
                cover
                    .environment(\.coverPlace, place)
                    .onAppear { covers.showing(shown, level: place.level) }
                    .onDisappear { covers.closed(shown) }
            }
            else {
                cover
            }
        }
        .countsLayout(countsBody)
    }
}

private struct EnvironmentCover<Cover: View>: ViewModifier {
    let isPresented: Binding<Bool>
    let cover: () -> Cover

    @Environment(\.sheetEnvironment)
    private var environment
    @Environment(\.coverPlace)
    private var place

    func body(content: Content) -> some View {
        content.fullScreenCover(isPresented: isPresented) {
            CoverContent(
                cover: environment.install(cover()),
                place: CoverPlace(covers: place.covers, level: place.level + 1)
            )
        }
    }
}

private struct EnvironmentItemCover<Item: Identifiable, Cover: View>: ViewModifier {
    let item: Binding<Item?>
    let cover: (Item) -> Cover

    @Environment(\.sheetEnvironment)
    private var environment
    @Environment(\.coverPlace)
    private var place

    func body(content: Content) -> some View {
        content.fullScreenCover(item: item) { shown in
            CoverContent(
                cover: environment.install(cover(shown)),
                place: CoverPlace(covers: place.covers, level: place.level + 1)
            )
        }
    }
}
