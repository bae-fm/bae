import BaeKit
import BaeKitServices
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosPersonPage` for Juno Vale, in a frame as tall as the row: with
    /// another name, with the members she belongs to, with a section that has
    /// a See all, with no picture, and scrolled until a section's heading
    /// stays at the top. The row of her albums and a role is 900 points tall,
    /// taller than a screen, so it draws for the design only; the person
    /// boards draw the whole page.
    static let iosPersonPageScenes: [ShotScene] = [
        personPage("ios.component.person-page.other-names", height: 520, aka: "J. Vale"),
        personPage(
            "ios.component.person-page.discogs-notice",
            height: 520,
            discogsPage: BoardDetails.discogsPage
        ),
        personPage("ios.component.person-page.members", height: 760) {
            Section {
                memberRow("Northlight String Quartet", "Piano")
                memberRow("The Low Hours", "Voice and piano", missing: true)
                IosDiscogsDataNotice(page: BoardDetails.discogsPage)
            } header: {
                IosListHeading(Text("Member of"), pinned: true, count: 2)
            }
        },
        personPage("ios.component.person-page.a-long-section", height: 520) {
            Section {
                albumRow("Low Tide Hours", "1992")
            } header: {
                IosListHeading(Text("Albums"), pinned: true, count: 24, seeAll: {})
            }
        },
        personPage("ios.component.person-page.no-picture", height: 360, picture: false),
        personPage(
            "ios.component.person-page.section-heading-held",
            height: 400,
            links: false,
            scrolled: 330
        ) {
            Section {
                albumRow("Glass Weather", "Juno Vale")
                albumRow("Weather Song", "Juno Vale")
                albumRow("Winter Song", "Juno Vale")
            } header: {
                IosListHeading(Text("Works"), pinned: true, count: 3)
            }
        },
    ]

    private static func personPage<Sections: View>(
        _ id: String,
        height: CGFloat,
        aka: String? = nil,
        picture: Bool = true,
        links: Bool = true,
        scrolled: CGFloat = 0,
        discogsPage: URL? = nil,
        @ViewBuilder sections: () -> Sections
    ) -> ShotScene {
        let sections = sections()
        return ShotScene(id: id, frame: .component) {
            let images = BoardArtwork.store()
            let page = BoardPerson.juno
            var head = page.head
            if !picture {
                head.picture = nil
                head.linked = []
            }
            head.alsoKnownAs = aka.map { [BridgeOtherName(key: $0, name: $0)] }
            var shown = page.shownText
            shown.discogsPage = discogsPage
            // The preview links three of her sites.
            shown.links =
                links
                ? shown.links?.filter { [.wikipedia, .website, .discogs].contains($0.site) }
                : nil
            return ShotStage(
                ScrollView {
                    IosPersonPage(
                        head: head,
                        shown: shown,
                        scroll: IosPageScroll(),
                        openPictures: {},
                        openLink: { _ in },
                        sections: { sections }
                    )
                }
                .frame(height: height, alignment: .top)
                .frame(maxHeight: .infinity, alignment: .top)
                .environment(images),
                isReady: { images.unansweredImages == 0 },
                isDrawn: { scrolled == 0 || $0.hasScrolled(to: scrolled) }
            )
        }
    }

    private static func personPage(
        _ id: String,
        height: CGFloat,
        aka: String? = nil,
        picture: Bool = true,
        discogsPage: URL? = nil
    ) -> ShotScene {
        personPage(id, height: height, aka: aka, picture: picture, discogsPage: discogsPage) {
            EmptyView()
        }
    }

    private static func albumRow(_ title: String, _ subtitle: String) -> some View {
        IosLibraryRow(
            title: title,
            subtitle: subtitle,
            art: .cover(picture(title)),
            action: {}
        )
    }

    private static func memberRow(
        _ title: String,
        _ subtitle: String,
        missing: Bool = false
    ) -> some View {
        IosLibraryRow(
            title: title,
            subtitle: subtitle,
            art: .picture(missing ? nil : picture(title)),
            action: {}
        )
    }
}
