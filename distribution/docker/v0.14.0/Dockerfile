# Repackage the already-qualified public v0.14.0 binary; never compile at publish time.
# prepare.py verifies the release manifest, binary metadata and source archives.
# The base holds the C library the binary links and nothing to run beside it: no shell and
# no package manager. verify.py pins its package list; scan.py refuses any known finding.
FROM cgr.dev/chainguard/glibc-dynamic@sha256:b5a44dcc898ff8303843118ace1c0ff7be53b260915e3fae8a38112528de4c22
ARG TARGETARCH
ARG PACKAGING_REVISION
LABEL org.opencontainers.image.title="QR Code & Barcode Scanner" \
    org.opencontainers.image.description="Local QR code, barcode and matrix-code scanning. Mount input read-only and run qrscan without network access." \
    org.opencontainers.image.version="0.14.0" \
    org.opencontainers.image.revision="2cf442052d9c0da247a7e80f6f87db4a28c0314a" \
    org.opencontainers.image.source="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust" \
    org.opencontainers.image.url="https://qrcode-ai.com/" \
    org.opencontainers.image.documentation="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/distribution/docker/v0.14.0" \
    org.opencontainers.image.licenses="MIT AND Apache-2.0" \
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
