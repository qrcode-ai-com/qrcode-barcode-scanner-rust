Name:           qrcode-barcode-scanner
Version:        0.13.0
Release:        1%{?dist}
Summary:        Offline QR code and barcode scanner
# Both release archives retain the complete upstream license expressions.
# Apache-2.0 and MIT satisfy the dual-licensed alternatives in the payload.
License:        MIT AND Apache-2.0 AND BSD-3-Clause AND ISC AND Zlib
URL:            https://qrcode-ai.com/
ExclusiveArch:  x86_64 aarch64

%global upstream https://github.com/qrcode-ai-com/qrcode-barcode-scanner
%global archive qrcode-barcode-scanner-cli-%{version}
Source0:        %{upstream}/releases/download/v%{version}/%{archive}-x86_64-unknown-linux-gnu.tar.gz
Source1:        %{upstream}/releases/download/v%{version}/%{archive}-aarch64-unknown-linux-gnu.tar.gz
Source2:        %{upstream}/releases/download/v%{version}/%{archive}-source.tar.gz
BuildRequires:  coreutils
BuildRequires:  gzip
BuildRequires:  tar
Requires:       glibc >= 2.28

# The prebuilt executable must remain byte-identical to the published CLI.
%global debug_package %{nil}
%global __os_install_post %{nil}
%global _build_id_links none
%global source_date_epoch_from_changelog 1
%global use_source_date_epoch_as_buildtime 1
%global build_mtime_policy clamp_to_source_date_epoch

%description
qrscan decodes QR codes and barcodes from images and returns JSON.
It also provides scannability diagnostics for QR codes.

Web tools: https://qrcode-ai.com/en-US/qr-code-scanner and
https://qrcode-ai.com/en-US/barcode-scanner

%prep
printf '%s  %s\n' \
  97faaccc9ab0bdca5059c285538debfa41ca8bdaf92acc146efd138b35411265 '%{SOURCE0}' \
  3b25bb544b3f444c45720b60fd4bdd87c5652cc39e21a4383f9da6bdb602daea '%{SOURCE1}' \
  3835c7b882acc18406bbbfb273a9688b4f89676ecc75bb1f477752e33d40a311 '%{SOURCE2}' \
  | sha256sum --strict --check

%ifarch x86_64
%global cli_input %{SOURCE0}
%global executable_sha256 067af1ad219ab3bd546a62b051c5638e71c3acd6f5c6cb02be837451d3f09cdb
%endif
%ifarch aarch64
%global cli_input %{SOURCE1}
%global executable_sha256 aad0b5c8e231af554454bd0a7d00a5dbbed11c5ab21b5246c7c04ec0607006dd
%endif
%global cli_archive %{archive}-%{_arch}-unknown-linux-gnu

mkdir '%{cli_archive}'
for name in qrscan LICENSE LICENSE-APACHE-2.0 LICENSING.md NOTICE THIRD-PARTY.md \
  THIRD-PARTY-LICENSES.txt COPYRIGHT-rust-std.html SOURCE.md README.md build-info.json; do
  tar -xOzf '%{cli_input}' "%{cli_archive}/$name" >"%{cli_archive}/$name"
done

%install
cd '%{cli_archive}'
printf '%s  qrscan\n' '%{executable_sha256}' | sha256sum --strict --check
install -Dm0755 qrscan '%{buildroot}%{_bindir}/qrscan'
install -d '%{buildroot}%{_licensedir}/%{name}' '%{buildroot}%{_docdir}/%{name}'
install -m0644 LICENSE LICENSE-APACHE-2.0 LICENSING.md NOTICE THIRD-PARTY.md \
  THIRD-PARTY-LICENSES.txt COPYRIGHT-rust-std.html SOURCE.md \
  '%{buildroot}%{_licensedir}/%{name}/'
install -m0644 README.md build-info.json '%{buildroot}%{_docdir}/%{name}/'

%files
%{_bindir}/qrscan
%license %{_licensedir}/%{name}
%doc %{_docdir}/%{name}

%changelog
* Tue Dec 08 2026 QR Code AI <contact@qrcode-ai.com> - 0.13.0-1
- Package the published 0.13.0 CLI for Fedora.

* Wed Dec 02 2026 QR Code AI <contact@qrcode-ai.com> - 0.12.3-1
- Package the published 0.12.3 CLI for Fedora.

* Fri Nov 27 2026 QR Code AI <contact@qrcode-ai.com> - 0.12.2-1
- Package the published 0.12.2 CLI for Fedora.

* Thu Nov 26 2026 QR Code AI <contact@qrcode-ai.com> - 0.12.1-1
- Package the published 0.12.1 CLI for Fedora.

* Sun Nov 22 2026 QR Code AI <contact@qrcode-ai.com> - 0.12.0-1
- Package the published 0.12.0 CLI for Fedora.

* Mon Nov 09 2026 QR Code AI <contact@qrcode-ai.com> - 0.11.0-1
- Package the published 0.11.0 CLI for Fedora.
