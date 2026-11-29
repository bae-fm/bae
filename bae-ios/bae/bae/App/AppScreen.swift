/// What the app shows: the launch's wait while it lists this iPhone's
/// libraries or opens one, the launch screen when no library opened, or the
/// open library.
enum AppScreen {
    case findingLibraries
    case opening
    /// The launch screen: the launch's failed step, or the libraries on this
    /// iPhone when the launch opened none.
    case launch(AppLaunch)
    case libraryOpen(AppService)
}
