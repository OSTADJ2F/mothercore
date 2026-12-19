# Neutral host-path adapter for storefront roots and compatibility-tool folders.
# Sourced by linux/common.sh; no UI or launcher behaviour lives here.

mothercore_storefront_steam_roots() {
  printf '%s\n' \
    "$HOME/.local/share/Steam" \
    "$HOME/.steam/root" \
    "$HOME/.steam/steam" \
    "$HOME/.var/app/com.valvesoftware.Steam/.local/share/Steam"
}

mothercore_storefront_system_compat_tools() {
  printf '%s\n' "${MOTHERCORE_SYSTEM_COMPAT_TOOLS:-/usr/share/steam/compatibilitytools.d}"
}

mothercore_storefront_compat_dir() {
  printf '%s/compatibilitytools.d\n' "$1"
}

mothercore_storefront_compat_tools_dirs() {
  local root
  while IFS= read -r root; do
    mothercore_storefront_compat_dir "$root"
  done < <(mothercore_storefront_steam_roots)
  mothercore_storefront_system_compat_tools
}

mothercore_storefront_library_vdfs() {
  local root="$1"
  printf '%s\n' "$root/steamapps/libraryfolders.vdf" "$root/config/libraryfolders.vdf"
}

mothercore_storefront_library_paths() {
  local vdf="$1"
  [[ -r "$vdf" ]] || return 0
  sed -n 's/^[[:space:]]*"path"[[:space:]]*"\([^"]*\)".*/\1/p' "$vdf" | sed 's/\\\\/\//g'
}

mothercore_storefront_proton_common() {
  printf '%s/steamapps/common\n' "$1"
}
