import BaeKit
import BaeKitConcurrency
import BaeKitStore
import Foundation
import OSLog

private let logger = Logger.bae("LibrarySessionOpener")

public protocol LibrarySessionHandle: AnyObject, Sendable {
    func settings() -> BridgeSettings
    func getUploadsPaused() async throws -> Bool
    func closeLibrary(closing: BridgeLibraryClosing?) throws
}

extension AppHandle: LibrarySessionHandle {
    public func getUploadsPaused() async throws -> Bool {
        try await sync().getUploadsPaused()
    }
}

public struct LibrarySessionSeed: Sendable {
    public let uploadsPaused: Bool
    /// How the library saves, which the saving store starts with.
    public let saving: BridgeSaving
    /// The storage the library records, which the recorded-storage store
    /// starts with.
    public let recordedStorage: BridgeRecordedStorage

    public init(
        uploadsPaused: Bool,
        saving: BridgeSaving,
        recordedStorage: BridgeRecordedStorage
    ) {
        self.uploadsPaused = uploadsPaused
        self.saving = saving
        self.recordedStorage = recordedStorage
    }

    static func read(from handle: some LibrarySessionHandle) async throws
        -> Self
    {
        let uploadsPaused = try await handle.getUploadsPaused()
        let saving = try await handle.settings().getSaving()
        let recordedStorage = try await handle.settings().getRecordedStorage()
        return Self(
            uploadsPaused: uploadsPaused,
            saving: saving,
            recordedStorage: recordedStorage
        )
    }
}

/// Owns opening and seeding a session. Bootstrap callers supply their retained
/// handle; existing local libraries use the injected factory.
@MainActor
public final class LibrarySessionOpener<
    Handle: LibrarySessionHandle,
    Service: AppService
> {
    public enum Outcome {
        case opened(Service)
        case keychainLocked
        case superseded
        /// Why the open failed. `cleanup` is why closing the library that the
        /// open had acquired failed as well.
        case failed(Error, cleanup: Error?)
    }

    private let makeHandle:
        @Sendable (String, BridgeLibraryOpening) throws -> Handle
    private let makeService:
        @MainActor (Handle, BridgeConfig, LibrarySessionSeed) -> Service
    private let slot = CancellableTaskSlot()

    /// `makeHandle` opens a library by id, writing the open's steps into the
    /// opening's stream.
    public init(
        makeHandle:
            @escaping @Sendable (String, BridgeLibraryOpening) throws -> Handle,
        makeService:
            @escaping @MainActor (Handle, BridgeConfig, LibrarySessionSeed) ->
            Service
    ) {
        self.makeHandle = makeHandle
        self.makeService = makeService
    }

    /// Open the library `libraryId`, its steps followed through `progress`.
    public func open(
        libraryId: String,
        progress: LibraryOpenProgress,
        onOutcome: @escaping @MainActor (Outcome) -> Void
    ) {
        let factory = makeHandle
        open(
            makeHandle: { try factory(libraryId, progress.opening) },
            onOutcome: onOutcome
        )
    }

    public func open(
        makeHandle: @escaping @Sendable () throws -> Handle,
        onOutcome: @escaping @MainActor (Outcome) -> Void
    ) {
        // The open is no part of a command that asks for it: the loading
        // screen shows it, and what it starts goes on after that command.
        UnansweredCommand.apart {
            slot.replace {
                do {
                    let handle = try await DetachedWork.run(makeHandle)
                    do {
                        try Task.checkCancellation()
                        let seed = try await LibrarySessionSeed.read(
                            from: handle
                        )
                        let config = try await handle.settings().getConfig()
                        try Task.checkCancellation()
                        onOutcome(
                            .opened(self.makeService(handle, config, seed))
                        )
                    }
                    catch is CancellationError {
                        _ = await Self.close(handle)
                        onOutcome(.superseded)
                    }
                    catch {
                        logger.failure("Failed to seed library", error)
                        let cleanup = await Self.close(handle)
                        onOutcome(
                            Task.isCancelled
                                ? .superseded
                                : .failed(error, cleanup: cleanup)
                        )
                    }
                }
                catch is CancellationError {
                    onOutcome(.superseded)
                }
                catch let error where Task.isCancelled {
                    // Before the keychain's catch: a newer open reads the
                    // keychain itself.
                    logger.failure(
                        "Failed to open a library whose open was cancelled",
                        error
                    )
                    onOutcome(.superseded)
                }
                catch BridgeOpenError.KeychainLocked {
                    // Core fails every open, by id or of what a create, restore
                    // or reset returned, this way while the keychain is locked;
                    // the opener tries again once the person unlocks it.
                    onOutcome(.keychainLocked)
                }
                catch {
                    onOutcome(.failed(error, cleanup: nil))
                }
            }
        }
    }

    public func cancel() { slot.cancel() }

    /// Close the library of an open that makes no service, and give why the
    /// close failed, none when it succeeded.
    private static func close(_ handle: Handle) async -> Error? {
        do {
            try await DetachedWork.run {
                try handle.closeLibrary(closing: nil)
            }
            return nil
        }
        catch {
            logger.failure(
                "Could not close the library that did not open",
                error
            )
            return error
        }
    }
}
