#!/usr/bin/env bash
set -euo pipefail

VERSION="${1:-1.0.0}"
DIST_DIR="${2:-dist/linux}"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
BIN_DIR="${ROOT_DIR}/target/release"
PKG_DIR="${ROOT_DIR}/packaging/linux"

mkdir -p "${DIST_DIR}"

for bin in omnidb-native omnidb-server; do
  if [[ ! -f "${BIN_DIR}/${bin}" ]]; then
    echo "error: missing ${BIN_DIR}/${bin} (run cargo build --release first)" >&2
    exit 1
  fi
done

WORK="$(mktemp -d)"
trap 'rm -rf "${WORK}"' EXIT

# 1. Portable tar.gz with zero-sudo installer script
TAR_STAGE="${WORK}/omnidb-v${VERSION}-linux-x86_64"
mkdir -p "${TAR_STAGE}"
install -m 0755 "${BIN_DIR}/omnidb-native" "${TAR_STAGE}/omnidb-native"
install -m 0755 "${BIN_DIR}/omnidb-server" "${TAR_STAGE}/omnidb-server"
install -m 0755 "${PKG_DIR}/install.sh" "${TAR_STAGE}/install.sh"
install -m 0644 "${PKG_DIR}/omnidb.desktop" "${TAR_STAGE}/omnidb.desktop"
install -m 0644 "${ROOT_DIR}/assets/omnidb-icon.png" "${TAR_STAGE}/omnidb.png"
tar -C "${WORK}" -czf "${DIST_DIR}/omnidb-v${VERSION}-linux-x86_64.tar.gz" "omnidb-v${VERSION}-linux-x86_64"

# 2. Debian package (.deb)
DEB_STAGE="${WORK}/omnidb_${VERSION}_amd64"
mkdir -p "${DEB_STAGE}/DEBIAN" "${DEB_STAGE}/usr/bin" "${DEB_STAGE}/usr/share/applications" \
  "${DEB_STAGE}/usr/share/icons/hicolor/256x256/apps" "${DEB_STAGE}/usr/share/pixmaps"
install -m 0755 "${BIN_DIR}/omnidb-native" "${DEB_STAGE}/usr/bin/omnidb-native"
install -m 0755 "${BIN_DIR}/omnidb-server" "${DEB_STAGE}/usr/bin/omnidb-server"
install -m 0644 "${PKG_DIR}/omnidb.desktop" "${DEB_STAGE}/usr/share/applications/omnidb.desktop"
install -m 0644 "${ROOT_DIR}/assets/omnidb-icon.png" "${DEB_STAGE}/usr/share/icons/hicolor/256x256/apps/omnidb.png"
install -m 0644 "${ROOT_DIR}/assets/omnidb-icon.png" "${DEB_STAGE}/usr/share/pixmaps/omnidb.png"

cat > "${DEB_STAGE}/DEBIAN/control" <<EOF
Package: omnidb
Version: ${VERSION}
Section: database
Priority: optional
Architecture: amd64
Maintainer: OmniDB Maintainers <maintainers@omnidb.local>
Depends: libc6, libgcc-s1, libgtk-3-0, libdbus-1-3, libxkbcommon0
Description: Universal database client and zero-sudo localhost engine manager
 Includes omnidb-native (pure Rust egui desktop app) and omnidb-server
 (single-binary Axum server with embedded React WebGUI).
EOF

dpkg-deb --build --root-owner-group "${DEB_STAGE}" "${DIST_DIR}/omnidb_${VERSION}_amd64.deb"

# 3. RPM package (.rpm) when rpmbuild is available
if command -v rpmbuild >/dev/null 2>&1; then
  RPM_TOP="${WORK}/rpmbuild"
  mkdir -p "${RPM_TOP}"/{BUILD,RPMS,SOURCES,SPECS,SRPMS}
  cp "${BIN_DIR}/omnidb-native" "${RPM_TOP}/SOURCES/"
  cp "${BIN_DIR}/omnidb-server" "${RPM_TOP}/SOURCES/"
  cp "${PKG_DIR}/omnidb.desktop" "${RPM_TOP}/SOURCES/"
  cp "${ROOT_DIR}/assets/omnidb-icon.png" "${RPM_TOP}/SOURCES/omnidb.png"

  cat > "${RPM_TOP}/SPECS/omnidb.spec" <<EOF
Name:           omnidb
Version:        ${VERSION}
Release:        1%{?dist}
Summary:        Universal database client and zero-sudo localhost engine manager
License:        MIT
BuildArch:      x86_64
%define debug_package %{nil}

Source0:        omnidb-native
Source1:        omnidb-server
Source2:        omnidb.desktop
Source3:        omnidb.png

%description
Includes omnidb-native (pure Rust egui desktop app) and omnidb-server
(single-binary Axum server with embedded React WebGUI).

%install
mkdir -p %{buildroot}%{_bindir}
mkdir -p %{buildroot}%{_datadir}/applications
mkdir -p %{buildroot}%{_datadir}/icons/hicolor/256x256/apps
mkdir -p %{buildroot}%{_datadir}/pixmaps
install -m 0755 %{SOURCE0} %{buildroot}%{_bindir}/omnidb-native
install -m 0755 %{SOURCE1} %{buildroot}%{_bindir}/omnidb-server
install -m 0644 %{SOURCE2} %{buildroot}%{_datadir}/applications/omnidb.desktop
install -m 0644 %{SOURCE3} %{buildroot}%{_datadir}/icons/hicolor/256x256/apps/omnidb.png
install -m 0644 %{SOURCE3} %{buildroot}%{_datadir}/pixmaps/omnidb.png

%files
%{_bindir}/omnidb-native
%{_bindir}/omnidb-server
%{_datadir}/applications/omnidb.desktop
%{_datadir}/icons/hicolor/256x256/apps/omnidb.png
%{_datadir}/pixmaps/omnidb.png
EOF

  rpmbuild --define "_topdir ${RPM_TOP}" -bb "${RPM_TOP}/SPECS/omnidb.spec"
  find "${RPM_TOP}/RPMS" -name '*.rpm' -exec cp {} "${DIST_DIR}/omnidb-${VERSION}-1.x86_64.rpm" \;
fi

ls -lh "${DIST_DIR}"

