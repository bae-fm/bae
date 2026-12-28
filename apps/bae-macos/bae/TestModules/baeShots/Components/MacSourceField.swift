import AppKit
import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

@testable import LibraryBrowse
@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacSourceField`, one shot for each row of its preview. The app shows
    /// the field's menu in a panel of its own, which a shot does not capture,
    /// so the open states draw the menu in place under the field.
    public static let macSourceFieldScenes: [ShotScene] = [
        sourceField(
            "mac.component.source-field.name",
            height: 50,
            field: .name,
            value: "Juno Vale",
            source: .discogs
        ),
        sourceField("mac.component.source-field.bio", height: 70),
        sourceField(
            "mac.component.source-field.asking-each-source",
            height: 220,
            menu: linked(
                BridgeTextMenu(
                    rows: [.wikipedia, .discogs]
                        .map { BridgeTextMenuRow(source: $0, state: .asking) },
                    unreachable: nil,
                    musicbrainzBusy: false,
                    discogsPage: nil
                )
            )
        ),
        sourceField(
            "mac.component.source-field.asking-while-musicbrainz-is-busy",
            height: 260,
            menu: linked(
                BridgeTextMenu(
                    rows: [.wikipedia, .discogs]
                        .map { BridgeTextMenuRow(source: $0, state: .asking) },
                    unreachable: nil,
                    musicbrainzBusy: true,
                    discogsPage: nil
                )
            )
        ),
        sourceField(
            "mac.component.source-field.each-source-answered",
            height: 280,
            menu: linked(
                BridgeTextMenu(
                    rows: [
                        BridgeTextMenuRow(
                            source: .wikipedia,
                            state: .gives(
                                value:
                                    "Juno Vale is a singer and pianist from Bergen who writes slow, close songs for voice and piano."
                            )
                        ),
                        BridgeTextMenuRow(
                            source: .discogs,
                            state: .gives(
                                value: "Singer and pianist from Bergen."
                            )
                        ),
                        BridgeTextMenuRow(
                            source: .musicBrainz,
                            state: .nothing
                        ),
                    ],
                    unreachable: nil,
                    musicbrainzBusy: false,
                    discogsPage: boardDiscogsPage
                )
            )
        ),
        sourceField(
            "mac.component.source-field.offline",
            height: 150,
            menu: linked(
                BridgeTextMenu(
                    rows: [],
                    unreachable: [.wikipedia, .discogs],
                    musicbrainzBusy: false,
                    discogsPage: nil
                )
            )
        ),
        sourceField(
            "mac.component.source-field.no-linked-record",
            height: 110,
            source: nil,
            menu: .noLinkedRecord
        ),
    ]

    /// The answer of a person who links a record, whose bio's menu is `menu`.
    private static func linked(_ menu: BridgeTextMenu) -> SourceMenuAnswer {
        .sources(SourceMenuModel(menu, pick: { _, _ in }))
    }

    /// `field` holding `value` from `source`, with `menu` open under it when
    /// it is given.
    private static func sourceField(
        _ id: String,
        height: CGFloat,
        field: PersonField = .bio,
        value: String =
            "Juno Vale is a singer and pianist who writes slow, close songs for voice and piano.",
        source: BridgePersonSource? = .wikipedia,
        menu: SourceMenuAnswer? = nil
    ) -> ShotScene {
        component(id, width: 842, height: height) {
            VStack(alignment: .trailing, spacing: ThemeSpace.inline) {
                MacSourceField(
                    field: field,
                    value: value,
                    popUp: MacSourceFieldMenu(
                        field: field,
                        checked: source,
                        answer: nil
                    )
                )
                if let menu {
                    sourceMenuInPlace(menu, field: field, checked: source)
                }
            }
            .frame(width: 620)
        }
    }

    /// The menu of `field` listing what `answer` gives, with `checked`
    /// highlighted once it has answered.
    private static func sourceMenuInPlace(
        _ answer: SourceMenuAnswer,
        field: PersonField,
        checked: BridgePersonSource?
    ) -> some View {
        let entries = MacMenu(
            SourceMenuAnswer.popUpEntries(
                answer,
                offline: field.offline,
                none: field.none,
                open: { _ in }
            ),
            selection: checked,
            select: { _ in }
        )
        let asking =
            if case .sources(let model) = answer {
                model.rows.contains { $0.line.isAsking }
            }
            else {
                false
            }
        return MacMenuInPlace(
            { entries.entries },
            highlighted: asking ? nil : entries.chosen,
            kind: .sources
        )
    }
}
