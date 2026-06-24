#!/usr/bin/env bash
set -euo pipefail

CargoToml="Cargo.toml"
DistDir="dist"

# Read and bump version
current=$(grep -oP 'version = "\K[^"]+' "$CargoToml")
if [[ -z "$current" ]]; then
  echo "Could not find version in Cargo.toml"
  exit 1
fi

major="${current%%.*}"
rest="${current#*.}"
minor="${rest%%.*}"
patch="${rest##*.}"
new_patch=$((patch + 1))
new_version="${major}.${minor}.${new_patch}"

echo "Bumping version: $current -> $new_version"
sed -i "s/version = \"$current\"/version = \"$new_version\"/" "$CargoToml"

# Build release
echo "Building release..."
cargo build --release

# Determine platform
arch="$(uname -m)"
case "$arch" in
  x86_64|amd64) arch="x86_64" ;;
  aarch64|arm64) arch="aarch64" ;;
  *) echo "Unknown arch: $arch"; exit 1 ;;
esac

os="$(uname -s | tr '[:upper:]' '[:lower:]')"
case "$os" in
  linux)   os="linux" ;;
  darwin)  os="macos" ;;
  *) echo "Unknown OS: $os"; exit 1 ;;
esac

ext=""
archive_name="k8s-installer-v${new_version}-${arch}-${os}"

# Copy to dist
mkdir -p "$DistDir"
cp "target/release/k8s-installer${ext}" "${DistDir}/${archive_name}"
cp "target/release/k8s-installer${ext}" "${DistDir}/k8s-installer-latest"

# Create tar.gz
cd "$DistDir"
tar czf "${archive_name}.tar.gz" "${archive_name}"
rm "${archive_name}"
cd - > /dev/null

echo ""
echo "Done! v${new_version} built."
echo "  ${DistDir}/${archive_name}.tar.gz"
echo "  ${DistDir}/k8s-installer-latest"
