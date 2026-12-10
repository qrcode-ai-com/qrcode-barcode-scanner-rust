# Repackage the already-qualified public v0.13.0 binary; never compile at publish time.
# prepare.py verifies the release manifest, binary metadata and source archives.
# The base holds the C library the binary links and nothing to run beside it: no shell and
# no package manager. verify.py pins its package list; scan.py refuses any known finding.
FROM cgr.dev/chainguard/glibc-dynamic@sha256:92f18a7d6956f570a5ebe603c65a7d44ed936f25bed1e392456fbeb74a5ab53a
ARG TARGETARCH
ARG PACKAGING_REVISION
LABEL org.opencontainers.image.title="QR Code & Barcode Scanner" \
    org.opencontainers.image.description="Local QR code, barcode and matrix-code scanning. Mount input read-only and run qrscan without network access." \
    org.opencontainers.image.version="0.13.0" \
    org.opencontainers.image.revision="fd5df49c1a10168c867a337c5834b57b718274f0" \
    org.opencontainers.image.source="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust" \
    org.opencontainers.image.url="https://qrcode-ai.com/" \
    org.opencontainers.image.documentation="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/distribution/docker/v0.13.0" \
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
