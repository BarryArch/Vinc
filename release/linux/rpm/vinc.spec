# RPM package for Fedora, RHEL 8 and newer, and openSUSE Tumbleweed: wraps the binaries already built on the
# release runner, it does not compile. `package.sh` passes `winc_version` and `winc_files`.
Name:           vinc
Version:        %{winc_version}
Release:        1
Summary:        A lighter, faster desktop code editor
License:        GPL-3.0-or-later
URL:            https://github.com/BarryArch/Vinc
ExclusiveArch:  x86_64 aarch64

# Libraries linked at build time (glibc and its symbol versions, libgcc) are found by rpmbuild. The
# window system libraries are loaded at run time and are named here by soname, which Fedora and
# openSUSE both provide under different package names.
Requires:       fontconfig
Requires:       libX11.so.6()(64bit)
Requires:       libX11-xcb.so.1()(64bit)
Requires:       libxcb.so.1()(64bit)
Requires:       libXcursor.so.1()(64bit)
Requires:       libXi.so.6()(64bit)
Requires:       libXrandr.so.2()(64bit)
Requires:       libxkbcommon.so.0()(64bit)
Requires:       libxkbcommon-x11.so.0()(64bit)
Requires:       libwayland-client.so.0()(64bit)
Recommends:     (dejavu-sans-fonts or dejavu-fonts)

# Ship the release binaries as built: no stripping and no debug package. The remote servers are
# static programs for two architectures, uploaded to other hosts and never run here.
%global debug_package %{nil}
# There is no %changelog to take a build date from; the release notes live on winc.si.
%global source_date_epoch_from_changelog 0
%global __os_install_post %{nil}
%global _build_id_links none
%global __requires_exclude_from ^%{_prefix}/lib/winc/.*$
%global __provides_exclude_from ^%{_prefix}/lib/winc/.*$

%description
A native Rust editor with its own rendering engine, Git integration and terminal.

%install
src=%{winc_files}
install -Dm755 "$src/vinc" "$src/winc-pty" -t %{buildroot}%{_bindir}
install -Dm755 "$src"/winc-server-Linux-* "$src"/winc-server-Darwin-* \
  "$src"/winc-server-Windows-* -t %{buildroot}%{_prefix}/lib/winc
install -Dm644 "$src/vinc.desktop" "$src/vinc-url-handler.desktop" \
  -t %{buildroot}%{_datadir}/applications
install -Dm644 "$src/vinc.png" %{buildroot}%{_datadir}/icons/hicolor/256x256/apps/vinc.png
install -Dm644 "$src/vinc.xml" %{buildroot}%{_datadir}/mime/packages/vinc.xml
install -Dm644 "$src/project.svg" \
  %{buildroot}%{_datadir}/icons/hicolor/scalable/mimetypes/application-x-winc-project.svg
install -Dm644 "$src/vinc-open-file.desktop" "$src/vinc-open-folder.desktop" \
  -t %{buildroot}%{_datadir}/kio/servicemenus
install -Dm644 "$src"/vinc-open-*.nemo_action -t %{buildroot}%{_datadir}/nemo/actions
install -Dm644 "$src/LICENSE" "$src/NOTICE" -t %{buildroot}%{_datadir}/licenses/vinc

%files
%{_bindir}/vinc
%{_bindir}/vinc-pty
%{_prefix}/lib/winc
%{_datadir}/applications/vinc.desktop
%{_datadir}/applications/vinc-url-handler.desktop
%{_datadir}/icons/hicolor/256x256/apps/vinc.png
%{_datadir}/mime/packages/vinc.xml
%{_datadir}/icons/hicolor/scalable/mimetypes/application-x-winc-project.svg
%{_datadir}/kio/servicemenus/vinc-open-file.desktop
%{_datadir}/kio/servicemenus/vinc-open-folder.desktop
%{_datadir}/nemo/actions/vinc-open-*.nemo_action
%{_datadir}/licenses/vinc
