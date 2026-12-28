import BaeKit
import BaeKitStore
import Foundation
import Observation

/// One link of a person to a catalog record that a screen shows as it runs:
/// the object the link says its wait on, and whether it waits, now and as it
/// changes.
public struct PersonLinkWatch: Sendable {
    public let link: BridgePersonRecordLink
    public let waits: PulledValues<Bool>

    public init(link: BridgePersonRecordLink, waits: PulledValues<Bool>) {
        self.link = link
        self.waits = waits
    }
}

/// The writes a person makes to a person from their page: the edit, the
/// kept pictures and a merge with another person.
public final class PersonWrites: Sendable, Observable {
    /// Change a person's name, other names and per-language texts in one
    /// write.
    public let edit:
        @Sendable (_ personId: String, _ edit: BridgePersonEdit) async throws
            -> Void
    /// Keep the image in `bytes` as a picture of a person; gives the new
    /// picture's id.
    public let keepPicture:
        @Sendable (_ personId: String, _ bytes: Data) async throws -> String
    public let setMainPicture:
        @Sendable (_ personId: String, _ pictureId: String) async throws
            -> Void
    public let removePicture:
        @Sendable (_ personId: String, _ pictureId: String) async throws
            -> Void
    /// Link a person to the record `recordId` in `catalog`, saying on `link`
    /// while a busy MusicBrainz keeps the link waiting; `link` is nil where no
    /// screen shows the link as it runs.
    public let linkRecord:
        @Sendable (
            _ personId: String, _ catalog: BridgeLookupCatalog,
            _ recordId: String, _ link: BridgePersonRecordLink?
        ) async throws -> Void
    /// A new link for `linkRecord` to say its wait on, and that wait.
    public let watchLink: @Sendable () -> PersonLinkWatch
    /// Keep the picture a source shows at `url` for a person.
    public let keepSourcePicture:
        @Sendable (_ personId: String, _ url: String) async throws -> Void
    /// Merge two people under the name `kept` names.
    public let merge:
        @Sendable (
            _ personId: String, _ otherPersonId: String, _ kept: BridgeKeptName
        ) async throws -> Void

    public init(
        edit:
            @escaping @Sendable (String, BridgePersonEdit) async throws
            -> Void = { _, _ in throw StubError.notImplemented },
        keepPicture:
            @escaping @Sendable (String, Data) async throws -> String = {
                _,
                _ in throw StubError.notImplemented
            },
        setMainPicture:
            @escaping @Sendable (String, String) async throws -> Void = {
                _,
                _ in throw StubError.notImplemented
            },
        removePicture:
            @escaping @Sendable (String, String) async throws -> Void = {
                _,
                _ in throw StubError.notImplemented
            },
        linkRecord:
            @escaping @Sendable (
                String, BridgeLookupCatalog, String, BridgePersonRecordLink?
            ) async throws -> Void = { _, _, _, _ in
                throw StubError.notImplemented
            },
        watchLink: @escaping @Sendable () -> PersonLinkWatch = {
            preconditionFailure("Person writes are not installed")
        },
        keepSourcePicture:
            @escaping @Sendable (String, String) async throws -> Void = {
                _,
                _ in throw StubError.notImplemented
            },
        merge:
            @escaping @Sendable (String, String, BridgeKeptName) async throws
            -> Void = { _, _, _ in throw StubError.notImplemented }
    ) {
        self.edit = edit
        self.keepPicture = keepPicture
        self.setMainPicture = setMainPicture
        self.removePicture = removePicture
        self.linkRecord = linkRecord
        self.watchLink = watchLink
        self.keepSourcePicture = keepSourcePicture
        self.merge = merge
    }

    /// The writes through `handle`, whose link waits' pulls count in
    /// `unanswered`.
    public convenience init(
        handle: any AppHandleProtocol,
        unanswered: UnansweredCount?
    ) {
        self.init(
            edit: {
                try await handle.people().editPerson(personId: $0, edit: $1)
            },
            keepPicture: {
                try await handle.people()
                    .keepPersonPicture(
                        personId: $0,
                        bytes: $1,
                        originUrl: nil
                    )
            },
            setMainPicture: {
                try await handle.people()
                    .setMainPersonPicture(
                        personId: $0,
                        pictureId: $1
                    )
            },
            removePicture: {
                try await handle.people()
                    .removePersonPicture(
                        personId: $0,
                        pictureId: $1
                    )
            },
            linkRecord: {
                try await handle.people()
                    .linkPersonCatalogRecord(
                        personId: $0,
                        catalog: $1,
                        recordId: $2,
                        link: $3
                    )
            },
            watchLink: {
                PersonWrites.newLinkWatch(handle, unanswered: unanswered)
            },
            keepSourcePicture: {
                _ = try await handle.people()
                    .keepPersonSourcePicture(
                        personId: $0,
                        url: $1
                    )
            },
            merge: {
                try await handle.people()
                    .mergePeople(
                        personId: $0,
                        otherPersonId: $1,
                        kept: $2
                    )
            }
        )
    }

    /// A new link through `handle`, and its wait, whose pulls count in
    /// `unanswered`.
    private static func newLinkWatch(
        _ handle: any AppHandleProtocol,
        unanswered: UnansweredCount?
    ) -> PersonLinkWatch {
        let people = handle.people()
        let link = people.personRecordLink()
        return PersonLinkWatch(
            link: link,
            waits: PulledValues(
                people.subscribePersonRecordLinkWait(link: link),
                unanswered: unanswered
            )
        )
    }
}
