#!/bin/sh
set -eu

script_dir="$(cd "$(dirname "$0")" && pwd)"

usage() {
	cat <<'EOF'
Usage: ./script/dev.sh <target> [args...]

Targets:
	check      Check formatting, clippy, and shellcheck
	clean      Remove cargo artifacts
	debug      Run Gram with GRAM_STATELESS=1
	debug-cli  Run Gram CLI
	deny       Run cargo-deny checks (advisories, bans, licenses, sources)
	fmt        Format all Rust files
	lint       Run clippy
	new-crate  Create a new workspace crate
	test       Run the test suite
	upgrade    Run cargo-upgrade dry run to find outdated dependencies
EOF
}

target="${1:-}"
if [ "$target" = "" ] || [ "$target" = "-h" ] || [ "$target" = "--help" ]; then
	usage
	exit 0
fi
shift

case "$target" in
check)
	cargo fmt --all -- --check
	cargo check --workspace --all-targets --locked
	"$script_dir/check-licenses.sh"
	"$script_dir/shellcheck.sh"
	"$script_dir/clippy.sh"
	;;
clean)
	exec cargo clean "$@"
	;;
debug)
	GRAM_STATELESS=1 exec cargo run "$@"
	;;
debug-cli)
	cargo build -p gram
	exec cargo run -p cli -- --foreground "--gram=${CARGO_TARGET_DIR:-target}/debug/gram" "$@"
	;;
deny)
	if command -v cargo-deny >/dev/null 2>&1; then
		exec cargo deny check advisories bans licenses sources "$@"
	else
		echo "cargo-deny not found." >&2
		exit 1
	fi
	;;
fmt)
	exec cargo fmt --all "$@"
	;;
lint)
	exec "$script_dir/clippy.sh" "$@"
	;;
new-crate)
	exec "$script_dir/new-crate.sh" "$@"
	;;
test)
	if command -v cargo-nextest >/dev/null 2>&1; then
		exec cargo nextest run --workspace --no-fail-fast --locked "$@"
	fi
	echo "cargo-nextest not found, using 'cargo test'." >&2
	exec cargo test --workspace --no-fail-fast --locked "$@"
	;;
upgrade)
	if command -v cargo-upgrade >/dev/null 2>&1; then
		exec cargo upgrade --compatible ignore --incompatible --dry-run "$@"
	else
		echo "cargo-upgrade not found." >&2
		exit 1
	fi
	;;
*)
	echo "Unknown target: $target" >&2
	usage >&2
	exit 2
	;;
esac
