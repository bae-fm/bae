//! [`forward!`](crate::forward), the exported calls of an object that runs its
//! work on its `runtime`.

/// The exported methods of `$object` that are one call, into the services
/// behind it or into a part of the open library.
///
/// Two shapes. An `async` method runs its body on the library's runtime,
/// through the object's `runtime`, an
/// [`OperationRuntime`](crate::OperationRuntime), and
/// reports a [`$crate::BridgeError`], and counts as a change on its way until
/// it returns ([`OperationRuntime::call`](crate::OperationRuntime::call)); a
/// `sync` one is a plain forward. Each block names the object itself — a
/// macro's own `self` is not the caller's, so the
/// bodies say `this`.
///
/// Both arms write the `#[uniffi::export]` block, because the export is a proc
/// macro and would otherwise see the macro call rather than the methods.
#[macro_export]
macro_rules! forward {
    (
        $(#[$block:meta])*
        $object:ident: async $this:ident => {
            $(
                $(#[$method:meta])*
                fn $name:ident($($arg:ident: $arg_type:ty),* $(,)?) -> $ret:ty $body:block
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
                        .call(concat!(stringify!($object), ".", stringify!($name)), move || {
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
