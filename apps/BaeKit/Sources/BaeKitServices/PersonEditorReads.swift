import BaeKit
import BaeKitStore
import Foundation
import Observation

/// The live reads of a person's editor, pictures sheet and merge: the texts
/// its fields show, the kept pictures, and the
/// people a merge finds with what merging them shows. The page itself reads
/// through `PersonReads`.
public final class PersonEditorReads: Sendable, Observable {
    /// The bio and links the editor's fields show, for the person and
    /// library language a request names.
    public let editText:
        @Sendable () -> KeyedDetailQuery<
            BridgePersonEditText, BridgePersonEditTextRequest
        >
    /// The pictures kept for an artist.
    public let pictures:
        @Sendable (_ personId: String) -> PulledValues<
            BridgePersonPictures
        >
    /// One picture kept for an artist; `nil` once the artist keeps no such
    /// picture.
    public let picture:
        @Sendable (_ personId: String, _ pictureId: String) -> PulledValues<
            BridgePersonPicture?
        >
    /// Whether the library keeps a copy of the source picture at `url` for an
    /// artist.
    public let sourcePictureKept:
        @Sendable (_ personId: String, _ url: String) -> PulledValues<Bool>
    /// The reads of the people a merge's finder finds for a text, everyone
    /// but the artist whose page the merge starts on.
    public let mergeFinder:
        @Sendable (_ personId: String, _ text: String)
            -> BridgeListQueries<BridgeMergeCandidate>
    /// What merging two people shows before anything merges; `nil` when
    /// the library lacks either as a person of their own.
    public let mergePreview:
        @Sendable (_ firstId: String, _ secondId: String) -> PulledValues<
            BridgeMergePreview?
        >

    public init(
        editText:
            @escaping @Sendable () -> KeyedDetailQuery<
                BridgePersonEditText, BridgePersonEditTextRequest
            > = { fatalError("Person editor reads are not installed") },
        pictures:
            @escaping @Sendable (String) -> PulledValues<BridgePersonPictures> =
            { _ in fatalError("Person editor reads are not installed") },
        picture:
            @escaping @Sendable (String, String) -> PulledValues<
                BridgePersonPicture?
            > = { _, _ in fatalError("Person editor reads are not installed") },
        sourcePictureKept:
            @escaping @Sendable (String, String) -> PulledValues<Bool> = {
                _,
                _ in fatalError("Person editor reads are not installed")
            },
        mergeFinder:
            @escaping @Sendable (String, String)
            -> BridgeListQueries<BridgeMergeCandidate> = { _, _ in
                fatalError("Person editor reads are not installed")
            },
        mergePreview:
            @escaping @Sendable (String, String) -> PulledValues<
                BridgeMergePreview?
            > = { _, _ in fatalError("Person editor reads are not installed") }
    ) {
        self.editText = editText
        self.pictures = pictures
        self.picture = picture
        self.sourcePictureKept = sourcePictureKept
        self.mergeFinder = mergeFinder
        self.mergePreview = mergePreview
    }

    /// The reads of `handle`.
    public convenience init(
        handle: any AppHandleProtocol,
        unanswered: UnansweredCount?,
        bugReporter: any BridgeBugReporter
    ) {
        self.init(
            editText: {
                KeyedDetailQuery(
                    handle.people().subscribePersonEditText(),
                    unanswered: unanswered
                )
            },
            pictures: {
                PulledValues(
                    handle.people().subscribePersonPictures(personId: $0),
                    unanswered: unanswered
                )
            },
            picture: {
                PulledValues(
                    handle.people()
                        .subscribePersonPicture(personId: $0, pictureId: $1),
                    unanswered: unanswered
                )
            },
            sourcePictureKept: {
                PulledValues(
                    handle.people()
                        .subscribeSourcePictureKept(personId: $0, url: $1),
                    unanswered: unanswered
                )
            },
            mergeFinder: Self.mergeFinder(
                handle,
                unanswered: unanswered,
                bugReporter: bugReporter
            ),
            mergePreview: Self.mergePreview(handle, unanswered: unanswered)
        )
    }

    /// The merge finder's reads through `handle`.
    private static func mergeFinder(
        _ handle: any AppHandleProtocol,
        unanswered: UnansweredCount?,
        bugReporter: any BridgeBugReporter
    )
        -> @Sendable (String, String) -> BridgeListQueries<BridgeMergeCandidate>
    {
        { personId, text in
            BridgeListQueries<BridgeMergeCandidate>(
                people: handle.people(),
                unanswered: unanswered,
                bugReporter: bugReporter,
                list: .personMerge(personId: personId, text: text)
            ) { rows in
                guard case .personMerge(let rows) = rows else { return nil }
                return rows
            }
        }
    }

    /// The merge preview's read through `handle`.
    private static func mergePreview(
        _ handle: any AppHandleProtocol,
        unanswered: UnansweredCount?
    )
        -> @Sendable (String, String) -> PulledValues<BridgeMergePreview?>
    {
        { first, second in
            PulledValues(
                handle.people()
                    .subscribeMergePreview(firstId: first, secondId: second),
                unanswered: unanswered
            )
        }
    }
}

extension KeyedDetailQuery
where Id == BridgePersonEditTextRequest, Value == BridgePersonEditText {
    init(
        _ subscription: PersonEditTextSubscription,
        unanswered: UnansweredCount?
    ) {
        self.init(
            setId: { try subscription.setId(id: $0) },
            values: PulledValues(subscription, unanswered: unanswered) {
                KeyedDetailDelivery(id: $0.id, value: $0.value)
            }
        )
    }
}

extension BridgeMergeCandidate: Identifiable {
    public var id: String { found.artist.personId }
}

extension BridgePersonPicture: Identifiable {
    public var id: String { pictureId }
}
