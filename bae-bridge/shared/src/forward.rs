//! [`forward!`](crate::forward), the exported calls of an object that runs its
//! work on its `runtime`.

/// The exported methods of `$object` that are one call, into the services
/// behind it or into a part of the open library.
///
/// Three shapes. A `save` method writes the library's rows, plays included,
/// and returns once each screen read it changed has given the app its new
/// result and the app has asked for the next one
/// ([`OperationRuntime::save`](crate::OperationRuntime::save)). A `read`
/// method writes no row and returns once its work is done
/// ([`OperationRuntime::call`](crate::OperationRuntime::call)). Both run
/// their body on the library's runtime, through the object's `runtime`, an
/// [`OperationRuntime`](crate::OperationRuntime), and report a
/// [`$crate::BridgeError`]. A `sync` method is a plain forward. Each block
/// names the object itself — a macro's own `self` is not the caller's, so the
/// bodies say `this`.
///
/// Each arm writes the `#[uniffi::export]` block, because the export is a proc
/// macro and would otherwise see the macro call rather than the methods.
#[macro_export]
macro_rules! forward {
    // The methods of a `save` or `read` block, each run through the
    // runtime's `$call`.
    (
        @runtime $call:ident:
        $(#[$block:meta])*
        $object:ident: $this:ident => {
            $(
                $(#[$method:meta])*
                fn $name:ident($($arg:ident: $arg_type:ty),*) -> $ret:ty $body:block
            )*
        }
    ) => {
        $(#[$block])*
        #[uniffi::export(async_runtime = "tokio")]
        impl $object {
            $(
                $(#[$method])*
                pub async fn $name(
                    self: std::sync::Arc<Self>,
                    $($arg: $arg_type),*
                ) -> Result<$ret, $crate::BridgeError> {
                    let runtime = self.runtime.clone();
                    runtime
                        .$call(concat!(stringify!($object), ".", stringify!($name)), move || {
                            let $this = self;
                            async move $body
                        })
                        .await
                }
            )*
        }
    };
    (
        $(#[$block:meta])*
        $object:ident: save $this:ident => {
            $(
                $(#[$method:meta])*
                fn $name:ident($($arg:ident: $arg_type:ty),* $(,)?) -> $ret:ty $body:block
            )*
        }
    ) => {
        $crate::forward! {
            @runtime save:
            $(#[$block])*
            $object: $this => {
                $($(#[$method])* fn $name($($arg: $arg_type),*) -> $ret $body)*
            }
        }
    };
    (
        $(#[$block:meta])*
        $object:ident: read $this:ident => {
            $(
                $(#[$method:meta])*
                fn $name:ident($($arg:ident: $arg_type:ty),* $(,)?) -> $ret:ty $body:block
            )*
        }
    ) => {
        $crate::forward! {
            @runtime call:
            $(#[$block])*
            $object: $this => {
                $($(#[$method])* fn $name($($arg: $arg_type),*) -> $ret $body)*
            }
        }
    };
    (
        $(#[$block:meta])*
        $object:ident: sync $this:ident => {
            $(
                $(#[$method:meta])*
                fn $name:ident($($arg:ident: $arg_type:ty),* $(,)?) $(-> $ret:ty)? $body:block
            )*
        }
    ) => {
        $(#[$block])*
        #[uniffi::export]
        impl $object {
            $(
                $(#[$method])*
                pub fn $name(&self, $($arg: $arg_type),*) $(-> $ret)? {
                    let $this = self;
                    $body
                }
            )*
        }
    };
}
