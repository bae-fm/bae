import BaeKit
import BaeKitServices
import Foundation
import MacServices

/// What the mapping table's rows call back into. One table, one set of actions:
/// the left half's decisions about the folder, and the right half's about the
/// tracklist being committed.
public struct ImportMappingActions {
    let sheetCaption: SheetCaptionActions
    /// Open the folder's images in the lightbox at the image whose file id
    /// it gets, the one the person clicked.
    public let openImages: (String) -> Void
    /// Audition the exact source window carried by a mapping row.
    let preview: (BridgePreviewTarget) -> Void
    /// Stop whatever is auditioning.
    let stopPreview: () -> Void
    /// Make a change to the track of a row, given the track as the row showed
    /// it, and answer whether core stored it.
    let editTrack:
        @MainActor (BridgeRawTrackEdit, BridgeTrackChange) async -> CommitAnswer
    /// Starts the task of each change the person makes to a row's track.
    let changeTasks: ChangeTasks
}

extension ImportMappingActions {
    /// The track table's actions on the candidate: its sheets' places and
    /// bindings, the preview player, and its rows' titles and artists.
    var trackTable: ReleaseTrackTableActions {
        ReleaseTrackTableActions(
            sheetCaption: sheetCaption,
            audition: audition,
            editTrack: editTrack,
            changeTasks: changeTasks
        )
    }

    /// The preview player's actions; a folder's rows play no library track.
    var audition: TrackAuditionActions {
        TrackAuditionActions(
            preview: preview,
            stopPreview: stopPreview,
            playTrack: nil
        )
    }
}

/// What the commit bar calls back into.
public struct ImportCommitActions {
    let confirmImport: () -> Void
    let viewInLibrary: (String) -> Void

    public init(
        confirmImport: @escaping () -> Void,
        viewInLibrary: @escaping (String) -> Void
    ) {
        self.confirmImport = confirmImport
        self.viewInLibrary = viewInLibrary
    }
}

/// What a track sheet caption's controls do, as its host runs them.
struct SheetCaptionActions {
    /// Open a document in the viewer: its name, then its file id.
    let open: (String, String) -> Void
    /// Put the sheet, by its file id, on a side or disc, or ignore it.
    let place: (String, BridgeSheetPlace) -> Void
    /// Bind one of the sheet's FILE lines to an audio file, or to none: the
    /// sheet's file id, the line's text, then the audio file's id.
    let bind: (String, String, String?) -> Void
    /// Reads the audio files a FILE line can play from, for the menu that
    /// lists them; `nil` for a library release, whose lines list theirs.
    let choices: SheetLineChoicesRead?
}

/// How a menu reads the choices of the FILE lines of one import candidate.
struct SheetLineChoicesRead {
    let candidateKey: Data
    let open: () -> KeyedDetailQuery<BridgeSheetLineOptions, BridgeSheetLineId>
    /// Shows why a read failed.
    let onShowDetails: (DisplayError) -> Void
}
