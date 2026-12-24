import BaeKit
import Foundation
import MacServices

/// What Find online shows of a candidate, and what its actions act on: none
/// of the candidate's draft, so a draft that changes under the page, as the
/// pick of a pressing changes it before the page closes, draws nothing again.
struct FindOnlineCandidate: Equatable {
    let key: Data
    /// The folder, or the library release being identified again, which says
    /// what core call each action makes.
    let source: CandidateSource
    /// The section the person last opened on a folder's page. The release
    /// editor's page opens its own.
    let section: FindOnlineSection
    /// The typed-search form as the person left it.
    let form: CandidateSearchState
    /// Why the last command of the candidate's pane failed.
    let error: String?
    /// Whether the candidate's import has been committed to: running, or
    /// already done. Either way the search is spent: what it would change was
    /// settled when the import started.
    let isImporting: Bool
    /// Why the candidate needs the person, when it does.
    let needsYou: BridgeNeedsYouReason?

    init(_ candidate: Candidate) {
        key = candidate.key
        source = candidate.source
        section = candidate.panePosition.findOnlineSection
        form = candidate.search
        error = candidate.error
        isImporting =
            switch candidate.importStatus {
            case .importing, .complete: true
            case .error, nil: false
            }
        needsYou = candidate.live?.needsYou
    }
}
