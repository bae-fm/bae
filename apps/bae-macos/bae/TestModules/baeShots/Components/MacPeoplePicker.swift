import AppKit
import BaeKit
import SwiftUI

@testable import MacComponents
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacPeoplePicker`, one shot for each row of its preview.
    public static let macPeoplePickerScenes: [ShotScene] = [
        peoplePicker("mac.component.people-picker.credit", .open, height: 330),
        peoplePicker(
            "mac.component.people-picker.new-credit-with-suggestions",
            .suggested,
            height: 480
        ),
        peoplePicker(
            "mac.component.people-picker.a-typed-new-name",
            .typedNew,
            height: 400
        ),
        peoplePicker(
            "mac.component.people-picker.searching",
            .searching,
            height: 760
        ),
        peoplePicker(
            "mac.component.people-picker.catalogs-answering",
            .catalogsAnswering,
            height: 600
        ),
        peoplePicker(
            "mac.component.people-picker.musicbrainz-busy",
            .catalogsBusy,
            height: 600
        ),
        peoplePicker(
            "mac.component.people-picker.catalogs-out-of-reach",
            .catalogsUnreachable,
            height: 600
        ),
        peoplePicker(
            "mac.component.people-picker.catalogs-failed",
            .catalogsFailed,
            height: 600
        ),
    ]

    /// The picker hanging from the middle of the preview's control.
    private static func peoplePicker(
        _ id: String,
        _ example: ArtistPickerExample,
        height: CGFloat
    ) -> ShotScene {
        let size = CGSize(width: 842, height: height)
        let isDrawn: @MainActor (NSView) -> Bool = { host in
            !example.searches || showsSearch(in: host, size: size)
        }
        return component(
            id,
            width: size.width,
            height: size.height,
            images: coverStore(),
            isDrawn: isDrawn
        ) {
            hangingFromPreviewControl {
                artistPicker(example).environment(UiStore())
            }
        }
    }

    /// Whether the picker under `host` shows what its search found: the
    /// library's people, and the picture of a catalog's person who has one.
    /// A row whose picture is still loading reads "Loading" before its
    /// words, as "Loading, Mara Quinn".
    private static func showsSearch(in host: NSView, size: CGSize) -> Bool {
        let labels = elementLabels(in: host, size: size)
        return labels.contains { $0.contains("Mara Quill Quartet") }
            && !labels.contains { $0.hasPrefix("Loading,") }
    }
}
