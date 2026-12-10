#!/bin/sh
# Creates a self-signed code-signing certificate named "Happy Telex Dev" in
# your login keychain. Run it once; then build with
#   scripts/build-mac.sh --native --sign "Happy Telex Dev"
# and macOS keeps the Accessibility permission across rebuilds (D19).
#
# Usage: scripts/make-dev-cert.sh [--keychain <file>] [--name "<name>"]
#
# The certificate and its private key live only in the keychain. Nothing is
# written to the repository; the temporary files are deleted on exit.
# macOS asks for your login password twice: once to trust the certificate for
# code signing (without that trust, macOS refuses the Accessibility permission
# for the app; the error in the system log is -67050), and later, at the first
# signed build, to let codesign use the key: choose "Always Allow".
#
# To remove it later: open Keychain Access, find "Happy Telex Dev" under
# My Certificates, and delete it.
set -eu

name="Happy Telex Dev"
keychain="$HOME/Library/Keychains/login.keychain-db"
while [ $# -gt 0 ]; do
    case "$1" in
        --keychain) [ $# -ge 2 ] || { echo "--keychain needs a file" >&2; exit 2; }
                    keychain="$2"; shift 2 ;;
        --name) [ $# -ge 2 ] || { echo "--name needs a value" >&2; exit 2; }
                name="$2"; shift 2 ;;
        -h|--help) sed -n '2,18p' "$0"; exit 0 ;;
        *) echo "Unknown option: $1 (try --help)" >&2; exit 2 ;;
    esac
done

if [ ! -f "$keychain" ]; then
    echo "Keychain not found: $keychain" >&2
    exit 1
fi

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT INT TERM
chmod 700 "$work"

# True when macOS accepts the certificate for code signing (it is trusted).
# An untrusted self-signed certificate still signs, but macOS then refuses the
# Accessibility permission for the app it signed.
is_trusted() {
    security find-identity -v -p codesigning "$keychain" 2>/dev/null | grep -q "\"$name\""
}

# Trusts the certificate for code signing only, for this user. macOS asks for
# the login password.
trust() {
    echo "Trusting \"$name\" for code signing. macOS will ask for your password."
    security add-trusted-cert -r trustRoot -p codeSign -k "$keychain" "$1"
}

# Already there? Never replace it, so the certificate (and the permission tied
# to it) never changes by accident. Only add the trust if it is missing.
if security find-certificate -c "$name" "$keychain" >/dev/null 2>&1; then
    if is_trusted; then
        echo "A certificate named \"$name\" is already in $keychain and trusted. Nothing to do."
        exit 0
    fi
    security find-certificate -c "$name" -p "$keychain" > "$work/existing.pem"
    trust "$work/existing.pem"
    is_trusted || { echo "\"$name\" is still not trusted for code signing." >&2; exit 1; }
    echo "\"$name\" is now trusted for code signing."
    exit 0
fi

# Apple's LibreSSL writes a .p12 that `security import` reads; a Homebrew
# OpenSSL 3+ would need extra legacy flags.
openssl=/usr/bin/openssl

cat > "$work/cert.cnf" <<CNF
[req]
distinguished_name = dn
prompt = no
x509_extensions = ext
[dn]
CN = $name
[ext]
basicConstraints = critical, CA:false
keyUsage = critical, digitalSignature
extendedKeyUsage = critical, codeSigning
subjectKeyIdentifier = hash
CNF

# Valid for 10 years. A new certificate would mean granting Accessibility again.
"$openssl" req -x509 -newkey rsa:2048 -nodes -days 3650 \
    -config "$work/cert.cnf" -keyout "$work/key.pem" -out "$work/cert.pem" 2>/dev/null

# The .p12 only carries the key into the keychain; its password is random and
# the file is deleted on exit.
pass="$("$openssl" rand -hex 16)"
"$openssl" pkcs12 -export -inkey "$work/key.pem" -in "$work/cert.pem" \
    -name "$name" -passout "pass:$pass" -out "$work/dev.p12"

# -T: let codesign use the key without asking each time.
security import "$work/dev.p12" -k "$keychain" -f pkcs12 -P "$pass" \
    -T /usr/bin/codesign >/dev/null

trust "$work/cert.pem"
is_trusted || { echo "\"$name\" was created but is not trusted for code signing." >&2; exit 1; }

echo "Created \"$name\" in $keychain, trusted for code signing."
echo "Build with: scripts/build-mac.sh --native --sign \"$name\""
