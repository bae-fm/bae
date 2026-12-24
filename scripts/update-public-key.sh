#!/usr/bin/env bash
# Print the public half of the Ed25519 private key that signs update feeds, as
# the app's BAE_UPDATE_PUBLIC_KEY stamp has it: 64 hexadecimal characters.
# Usage: update-public-key.sh PRIVATE_KEY_FILE   (PEM)
set -euo pipefail

# The DER form of an Ed25519 public key ends with the key's 32 bytes.
openssl pkey -in "$1" -pubout -outform DER | tail -c 32 | od -An -v -tx1 | tr -d ' \n'
echo
