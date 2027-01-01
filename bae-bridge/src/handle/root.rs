//! The composition root this build opens its library through, and closes or
//! removes it through: the desktop's, which runs the servers over the base's
//! library, or on a phone the base alone.

#[cfg(desktop)]
mod chosen {
    pub(crate) use bae_app_desktop::{bootstrap, DesktopLibrary as RootLibrary};

    /// The base's open library, which the interfaces read.
    pub(crate) fn open_library(root: &RootLibrary) -> &bae_app_base::OpenLibrary {
        root.library()
    }

    /// The root over a test library's started services.
    #[cfg(test)]
    pub(crate) fn over(
        library: bae_app_base::OpenLibrary,
        app_dir: &bae_app_dir::AppDir,
        runtime: &tokio::runtime::Runtime,
    ) -> RootLibrary {
        let diagnostics = bae_diagnostics::Diagnostics::noop();
        let local_network = bae_own_computer::LocalNetwork::empty(diagnostics.clone());
        RootLibrary::start(library, app_dir, local_network, false, runtime, diagnostics)
            .expect("the desktop's servers start")
    }
}

#[cfg(not(desktop))]
mod chosen {
    pub(crate) use bae_app_base::{bootstrap, OpenLibrary as RootLibrary};

    /// The base's open library, which the interfaces read.
    pub(crate) fn open_library(root: &RootLibrary) -> &bae_app_base::OpenLibrary {
        root
    }

    /// The root over a test library's started services.
    #[cfg(test)]
    pub(crate) fn over(
        library: bae_app_base::OpenLibrary,
        _app_dir: &bae_app_dir::AppDir,
        _runtime: &tokio::runtime::Runtime,
    ) -> RootLibrary {
        library
    }
}

pub(crate) use chosen::*;
