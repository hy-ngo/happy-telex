#!/bin/bash
# Creates the certificate that signs every public .dmg (D64) and stores it in
# this repository's GitHub secrets. The owner runs it ONCE, ever.
#
# Every release must be signed with the same certificate: macOS remembers the
# Accessibility permission by it. A new certificate means every user has to
# grant the permission again. So this script never replaces an existing one.
#
# Usage: scripts/make-release-cert.sh
#
# You choose a password. The script writes ~/happyTelex-release.p12 (the
# certificate and its private key, locked with that password) as your backup
# and sets two GitHub secrets: MAC_CERT_P12_BASE64 and MAC_CERT_PASSWORD.
# Keep the file and the password somewhere safe, never in the repository.
# Nothing is added to your keychain. Needs the GitHub CLI (gh), signed in.
set -euo pipefail

case "${1:-}" in
    "") ;;
    -h|--help) sed -n '2,16p' "$0"; exit 0 ;;
    *) echo "Unknown option: $1 (try --help)" >&2; exit 2 ;;
esac

cd "$(dirname "$0")/.."
backup="$HOME/happyTelex-release.p12"

secrets="$(gh secret list)" || { echo "Cannot read the GitHub secrets. Sign in first: gh auth login" >&2; exit 1; }
if grep -q '^MAC_CERT_' <<<"$secrets"; then
    echo "GitHub already has a release certificate. Not replacing it." >&2; exit 1
fi
if [ -e "$backup" ]; then
    echo "$backup already exists. Not replacing it." >&2; exit 1
fi

read -r -s -p "Choose a password for the certificate (at least 12 characters): " P12_PASSWORD; echo
[ "${#P12_PASSWORD}" -ge 12 ] || { echo "Too short. Nothing was created." >&2; exit 1; }
read -r -s -p "Type it again: " again; echo
[ "$P12_PASSWORD" = "$again" ] || { echo "The two passwords differ. Nothing was created." >&2; exit 1; }
export P12_PASSWORD

umask 077
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

cat > "$work/cert.cnf" <<CNF
[req]
distinguished_name = dn
prompt = no
x509_extensions = ext
[dn]
CN = happyTelex Release
[ext]
basicConstraints = critical, CA:false
keyUsage = critical, digitalSignature
extendedKeyUsage = critical, codeSigning
subjectKeyIdentifier = hash
CNF

# Apple's LibreSSL writes a .p12 that `security import` can read. Valid for
# 20 years, because it can never be renewed without losing the permission.
openssl=/usr/bin/openssl
"$openssl" req -x509 -newkey rsa:2048 -nodes -days 7300 \
    -config "$work/cert.cnf" -keyout "$work/key.pem" -out "$work/cert.pem" 2>/dev/null
"$openssl" pkcs12 -export -inkey "$work/key.pem" -in "$work/cert.pem" \
    -name "happyTelex Release" -passout env:P12_PASSWORD -out "$work/release.p12"

cp "$work/release.p12" "$backup"
base64 -i "$backup" | gh secret set MAC_CERT_P12_BASE64
printf '%s' "$P12_PASSWORD" | gh secret set MAC_CERT_PASSWORD

echo
echo "Done. GitHub can now sign releases."
echo "Back up this file and its password: $backup"
"$openssl" x509 -in "$work/cert.pem" -noout -fingerprint -sha1
