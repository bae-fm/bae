import BaeKit
import SwiftUI

@testable import MacServices
@testable import ReleaseEditing
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    public static let macSourcedValueScenes: [ShotScene] = [
        sourcedValueScene(
            "mac.component.sourced-value.one-record",
            [StatedValue(value: "1992", catalogs: [])]
        ),
        sourcedValueScene(
            "mac.component.sourced-value.records-differ",
            [
                StatedValue(value: "1992", catalogs: [.musicBrainz]),
                StatedValue(value: "1993", catalogs: [.discogs]),
            ]
        ),
    ]

    /// The value in the type of a pressing row's year.
    private static func sourcedValueScene(
        _ id: String,
        _ values: [StatedValue]
    ) -> ShotScene {
        component(
            id,
            width: 284,
            height: 40
        ) {
            MacSourcedValue(values)
                .themeText(.strong)
                .monospacedDigit()
        }
    }
}
