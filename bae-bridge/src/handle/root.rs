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
        runtime: &tokio::runtime::Runtime,
    ) -> RootLibrary {
        RootLibrary::start(library, runtime, bae_diagnostics::Diagnostics::noop())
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
        _runtime: &tokio::runtime::Runtime,
    ) -> RootLibrary {
        library
    }
}

pub(crate) use chosen::*;
