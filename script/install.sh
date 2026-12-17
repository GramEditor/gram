#!/usr/bin/env bash

set -eu

if [ -z "$BASH_VERSION" ]; then
	echo "error: Not running bash." >&2
	echo "Either run 'bash install.sh' or './install.sh'." >&2
	exit 1
fi

version=$(
	curl -s -X GET -H 'accept: application/json' https://codeberg.org/api/v1/repos/GramEditor/gram/releases/latest |
		grep -o '"tag_name":"[^"]\+"' |
		sed -E -e 's,"tag_name":"([^"]+)",\1,g'
)


if [[ "$OSTYPE" == "darwin"* ]]; then
	echo "error: This script can't install for Mac OS." >&2
	gram_download_url="https://codeberg.org/GramEditor/gram/releases/download/$version"
	echo "Latest release is available from: $gram_download_url" >&2
fi

err() {
	echo "$1" >&2
	exit 1
}

has_command() {
	if ! command -v "$1"; then
		err "Required command not found: $1"
	fi
}

usage() {
	echo "
Usage: ${0##*/} [options] [BUNDLE]
Install Gram on Linux from a tar bundle.

Options:
  -h, --help          Display this help and exit.
  --build             Build the tar bundle before installation.
  --build-remote      Build the remote_server binary
  --download          Download the release tarball only
  --prefix PREFIX     Install into PREFIX (default ~/.local).
  "
}

GRAM_BUILD_TARBALL=false
GRAM_DOWNLOAD_ONLY=false
GRAM_BUILD_REMOTE=false
GRAM_INSTALL_PREFIX="$HOME/.local"
GRAM_BUNDLE_FILE=""

while [[ $# -gt 0 ]]; do
	case $1 in
	-h | --help)
		usage
		exit 0
		;;
	--build)
		GRAM_BUILD_TARBALL=true
		shift
		;;
	--build-remote)
		GRAM_BUILD_REMOTE=true
		shift
		;;
	--download)
		GRAM_DOWNLOAD_ONLY=true
		shift
		;;
	--prefix)
		shift
		[[ $# -lt 1 ]] && err "Expected PREFIX"
		GRAM_INSTALL_PREFIX="$1"
		shift
		;;
	--)
		shift
		break
		;;
	-*)
		echo "Unknown option: $1" >&2
		usage
		exit 1
		;;
	*)
		if [[ $# -gt 1 ]]; then
			err "Too many arguments, expected [BUNDLE]"
		fi
		if [[ $# -eq 1 ]]; then
			GRAM_BUNDLE_FILE="$1"
			shift
		fi
		;;
	esac
done

host_line="$(rustc --version --verbose | grep "host")"
target_triple=${host_line#*: }
arch="$(printf '%s' "$target_triple" | awk -F - '{print $1}')"

target_dir="${CARGO_TARGET_DIR:-target}"

if [[ "$GRAM_BUILD_TARBALL" = "true" ]]; then
	no_build_flag=""
	if [ "$GRAM_BUILD_REMOTE" = false ]; then
		no_build_flag="--no-build-remote"
	fi

	./script/bundle-linux.sh --tarball $no_build_flag
	GRAM_BUNDLE_FILE="${target_dir}/release/gram-linux-$arch.tar.gz"
elif [ "$GRAM_BUNDLE_FILE" = "" ]; then
	GRAM_BUNDLE_FILE="gram-linux-$arch-$version.tar.gz"
	gram_download_url="https://codeberg.org/GramEditor/gram/releases/download/$version/$GRAM_BUNDLE_FILE"
	echo "This script will try to download the latest release of Gram from codeberg.org."
	echo "To download manually, run:"
	echo "curl -fL -O \"$gram_download_url\""
	if [[ "$GRAM_DOWNLOAD_ONLY" = "true" ]]; then
		read -p "Download? [Yn] " -n 1 -r
	else
		read -p "Download and install? [Yn] " -n 1 -r
	fi
	echo
	if [[ $REPLY =~ ^[Yy]$ ]]; then
		curl -fL -O "$gram_download_url"
	else
		exit 1
	fi
	if [[ "$GRAM_DOWNLOAD_ONLY" = "true" ]]; then
		exit 0
	fi
fi
[[ ! -f "$GRAM_BUNDLE_FILE" ]] && err "$GRAM_BUNDLE_FILE not found, exiting..."

channel=stable
if tar ztf "$GRAM_BUNDLE_FILE" | head -1 | grep -q "dev"; then
	channel=dev
fi
appid="app.liten.Gram"
suffix=""
if [ "$channel" != "stable" ]; then
	suffix="-$channel"
	appid="app.liten.Gram-Dev"
fi
mkdir -p "$GRAM_INSTALL_PREFIX/gram$suffix.app"
mkdir -p "$GRAM_INSTALL_PREFIX/bin" "$GRAM_INSTALL_PREFIX/share/applications" "$GRAM_INSTALL_PREFIX/share/icons"
tar -xzf "$GRAM_BUNDLE_FILE" -C "$GRAM_INSTALL_PREFIX/"

ln -sf "$GRAM_INSTALL_PREFIX/gram$suffix.app/bin/gram" "$GRAM_INSTALL_PREFIX/bin/gram"

desktop_file_path="$GRAM_INSTALL_PREFIX/share/applications/${appid}.desktop"
src_dir="$GRAM_INSTALL_PREFIX/gram$suffix.app/share/applications"
desktop_source="$src_dir/$appid.desktop"
install -m644 "$desktop_source" "$desktop_file_path"

# Keep Icon as a theme name and install icons in the standard theme directories.
icon_theme_dir="$GRAM_INSTALL_PREFIX/share/icons/hicolor"
bundle_icons="$GRAM_INSTALL_PREFIX/gram$suffix.app/share/icons/hicolor"
install -Dm644 "$bundle_icons/scalable/apps/$appid.svg" "$icon_theme_dir/scalable/apps/$appid.svg"
install -Dm644 "$bundle_icons/symbolic/apps/$appid-symbolic.svg" "$icon_theme_dir/symbolic/apps/$appid-symbolic.svg"
# Notify cached icon lookups that the theme contents changed.
touch "$icon_theme_dir"

gram_executable="$GRAM_INSTALL_PREFIX/gram$suffix.app/bin/gram"
# Quote the executable for desktop Exec keys, then escape sed replacements.
exec_value=$(printf '%s' "$gram_executable" | sed -e 's/\\/\\\\\\\\/g' -e 's/["`$]/\\\\&/g')
exec_value="\"$exec_value\""
exec_value=$(printf '%s' "$exec_value" | sed 's/[\\&|]/\\&/g')
tryexec_value=$(printf '%s' "$gram_executable" | sed -e 's/\\/\\\\/g' -e 's/[\\&|]/\\&/g')
sed -i -e "s|^Exec=gram |Exec=$exec_value |" \
	-e "s|^TryExec=gram$|TryExec=$tryexec_value|" "$desktop_file_path"

if command -v update-desktop-database >/dev/null 2>&1; then
	update-desktop-database "$GRAM_INSTALL_PREFIX/share/applications" ||
		printf '%s\n' 'Warning: could not refresh the desktop database.' >&2
fi

echo "Installation to $GRAM_INSTALL_PREFIX complete."
