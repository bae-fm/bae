import BaeKit
import Foundation
import Observation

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
    /// Link a person to the record `recordId` in `catalog`.
    public let linkRecord:
        @Sendable (
            _ personId: String, _ catalog: BridgeLookupCatalog,
            _ recordId: String
        ) async throws -> Void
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
            @escaping @Sendable (String, BridgeLookupCatalog, String)
            async throws -> Void = { _, _, _ in
                throw StubError.notImplemented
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
        self.keepSourcePicture = keepSourcePicture
        self.merge = merge
    }

    /// The writes through `handle`.
    public convenience init(handle: any AppHandleProtocol) {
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
                        recordId: $2
                    )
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
}
