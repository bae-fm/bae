#!/bin/sh
# Stands in for `cargo metadata` in the bindings generator's action: uniffi's
# CLI runs cargo metadata to find each crate's uniffi.toml, and an action has
# no Cargo workspace to run it in. The config's [crate-roots] names
# bae-bridge's folder instead, so the empty answer changes nothing.
echo '{"packages":[],"workspace_members":[],"workspace_default_members":[],"resolve":null,"workspace_root":"/","target_directory":"/","version":1}'
