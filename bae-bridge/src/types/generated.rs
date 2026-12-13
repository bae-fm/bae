//! The records that the screens' reads generate, declared for uniffi. Each
//! crate whose reads declare records passes them here through its records
//! macro, and `remote_records!` declares each one remote under its own name,
//! so nobody writes a record's bridge copy by hand.

use bae_bridge_shared::remote_records;

bae_views::bae_views_records!(remote_records);
bae_bridge_records!(remote_records);
