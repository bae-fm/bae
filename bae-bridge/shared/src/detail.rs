//! The objects the detail views pull from, one read each whose id the view
//! changes when it shows another item.

/// A macro rather than a generic: uniffi exports concrete objects and records,
/// so each detail needs its own named types. A detail that only some builds
/// have takes its `#[cfg]` inside the braces, as `pulled_read!` does, and the
/// macro puts it on each item it makes. A detail whose value is a record that
/// its read generates names it with `record:`, and the macro passes the value
/// on as the read gives it.
#[macro_export]
macro_rules! detail_subscription {
    (
        $(#[cfg($cfg:meta)])?
        object: $object:ident,
        built by $make:ident,
        snapshot: $snapshot:ident,
        value: $bridge_value:ty,
    ) => {
        $crate::detail_subscription! {
            $(#[cfg($cfg)])?
            object: $object,
            built by $make,
            snapshot: $snapshot,
            value: $bridge_value,
            id: String = String,
        }
    };
    (
        $(#[cfg($cfg:meta)])?
        object: $object:ident,
        built by $make:ident,
        snapshot: $snapshot:ident,
        value: $bridge_value:ty,
        id: $id:ty = $core_id:ty,
    ) => {
        $crate::detail_subscription! {
            $(#[cfg($cfg)])?
            object: $object,
            built by $make,
            snapshot: $snapshot,
            value: $bridge_value,
            id: $id = $core_id,
            read: $crate::live_reads::LiveDetail<<$bridge_value as $crate::DetailValue>::Core, $core_id>,
        }
    };
    (
        $(#[cfg($cfg:meta)])?
        object: $object:ident,
        built by $make:ident,
        snapshot: $snapshot:ident,
        record: $record:ty,
        id: $id:ty = $core_id:ty,
    ) => {
        $crate::detail_subscription! {
            @build
            $(#[cfg($cfg)])?
            object: $object,
            built by $make,
            snapshot: $snapshot,
            value: $record,
            id: $id = $core_id,
            read: $crate::live_reads::LiveDetail<$record, $core_id>,
            core: $record,
            converted by std::convert::identity,
        }
    };
    (
        $(#[cfg($cfg:meta)])?
        object: $object:ident,
        built by $make:ident,
        snapshot: $snapshot:ident,
        value: $bridge_value:ty,
        id: $id:ty = $core_id:ty,
        read: $read:ty,
    ) => {
        $crate::detail_subscription! {
            @build
            $(#[cfg($cfg)])?
            object: $object,
            built by $make,
            snapshot: $snapshot,
            value: $bridge_value,
            id: $id = $core_id,
            read: $read,
            core: <$bridge_value as $crate::DetailValue>::Core,
            converted by <$bridge_value>::from_core,
        }
    };
    (
        @build
        $(#[cfg($cfg:meta)])?
        object: $object:ident,
        built by $make:ident,
        snapshot: $snapshot:ident,
        value: $bridge_value:ty,
        id: $id:ty = $core_id:ty,
        read: $read:ty,
        core: $core:ty,
        converted by $convert:expr,
    ) => {
        /// One value a detail read delivered: the id it was read for, and that
        /// item's detail, or none once no such item exists.
        $(#[cfg($cfg)])?
        #[derive(Debug, Clone, uniffi::Record)]
        pub struct $snapshot {
            pub id: Option<$id>,
            pub value: Option<$bridge_value>,
        }

        $crate::pulled_read! {
            $(#[cfg($cfg)])?
            /// A read that shows nothing until `set_id` names an item.
            $object: $read => $snapshot,
            converted by |snapshot: $crate::live_reads::DetailSnapshot<$core, $core_id>| $snapshot {
                id: snapshot.id.map(<$id>::from),
                value: snapshot.value.map($convert),
            },
            built by $make
        }

        $(#[cfg($cfg)])?
        #[uniffi::export]
        impl $object {
            /// Show `id` from now on. A view that stops showing anything
            /// cancels the read rather than pointing it at nothing.
            pub fn set_id(&self, id: $id) -> Result<(), $crate::BridgeError> {
                self.inner
                    .set(Some(<$core_id>::from(id)))
                    .map(|_revision| ())
                    .map_err($crate::BridgeError::from)
            }
        }
    };
}

/// The core detail each bridge detail mirrors.
pub trait DetailValue {
    type Core;
}
