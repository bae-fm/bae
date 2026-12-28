import BaeKit
import BaeKitServices
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosSourceField`: a name and a bio with the source each came from, and
    /// the bio's pop-up while it asks each source, while a busy MusicBrainz
    /// keeps them asking, once each has answered, while the sources cannot be
    /// reached, and of a person who links no record.
    static var iosSourceFieldScenes: [ShotScene] {
        [
            component("ios.component.source-field.name") {
                sourceField(.name, "Juno Vale", source: .discogs)
            },
            component("ios.component.source-field.discogs-notice") {
                VStack(alignment: .leading, spacing: 0) {
                    sourceField(.name, "Juno Vale", source: .discogs)
                    IosDiscogsDataNotice(page: BoardDetails.discogsPage, inset: 0)
                }
            },
            component("ios.component.source-field.bio") {
                sourceField(.bio, bio)
            },
            component("ios.component.source-field.asking-each-source") {
                sourceField(.bio, bio, menu: .sources(askingMenu(musicBrainzBusy: false)))
            },
            component("ios.component.source-field.asking-while-musicbrainz-is-busy") {
                sourceField(.bio, bio, menu: .sources(askingMenu(musicBrainzBusy: true)))
            },
            component("ios.component.source-field.each-source-answered") {
                sourceField(
                    .bio,
                    bio,
                    menu: .sources(
                        SourceMenuModel(
                            rows: [
                                .init(
                                    source: .wikipedia,
                                    state: .gives(
                                        value: "Juno Vale is a singer and pianist from Bergen."
                                    )
                                ) { _ in },
                                .init(
                                    source: .discogs,
                                    state: .gives(value: "Singer and pianist from Bergen.")
                                ) { _ in },
                                .init(source: .musicBrainz, state: .nothing) { _ in },
                            ],
                            musicBrainzBusy: false,
                            unreachable: nil,
                            discogsPage: BoardDetails.discogsPage
                        )
                    )
                )
            },
            component("ios.component.source-field.offline") {
                sourceField(
                    .bio,
                    bio,
                    menu: .sources(
                        SourceMenuModel(
                            rows: [],
                            musicBrainzBusy: false,
                            unreachable: [.wikipedia, .discogs],
                            discogsPage: nil
                        )
                    )
                )
            },
            component("ios.component.source-field.no-linked-record") {
                // A person who links no record has no source to name.
                sourceField(.bio, bio, source: nil, menu: .noLinkedRecord)
            },
        ]
    }

    /// The pop-up while both sources ask.
    private static func askingMenu(musicBrainzBusy: Bool) -> SourceMenuModel {
        SourceMenuModel(
            rows: [
                .init(source: .wikipedia, state: .asking) { _ in },
                .init(source: .discogs, state: .asking) { _ in },
            ],
            musicBrainzBusy: musicBrainzBusy,
            unreachable: nil,
            discogsPage: nil
        )
    }

    private static var bio: String {
        "Juno Vale is a singer and pianist who writes slow, close songs for voice and piano."
    }

    /// `field` with `value` from `source`, with its pop-up open on `menu` when
    /// there is one.
    private static func sourceField(
        _ field: PersonField,
        _ value: String,
        source: BridgePersonSource? = .wikipedia,
        menu: SourceMenuAnswer? = nil
    ) -> some View {
        IosSourceField(
            label: field == .name ? Text("Name") : Text("Bio"),
            value: value,
            source: source,
            menu: { menu },
            none: field.none,
            offline: field.offline,
            isOpen: .constant(menu != nil)
        )
        // The row's frame is as tall as the open menu, with the field at its top.
        .frame(maxHeight: menu == nil ? nil : .infinity, alignment: .top)
    }
}
