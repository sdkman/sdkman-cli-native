#!/usr/bin/env bash
set -euo pipefail

bare_version='^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$'

if [[ $# -ne 1 ]] || ! [[ "$1" =~ $bare_version ]]; then
	echo "usage: set-version.sh X.Y.Z" >&2
	exit 1
fi
version="$1"

root="$(cd "$(dirname "$0")/.." && pwd)"
cargo_toml="$root/Cargo.toml"
cargo_lock="$root/Cargo.lock"

trap 'rm -f "$cargo_toml.tmp" "$cargo_lock.tmp"' EXIT

awk -v version="$version" '
/^\[/ { in_package = ($0 ~ /^\[package\][ \t\r]*$/) }
in_package && !done && /^version[ \t]*=/ {
	cr = ($0 ~ /\r$/) ? "\r" : ""
	print "version = \"" version "\"" cr
	done = 1
	next
}
{ print }
END { if (!done) { print "no [package] version in Cargo.toml" > "/dev/stderr"; exit 1 } }
' "$cargo_toml" >"$cargo_toml.tmp"

awk -v version="$version" '
after_name {
	after_name = 0
	if ($0 ~ /^version[ \t]*=/) {
		cr = ($0 ~ /\r$/) ? "\r" : ""
		print "version = \"" version "\"" cr
		done = 1
		next
	}
}
/^name = "sdkman-cli-native"[ \t\r]*$/ && !done { after_name = 1 }
{ print }
END { if (!done) { print "no sdkman-cli-native version in Cargo.lock" > "/dev/stderr"; exit 1 } }
' "$cargo_lock" >"$cargo_lock.tmp"

mv "$cargo_toml.tmp" "$cargo_toml"
mv "$cargo_lock.tmp" "$cargo_lock"
