#!/bin/sh
# Answers the `cargo metadata` call of gpui_platform_apple's build script
# (MODULE.bazel) with the one package it looks for: gpui, whose manifest
# GPUI_MANIFEST names.
printf '{"packages":[{"name":"gpui","manifest_path":"%s"}]}\n' "$GPUI_MANIFEST"
