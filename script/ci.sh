#!/bin/sh
set -eu

script_dir="$(cd "$(dirname "$0")" && pwd)"
cd "$script_dir/.."

usage() {
	cat <<'EOF'
Usage: ./script/ci.sh <command> [args...]

Commands:
	prepare [ci|release]  Install Linux dependencies and CI tools
	test [args...]        Run the test with cargo-nextest
	package               Build .deb/.rpm and publish them to the package registry
EOF
}

command="${1:-}"
if [ "$command" = "" ] || [ "$command" = "-h" ] || [ "$command" = "--help" ]; then
	usage
	exit 0
fi
shift

config() {
	mkdir -p ../.cargo
	cp ./.cargo/ci-config.toml ../.cargo/config.toml
}

prepare() {
	mode=${1:-ci}
	case "$mode" in
	ci | release) ;;
	*)
		echo "Usage: $0 prepare [ci|release]" >&2
		exit 1
		;;
	esac

	config

	./script/linux.sh

	if [ "$mode" = ci ] && ! command -v cargo-nextest >/dev/null 2>&1; then
		archive=$(mktemp)
		curl -fLsS --output "$archive" https://get.nexte.st/latest/linux
		tar zxf "$archive" -C "$HOME/.cargo/bin"
		rm -f "$archive"
	fi

	if [ "$mode" = release ]; then
		command -v cargo-deb >/dev/null 2>&1 || cargo install cargo-deb
		command -v cargo-generate-rpm >/dev/null 2>&1 || cargo install cargo-generate-rpm
	fi
}

test_suite() {
	config

	if command -v cargo-nextest >/dev/null 2>&1; then
		exec cargo nextest run --workspace --no-fail-fast --success-output never --show-progress none "$@"
	fi
	exec cargo test --workspace --no-fail-fast "$@"
}

package() {
	: "${TOKEN:?TOKEN is not set}"

	prepare release
	./script/bundle-linux.sh --deb --rpm

	deb_path=$(find target -name '*.deb' -print -quit)
	rpm_path=$(find target -name '*.rpm' -print -quit)
	if [ -z "$deb_path" ] || [ -z "$rpm_path" ]; then
		echo "Error: no .deb/.rpm found under target/" >&2
		exit 1
	fi

	echo "Uploading $deb_path"
	curl --fail-with-body --silent --show-error --user "krig:$TOKEN" --upload-file "$deb_path" \
		'https://codeberg.org/api/packages/GramEditor/debian/pool/gram/release/upload'

	echo "Uploading $rpm_path"
	curl --fail-with-body --silent --show-error --user "krig:$TOKEN" --upload-file "$rpm_path" \
		'https://codeberg.org/api/packages/GramEditor/rpm/upload?sign=true'
}

case "$command" in
prepare) prepare "$@" ;;
test) test_suite "$@" ;;
package) package "$@" ;;
*)
	echo "Unknown command: $command" >&2
	usage >&2
	exit 2
	;;
esac
