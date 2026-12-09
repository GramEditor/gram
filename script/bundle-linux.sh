#!/usr/bin/env bash
set -euo pipefail
shopt -s extglob

if [ -z "${CI:-}" ]; then
	set -x
fi

help_info() {
	echo "
Usage: ${0##*/} [options]
Build Linux packages for Gram.

At least one of --tarball, --deb, --AppImage, --arch or --rpm must be specified.

Options:
  -h, --help          Display this help and exit
  --no-build          Skip building binaries (assume they're already built)
  --no-build-remote   Skip building the remote_server binary
  --flatpak           Set GRAM_BUNDLE_TYPE=flatpak so that this can be included in system info
  --tarball           Build a release .tar.gz archive
  --deb               Build a .deb package
  --rpm               Build a .rpm package
  --arch              Build an Arch package
  --appimage          Build an AppImage
"
}

DO_BUILD=true
BUILD_REMOTE=true
DO_TARBALL=false
DO_DEB=false
DO_APPIMAGE=false
DO_RPM=false
DO_ARCH=false

while [[ $# -gt 0 ]]; do
	case $1 in
	-h | --help)
		help_info
		exit 0
		;;
	--flatpak)
		export GRAM_BUNDLE_TYPE=flatpak
		shift
		;;
	--appimage)
		export DO_APPIMAGE=true
		export DO_DEB=true
		shift
		;;
	--no-build)
		DO_BUILD=false
		BUILD_REMOTE=false
		shift
		;;
	--no-build-remote)
		BUILD_REMOTE=false
		shift
		;;
	--tarball)
		DO_TARBALL=true
		shift
		;;
	--deb)
		DO_DEB=true
		shift
		;;
	--rpm)
		DO_RPM=true
		shift
		;;
	--arch)
		DO_ARCH=true
		shift
		;;
	--)
		shift
		break
		;;
	-*)
		echo "Unknown option: $1" >&2
		help_info
		exit 1
		;;
	*)
		echo "Error: Unexpected argument: $1" >&2
		help_info
		exit 1
		;;
	esac
done

# Throw error if no arguments given
if [[ "$DO_TARBALL" == "false" && "$DO_DEB" == "false" && "$DO_RPM" == "false" && "$DO_APPIMAGE" == "false" && "$DO_ARCH" == "false" ]]; then
	echo "Error: At least one of --tarball, --deb, --appimage, --arch or --rpm must be specified." >&2
	help_info
	exit 1
fi

# Check if cargo-deb is installed
if [ "${DO_DEB}" == "true" ]; then
	cargo deb --help >/dev/null 2>&1 || (echo "cargo-deb is not installed" && exit 1)
fi

# Check if cargo-generate-rpm is installed
if [ "${DO_RPM}" == "true" ]; then
	cargo generate-rpm --help >/dev/null 2>&1 || (echo "cargo-generate-rpm is not installed" && exit 1)
fi

# Check if pkg2appimage (https://github.com/AppImageCommunity/pkg2appimage) is installed
if [ "${DO_APPIMAGE}" == "true" ]; then
	gram_dir=$(pwd)
	export gram_dir
	PKG2APPIMAGE_CMD="${PKG2APPIMAGE_PATH:-$(command -v pkg2appimage || true)}"
	if [ -z "${PKG2APPIMAGE_CMD}" ]; then
		echo "Error: pkg2appimage not found. Set PKG2APPIMAGE_PATH or install pkg2appimage from here: https://github.com/AppImageCommunity/pkg2appimage" >&2
		exit 1
	fi
fi

# Check if on Arch Linux
if [ "${DO_ARCH}" == "true" ]; then
	if ! grep -q "Arch Linux" /etc/os-release; then
		echo "Building an Arch package will only work on Arch Linux" && exit 1
	fi
fi

export GRAM_BUNDLE=true

arch=$(uname -m)
version_info=$(rustc --version --verbose)
host_line=$(echo "$version_info" | grep host)
target_triple=${host_line#*: }
export target_triple

if command -v gcc >/dev/null; then
	# work around incompatibility with newer GCC:
	# https://github.com/zed-industries/zed/issues/24880
	currentversion="$(gcc -dumpversion)"
	requiredversion="14"
	if [ "$(printf '%s\n' "$requiredversion" "$currentversion" | sort -V | head -n1)" = "$requiredversion" ]; then
		echo "Handle GCC version 14+ when compiling remote server..."
		export AWS_LC_SYS_CC=clang
		export REMOTE_SERVER_TARGET=$target_triple
	fi
fi

channel=$(<crates/gram/RELEASE_CHANNEL)
target_dir="${CARGO_TARGET_DIR:-target}"
version="$(script/get-crate-version.sh gram)"
RELEASE_VERSION="${version}"
export RELEASE_VERSION

musl_triple=${target_triple/-gnu/-musl}
remote_server_triple=${REMOTE_SERVER_TARGET:-"${musl_triple}"}

if command -v rustup >/dev/null 2>&1; then
	rustup target add "$remote_server_triple"
fi

if command -v clang &>/dev/null; then
	CC=${CC:-$(command -v clang)}
	export CC
fi

if [ "$DO_BUILD" = "true" ]; then
	RUSTFLAGS="${RUSTFLAGS:-} -C link-args=-Wl,--disable-new-dtags,-rpath,\$ORIGIN/../lib"
	# env RUSTFLAGS replaces target.*.rustflags from cargo config, so re-add mold
	if command -v mold &>/dev/null && command -v clang &>/dev/null; then
		RUSTFLAGS="${RUSTFLAGS} -C linker=clang -C link-arg=-fuse-ld=mold"
	fi
	export RUSTFLAGS
	cargo build --release --target "${target_triple}" --package gram --package cli

	# Build remote_server separately to prevent feature unification from other crates
	# from influencing dynamic libraries required by it.
	if [[ "$remote_server_triple" == "$musl_triple" ]]; then
		RUSTFLAGS="${RUSTFLAGS:-} -C target-feature=+crt-static"
		export RUSTFLAGS
	fi

	if [ "$BUILD_REMOTE" = "true" ]; then
		cargo build --release --target "${remote_server_triple}" --package remote_server
	fi
fi

# Ensure that remote_server does not depend on libssl nor libcrypto.
remote_server_path="${target_dir}/${remote_server_triple}/release/remote_server"
if [ -f "$remote_server_path" ]; then
	remote_server_libs=$(ldd "$remote_server_path" 2>/dev/null || true)
	if grep -Eq 'libcrypto|libssl' <<<"$remote_server_libs"; then
		if [[ "$remote_server_triple" == *-musl ]]; then
			echo "Error: remote_server still depends on libssl or libcrypto" && exit 1
		else
			echo "Info: Using non-musl remote-server build"
		fi
	fi
fi

export DO_STARTUP_NOTIFY="true"
export APP_CLI="gram"
export APP_ID="app.liten.Gram"
export APP_ARGS="%U"
if [[ "$channel" == "dev" ]]; then
	export APP_NAME="Gram Dev"
	export APP_ID="app.liten.Gram-Dev"
else
	export APP_NAME="Gram"
fi
export APP_ICON="$APP_ID"

write_desktop_file() {
	envsubst <"crates/gram/resources/gram.desktop.in" | sed "s/^StartupWMClass=.*/StartupWMClass=$APP_ID/" >"$1"
}

suffix=""
if [ "$channel" != "stable" ]; then
	suffix="-$channel"
fi

# Strip debug symbols (keeps symbol table for backtraces)
if [ -f "${target_dir}/${target_triple}/release/gram" ]; then
	objcopy --strip-debug "${target_dir}/${target_triple}/release/gram"
fi
if [ -f "${target_dir}/${target_triple}/release/cli" ]; then
	objcopy --strip-debug "${target_dir}/${target_triple}/release/cli"
fi
if [ -f "${target_dir}/${remote_server_triple}/release/remote_server" ]; then
	objcopy --strip-debug "${target_dir}/${remote_server_triple}/release/remote_server"
fi

# Bundle tarball
if [ "$DO_TARBALL" = "true" ]; then
	temp_dir=$(mktemp -d)
	gram_dir="${temp_dir}/gram${suffix}.app"
	mkdir -p "${gram_dir}/bin" "${gram_dir}/libexec"
	cp "${target_dir}/${target_triple}/release/gram" "${gram_dir}/libexec/gram-editor"
	cp "${target_dir}/${target_triple}/release/cli" "${gram_dir}/bin/gram"

	mkdir -p "${gram_dir}/lib"
	ldd "${target_dir}/${target_triple}/release/gram" |
		grep '^\s*.\+ => .\+ (.\+)$' |
		sed -e 's,\s*.\+ => \(.\+\) (.\+),\1,g' |
		grep -v '\<\(libstdc++.so\|libc.so\|libgcc_s.so\|libm.so\|libpthread.so\|libdl.so\)' |
		xargs -I{} cp {} "${gram_dir}/lib/"

	mkdir -p "${gram_dir}/share/icons/hicolor/scalable/apps"
	mkdir -p "${gram_dir}/share/icons/hicolor/symbolic/apps"
	icon="crates/gram/resources/app.liten.Gram.svg"
	if [[ "$channel" == "dev" ]]; then
		icon="crates/gram/resources/app.liten.Gram.Devel.svg"
	fi
	cp "$icon" "${gram_dir}/share/icons/hicolor/scalable/apps/$APP_ID.svg"
	cp "crates/gram/resources/app.liten.Gram-symbolic.svg" "${gram_dir}/share/icons/hicolor/symbolic/apps/$APP_ID-symbolic.svg"

	mkdir -p "${gram_dir}/share/applications"
	write_desktop_file "${gram_dir}/share/applications/$APP_ID.desktop"
	chmod +x "${gram_dir}/share/applications/$APP_ID.desktop"

	cp "assets/licenses.md" "${gram_dir}/licenses.md"

	archive="gram-linux-${arch}.tar.gz"
	rm -f "${target_dir}"/release/gram?(+([-[:alnum:]]))-linux-"$(uname -m)".tar.gz
	tar -czvf "${target_dir}/release/${archive}" -C "${temp_dir}" "gram${suffix}.app"

	if [ "$BUILD_REMOTE" = "true" ]; then
		gzip -f --stdout --best "${target_dir}/${remote_server_triple}/release/remote_server" \
			>"${target_dir}/gram-remote-server-linux-${arch}.gz"
	fi
fi

# Bundle .deb package
if [ "$DO_DEB" = "true" ]; then
	# Native package metadata installs the common application icon.
	export APP_ICON="app.liten.Gram"
	write_desktop_file "crates/gram/resources/gram.desktop"
	CARGO_TARGET_DIR="${target_dir}/${target_triple}" cargo deb -p gram --no-build --compress-type xz

	# Bundle AppImage from .deb package
	if [ "$DO_APPIMAGE" = "true" ]; then
		envsubst <"crates/gram/resources/appimage/recipe.yaml.in" >"/tmp/recipe.yaml"
		$PKG2APPIMAGE_CMD "/tmp/recipe.yaml"
		mkdir -p "target/${target_triple}/AppImage"
		mv out/Gram*.AppImage -t "target/${target_triple}/AppImage/"
		rm -r out gram .AppDir
	fi
fi

# Bundle .rpm package
if [ "$DO_RPM" = "true" ]; then
	# Native package metadata installs the common application icon.
	export APP_ICON="app.liten.Gram"
	write_desktop_file "crates/gram/resources/gram.desktop"
	cargo generate-rpm -p crates/gram --target-dir "${target_dir}/${target_triple}" --payload-compress "${GRAM_RPM_COMPRESSION:=zstd}"
fi

# Bundle Arch package
if [ "$DO_ARCH" = "true" ]; then
	envsubst "$RELEASE_VERSION" <"crates/gram/resources/arch/PKGBUILD.in" >"crates/gram/resources/arch/PKGBUILD"
	updpkgsums crates/gram/resources/arch/PKGBUILD
	makepkg -sc -D crates/gram/resources/arch
	mkdir -p "${target_dir}/${target_triple}"/arch
	cp crates/gram/resources/arch/gram-bin*pkg.tar.zst "${target_dir}/${target_triple}"/arch
fi
