#!/usr/bin/env bash
set -euxo pipefail

help_info() {
	echo "
Usage: ${0##*/} [options]
Build a release .tar.gz for FreeBSD.

Options:
  -h    Display this help and exit.
  "
}

while getopts 'h' flag; do
	case "${flag}" in
	h)
		help_info
		exit 0
		;;
	*)
		echo "Error: Unexpected argument: $1" >&2
		help_info
		exit 1
		;;
	esac
done

export GRAM_BUNDLE=true

# channel=$(<crates/gram/RELEASE_CHANNEL)
target_dir="${CARGO_TARGET_DIR:-target}"

version="$(script/get-crate-version.sh gram)"
# Set RELEASE_VERSION so it's compiled into GPUI and it knows about the version.
export RELEASE_VERSION="${version}"

# commit=$(git rev-parse HEAD | cut -c 1-7)

version_info=$(rustc --version --verbose)
host_line=$(echo "$version_info" | grep host)
target_triple=${host_line#*: }
remote_server_triple=${REMOTE_SERVER_TARGET:-"${target_triple}"}

# musl_triple=${target_triple%-gnu}-musl
# rustup_installed=false
# if command -v rustup >/dev/null 2>&1; then
#     rustup_installed=true
# fi
# if "$rustup_installed"; then
#     rustup target add "$remote_server_triple"
# fi

# export CC=$(which clang)

# Build binary in release mode
export RUSTFLAGS="${RUSTFLAGS:-} -C link-args=-Wl,--disable-new-dtags,-rpath,\$ORIGIN/../lib"
# cargo build --release --target "${target_triple}" --package gram --package cli

# Build remote_server in separate invocation to prevent feature unification from other crates
# from influencing dynamic libraries required by it.
# if [[ "$remote_server_triple" == "$musl_triple" ]]; then
#     export RUSTFLAGS="${RUSTFLAGS:-} -C target-feature=+crt-static"
# fi
cargo build --release --target "${remote_server_triple}" --package remote_server

# Strip debug symbols and save them for upload to DigitalOcean
# objcopy --only-keep-debug "${target_dir}/${target_triple}/release/gram" "${target_dir}/${target_triple}/release/gram.dbg"
# objcopy --only-keep-debug "${target_dir}/${remote_server_triple}/release/remote_server" "${target_dir}/${remote_server_triple}/release/remote_server.dbg"
# objcopy --strip-debug "${target_dir}/${target_triple}/release/gram"
# objcopy --strip-debug "${target_dir}/${target_triple}/release/cli"
# objcopy --strip-debug "${target_dir}/${remote_server_triple}/release/remote_server"

# gzip -f "${target_dir}/${target_triple}/release/gram.dbg"
# gzip -f "${target_dir}/${remote_server_triple}/release/remote_server.dbg"

# if [[ -n "${DIGITALOCEAN_SPACES_SECRET_KEY:-}" && -n "${DIGITALOCEAN_SPACES_ACCESS_KEY:-}" ]]; then
#     upload_to_blob_store_public \
#         "gram-debug-symbols" \
#         "${target_dir}/${target_triple}/release/gram.dbg.gz" \
#         "$channel/gram-$version-${target_triple}.dbg.gz"
#     upload_to_blob_store_public \
#         "gram-debug-symbols" \
#         "${target_dir}/${remote_server_triple}/release/remote_server.dbg.gz" \
#         "$channel/remote_server-$version-${remote_server_triple}.dbg.gz"
# fi

# Ensure that remote_server does not depend on libssl nor libcrypto.
remote_server_path="${target_dir}/${remote_server_triple}/release/remote_server"
if [ -f "$remote_server_path" ]; then
	remote_server_libs=$(ldd "$remote_server_path" 2>/dev/null || true)
	if grep -Eq 'libcrypto|libssl' <<<"$remote_server_libs"; then
		echo "Error: remote_server still depends on libssl or libcrypto" && exit 1
	fi
fi

# suffix=""
# if [ "$channel" != "stable" ]; then
#     suffix="-$channel"
# fi

# Move everything that should end up in the final package
# into a temp directory.
# temp_dir=$(mktemp -d)
# gram_dir="${temp_dir}/gram$suffix.app"

# Binary
# mkdir -p "${gram_dir}/bin" "${gram_dir}/libexec"
# cp "${target_dir}/${target_triple}/release/gram" "${gram_dir}/libexec/gram-editor"
# cp "${target_dir}/${target_triple}/release/cli" "${gram_dir}/bin/gram"

# Libs
# find_libs() {
#     ldd ${target_dir}/${target_triple}/release/gram |
#         cut -d' ' -f3 |
#         grep -v '\<\(libstdc++.so\|libc.so\|libgcc_s.so\|libm.so\|libpthread.so\|libdl.so\)'
# }

# mkdir -p "${gram_dir}/lib"
# rm -rf "${gram_dir}/lib/*"
# cp $(find_libs) "${gram_dir}/lib"

# Icons
# mkdir -p "${gram_dir}/share/icons/hicolor/512x512/apps"
# cp "crates/gram/resources/app-icon$suffix.png" "${gram_dir}/share/icons/hicolor/512x512/apps/gram.png"
# mkdir -p "${gram_dir}/share/icons/hicolor/1024x1024/apps"
# cp "crates/gram/resources/app-icon$suffix@2x.png" "${gram_dir}/share/icons/hicolor/1024x1024/apps/gram.png"

# .desktop
# export DO_STARTUP_NOTIFY="true"
# export APP_CLI="gram"
# export APP_ICON="gram"
# export APP_ARGS="%U"
# if [[ "$channel" == "dev" ]]; then
#     export APP_NAME="Gram Dev"
# else
#     export APP_NAME="Gram"
# fi

# mkdir -p "${gram_dir}/share/applications"
# envsubst <"crates/gram/resources/gram.desktop.in" >"${gram_dir}/share/applications/gram-editor$suffix.desktop"
# chmod +x "${gram_dir}/share/applications/gram$suffix.desktop"

# Copy license so it'll end up in archive too
# cp "assets/licenses.md" "${gram_dir}/licenses.md"

# Create archive out of everything that's in the temp directory
# arch=$(uname -m)
# target="freebsd-${arch}"
# if [[ "$channel" == "dev" ]]; then
#     archive="gram-${commit}-${target}.tar.gz"
# else
#     archive="gram-${target}.tar.gz"
# fi

# rm -rf "${archive}"
# remove_match="gram(-[a-zA-Z0-9]+)?-linux-$(uname -m)\.tar\.gz"
# ls "${target_dir}/release" | grep -E ${remove_match} | xargs -d "\n" -I {} rm -f "${target_dir}/release/{}" || true
# tar -czvf "${target_dir}/release/$archive" -C ${temp_dir} "gram$suffix.app"

gzip -f --stdout --best "${target_dir}/${remote_server_triple}/release/remote_server" >"${target_dir}/gram-remote-server-freebsd-$(uname -m).gz"
