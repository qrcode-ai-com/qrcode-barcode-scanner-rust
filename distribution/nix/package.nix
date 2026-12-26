# Builds qrscan 0.15.0 from the release source archive of its tag. flake.nix calls it.
# The crates come from the Cargo.lock of that archive, each checked against the checksum the
# lock file records, so there is one hash to move at a release: the archive's.
{
  lib,
  rustPlatform,
  fetchurl,
  runCommand,
}:

let
  version = "0.15.0";
  archive = fetchurl {
    url = "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/v${version}/qrcode-barcode-scanner-cli-${version}-source.tar.gz";
    sha256 = "ce877c009b615fb3c29c62d3e69746af91277f1bfb684edf3ee710b3df3e1655";
  };
  src = runCommand "qrcode-barcode-scanner-${version}-source" { } ''
    mkdir "$out"
    tar -xzf ${archive} --strip-components=1 -C "$out"
  '';
in
rustPlatform.buildRustPackage {
  pname = "qrcode-barcode-scanner";
  inherit version src;

  cargoLock.lockFile = "${src}/Cargo.lock";

  # The archive holds the whole workspace; only the qrscan crate is built and tested. The
  # workspace release profile stays as it is (overflow checks in the rxing reader, no panic=abort).
  cargoBuildFlags = [
    "--package"
    "qrcode-barcode-scanner-cli"
  ];
  cargoTestFlags = [
    "--package"
    "qrcode-barcode-scanner-cli"
  ];

  postInstall = ''
    install -Dm644 -t "$out/share/licenses/qrcode-barcode-scanner" \
      LICENSE LICENSING.md crates/qrcode-ai-scanner/LICENSE-APACHE-2.0 \
      crates/qrcode-ai-scanner/THIRD-PARTY.md crates/qrcode-ai-gs1/NOTICE
  '';

  # The mixed fixture holds a QR code and a Code 128: every profile must read both.
  doInstallCheck = true;
  installCheckPhase = ''
    runHook preInstallCheck
    for profile in fast frame full; do
      $out/bin/qrscan --profile "$profile" --budget-ms 0 \
        fixtures/symbology/mixed-code128-qr.png > "scan-$profile.json"
      grep -qF '"text": "https://qrc-ai.com/76xMa"' "scan-$profile.json"
      grep -qF '"text": "STOCK-4827"' "scan-$profile.json"
    done
    runHook postInstallCheck
  '';

  meta = {
    description = "Read QR codes, Data Matrix and barcodes from images on the command line";
    homepage = "https://qrcode-ai.com/en-US/qr-code-scanner/cli";
    changelog = "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/v${version}";
    license = [
      lib.licenses.mit
      lib.licenses.asl20
      lib.licenses.isc
    ];
    mainProgram = "qrscan";
    platforms = [
      "x86_64-linux"
      "aarch64-linux"
      "aarch64-darwin"
    ];
  };
}
