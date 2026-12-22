"""Take a sample or upload an image, and read every QR code and barcode in it.

Run it with `streamlit run examples/streamlit/streamlit_app.py`. The engine runs in the process of
this app, on the machine that serves it. The image is read in memory and is not stored. With the
environment variable QRSCAN_SAMPLE_ONLY=1 the page offers its samples and takes no upload.
"""
import json
import os

import qrcode_barcode_scanner as scanner
import streamlit as st

import page_content as page
import scan_view

st.set_page_config(page_title="QR code and barcode scanner: read an image", page_icon="🔎", layout="centered")
UPLOAD = "Upload an image"
SAMPLE_ONLY = os.environ.get("QRSCAN_SAMPLE_ONLY") == "1"
# None until the browser has reported its theme: the light pictures, as on a light page.
DARK = st.context.theme.type == "dark"


def picture(item: page.Picture) -> None:
    """One of the README's pictures, loaded by the browser from its absolute address."""
    st.image(item.url(DARK), alt=item.alt, link=item.link, width="stretch")


def scanner_section() -> None:
    """The scanner: the image, the codes found, then the options and the report."""
    source = st.radio("Image", [*scan_view.SAMPLES, *([] if SAMPLE_ONLY else [UPLOAD])], horizontal=True,
                      label_visibility="collapsed")
    result = st.container()
    with st.expander("Scan options"):
        profile = st.selectbox("Scan profile", list(scan_view.PROFILES), format_func=scan_view.PROFILES.get)
        budget = st.number_input(
            "Time limit in milliseconds", min_value=0, max_value=scan_view.MAX_BUDGET_MS,
            value=scan_view.UPLOAD_BUDGET_MS if source == UPLOAD else 0, step=1000, help="0 lets the scan run to its end.")

    with result:
        if source == UPLOAD:
            upload = st.file_uploader("PNG, JPEG, WebP or GIF", type=["png", "jpg", "jpeg", "webp", "gif"],
                                      max_upload_size=scan_view.MAX_BYTES // (1024 * 1024))
            if upload is None:
                st.info("Choose an image to scan.")
                return
            name, data, holds = upload.name, upload.getvalue(), None
        else:
            path, holds = scan_view.SAMPLES[source]
            name, data = path.rpartition("/")[2], scan_view.sample(path)

        try:
            report = scan_view.scan(data, profile, int(budget or 0))
        except ValueError as error:
            st.error(f"This image cannot be read: {error}")
            return

        # Side by side on a desktop; on a phone the codes come first, the image under them.
        codes, image = st.columns(2, gap="medium")
        found = scan_view.rows(report)
        with codes:
            if found:
                st.success(f"{len(found)} code{'' if len(found) == 1 else 's'} found in {name}.")
                st.dataframe(found, hide_index=True)
            else:
                st.warning(f"No QR code or barcode found in {name}.")
            if report["trace"]["budget_exhausted"]:
                st.warning("The time limit stopped the scan, so codes may be missing. Raise it in Scan options.")
            if holds:
                st.caption(holds)
        with image:
            try:
                st.image(scan_view.outlined(data, report), caption="Each code is outlined where it was found.")
            except (OSError, ValueError):
                st.caption("This image has no preview here; the report below is complete.")

    with st.expander("Full report (JSON)"):
        st.json(report, expanded=False)
    st.download_button("Download the report (JSON)", json.dumps(report, ensure_ascii=False, indent=2),
                       file_name="scan-report.json", mime="application/json")


def about_section() -> None:
    """Below the scanner: the QR Code AI pages, Ask AI, then how the engine works and what it reads."""
    st.divider()
    picture(page.BANNER)
    st.subheader("Scan with a camera, or make a code to test")
    for paragraph in page.LINKS:
        st.markdown(paragraph)

    st.subheader("Ask AI")
    st.markdown(page.ask_ai_markdown())
    st.caption(page.ASK_AI_NOTE)
    with st.expander("Copy the plain-text prompt"):
        st.code(page.PROMPT, language=None, wrap_lines=True)

    st.subheader("How it works")
    picture(page.STEPS)
    st.write("The app passes the image's bytes to the engine, which runs in the app's Python process on the "
             "server, and draws the outlines from the report.")

    st.subheader("What it returns")
    picture(page.RETURNS)
    st.write("The picture is a recorded scan of the sample image, which holds a QR code and a Code 128 barcode. "
             "Both come back in one report, each with its format, its exact text and the place where the engine "
             "measured it: `https://qrc-ai.com/76xMa` and `STOCK-4827`.")

    st.subheader("What it reads")
    picture(page.FORMATS)
    st.markdown(
        "- QR: QR Code, Micro QR, rectangular Micro QR (rMQR)\n"
        "- Matrix and stacked: Data Matrix, Aztec, PDF417, MaxiCode\n"
        "- Retail: EAN-13, EAN-8, UPC-A, UPC-E\n"
        "- Other linear: Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, "
        "GS1 DataBar Expanded, Telepen")
    st.write("Codes of different formats in one image come back in one report. The engine's "
             f"[supported formats]({page.REPOSITORY}#supported-formats) section states the known limits.")

    st.subheader("The same engine in other runtimes")
    picture(page.RUNTIMES)
    st.write("The Rust, Node.js, browser and Python packages hold the engine. The Go and PHP packages hold no "
             "decoder: each one starts `qrscan` and hands you its report. The "
             f"[scanner repository]({page.REPOSITORY}) lists every route.")


st.title("Scan a QR code or barcode")
st.write("Read every code in an image, free and open source. " + (
    "Pick a sample and see." if SAMPLE_ONLY else "Pick a sample, or upload your own image."))

scanner_section()

if SAMPLE_ONLY:
    st.markdown(
        f"This page scans its samples only. To scan your own image, open the online "
        f"[QR code scanner]({page.SITE}qr-code-scanner) or [barcode scanner]({page.SITE}barcode-scanner), or "
        f"[run this app on your machine]({page.REPOSITORY}/tree/main/examples/streamlit#run-it-on-your-machine).")
st.caption(
    f"[QR Code & Barcode Scanner]({page.REPOSITORY}) {scanner.__version__} runs on the machine that serves this "
    "page. The image is read in memory and this app stores nothing. On Streamlit Community Cloud, that machine is "
    "a Streamlit server in the United States, and Streamlit records usage statistics of the page.")

about_section()
