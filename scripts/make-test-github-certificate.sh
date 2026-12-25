#!/usr/bin/env bash
# Make the certificates of an upgrade test's stand-in for GitHub
# (serve-test-release.py) in FOLDER: authority.pem, an authority of the test's
# own for the system to trust, and server.pem with server.key, the certificate of
# github.com and api.github.com that the authority signs.
# Usage: make-test-github-certificate.sh FOLDER
set -euo pipefail

cd "$1"
# Git Bash on Windows would rewrite a subject as a path.
export MSYS2_ARG_CONV_EXCL='/CN='
{
    openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj '/CN=bae upgrade test' -keyout authority.key -out authority.pem
    openssl req -newkey rsa:2048 -nodes -subj '/CN=github.com' -keyout server.key -out server.csr
    printf '%s\n' 'subjectAltName=DNS:github.com,DNS:api.github.com' 'extendedKeyUsage=serverAuth' \
        'basicConstraints=CA:FALSE' >server.extensions
    openssl x509 -req -days 1 -in server.csr -CA authority.pem -CAkey authority.key -CAcreateserial \
        -extfile server.extensions -out server.pem
} 2>openssl.log || { cat openssl.log >&2; exit 1; }
