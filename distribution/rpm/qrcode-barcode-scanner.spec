Name:           qrcode-barcode-scanner
Version:        0.14.2
Release:        1%{?dist}
Summary:        Offline QR code and barcode scanner for the command line
# Both release archives retain the complete upstream license expressions.
# Apache-2.0 and MIT satisfy the dual-licensed alternatives in the payload.
License:        MIT AND Apache-2.0 AND BSD-3-Clause AND ISC AND Zlib
URL:            https://qrcode-ai.com/en-US/qr-code-scanner/cli
ExclusiveArch:  x86_64 aarch64

%global upstream https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust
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
qrscan reads every QR code and barcode in an image file and prints a JSON
report. It works offline: no account, no upload and no network access.

To print the text of each code, one per line:

    qrscan label.png | jq -r '.detections[].content.text'

It exits with 0 when it found a code, 1 when it found none and 2 when it
could not read the image. It reads PNG, JPEG, WebP and GIF files.

Formats: QR Code, Micro QR, rMQR, Data Matrix, Aztec, PDF417, MaxiCode,
EAN-13, EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF,
Telepen and the GS1 DataBar family. The report keeps the exact bytes and the
position of each code, and scores how well a QR code scans.

Guides, with every option and every field of the report:
https://qrcode-ai.com/en-US/qr-code-scanner/cli
https://qrcode-ai.com/en-US/barcode-scanner/cli

%prep
printf '%s  %s\n' \
  e05d791f4671bc94793cb7549f4b985d2baede57fd6adcb6e2c6141212de6dc6 '%{SOURCE0}' \
  9a8b93732e1ec3f401e4db0ff61c61b7146e8d80d2c46eeafd524372f7673fd7 '%{SOURCE1}' \
  227f4abb9c04fea533b69c60fdb57af50a0ca9aaee928a3956b2c0a8958e70bb '%{SOURCE2}' \
  | sha256sum --strict --check

%ifarch x86_64
%global cli_input %{SOURCE0}
%global executable_sha256 3812e0bd9c9cbee17a46464b81b412816895b25d9be215740d5416b865314ef9
%endif
%ifarch aarch64
%global cli_input %{SOURCE1}
%global executable_sha256 d286738b5baf87a0410624966cc93699310801661502d242a0f54f18644858f4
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
* Thu Dec 24 2026 QR Code AI <contact@qrcode-ai.com> - 0.14.2-1
- Package the published 0.14.2 CLI for Fedora.

* Tue Dec 22 2026 QR Code AI <contact@qrcode-ai.com> - 0.14.1-2
- Describe the command, its exit codes and its formats. The program is unchanged.

* Tue Dec 22 2026 QR Code AI <contact@qrcode-ai.com> - 0.14.1-1
- Package the published 0.14.1 CLI for Fedora.

* Mon Dec 14 2026 QR Code AI <contact@qrcode-ai.com> - 0.14.0-1
- Package the published 0.14.0 CLI for Fedora.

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
