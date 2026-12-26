# Repackage the already-qualified public v0.15.0 binary; never compile at publish time.
# prepare.py verifies the release manifest, binary metadata and the three published crates.
# The base holds the C library the binary links and nothing to run beside it: no shell and
# no package manager. verify.py pins its package list; scan.py refuses any known finding.
FROM cgr.dev/chainguard/glibc-dynamic@sha256:8d154854285799e1f29d173513103a977f92d5445dd67477cda6d81c63f6042d
ARG TARGETARCH
ARG PACKAGING_REVISION
LABEL org.opencontainers.image.title="QR Code & Barcode Scanner" \
    org.opencontainers.image.description="Read QR codes and barcodes in image files with Docker. Offline, JSON output, for Linux AMD64 and ARM64." \
    org.opencontainers.image.version="0.15.0" \
    org.opencontainers.image.revision="a807a04f8dd7b46db7147f2306fa51e2ee81ce3a" \
    org.opencontainers.image.source="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust" \
    org.opencontainers.image.url="https://qrcode-ai.com/en-US/qr-code-scanner/docker" \
    org.opencontainers.image.vendor="QR Code AI" \
    org.opencontainers.image.authors="QR Code AI <contact@qrcode-ai.com>" \
    org.opencontainers.image.documentation="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/distribution/docker/v0.15.0" \
    org.opencontainers.image.licenses="MIT AND Apache-2.0 AND ISC" \
    io.qrcode-ai.scanner.packaging-revision="${PACKAGING_REVISION}"
# The base runs as 65532. The working directory is made as root, so the user the image runs
# as owns nothing the recipe adds.
USER 0:0
WORKDIR /data
COPY ${TARGETARCH}/qrscan /usr/local/bin/qrscan
COPY ${TARGETARCH}/docs/ /usr/share/doc/qrscan/
COPY source/ /usr/share/doc/qrscan/source/
COPY SOURCE.md /usr/share/doc/qrscan/SOURCE.md
USER 65532:65532
ENV RAYON_NUM_THREADS=2
ENTRYPOINT ["/usr/local/bin/qrscan"]
CMD ["--help"]
