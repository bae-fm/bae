/// An interaction with Settings' Storage page, which one interaction test
/// performs.
enum StorageInteraction: Hashable {
    /// A tap on Keep up to and then on a size checks the size.
    case chooseKeepUpTo
    /// A tap on Clear cache clears the cache.
    case clearCache
    /// A tap on Delete in the question about the data from before a reset turns
    /// its row off while bae deletes it.
    case confirmDeleteBeforeReset
}
