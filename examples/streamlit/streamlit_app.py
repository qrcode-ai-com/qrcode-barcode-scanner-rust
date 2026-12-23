"""Take a sample or upload an image, and read every QR code and barcode in it.

Run it with `streamlit run examples/streamlit/streamlit_app.py`. The engine runs in the process of
this app, on the machine that serves it. The image is read in memory and is not stored. With the
environment variable QRSCAN_SAMPLE_ONLY=1 the page offers its samples and takes no upload.
"""
import importlib
import json
import os

import qrcode_barcode_scanner as scanner
import streamlit as st

import page_content as page
import scan_view

# After an update, a hosted app runs the new version of this file and can keep the two helpers of the
# version before in memory. Read from the disk again, they always match it.
for helper in (page, scan_view):
    importlib.reload(helper)

st.set_page_config(page_title="QR code and barcode scanner: read an image", page_icon="🔎", layout="wide")
UPLOAD = "Upload an image"
SAMPLE_ONLY = os.environ.get("QRSCAN_SAMPLE_ONLY") == "1"
# Above this number of codes, a table says it better than one card for each code.
MAX_CARDS = 8
# None until the browser has reported its theme: the light pictures, as on a light page.
DARK = st.context.theme.type == "dark"


def picture(item: page.Picture) -> None:
    """One of the README's pictures, loaded by the browser from its absolute address."""
    st.image(item.url(DARK), alt=item.alt, link=item.link, width="stretch")


# A thumbnail and its button are one target: the button lies over the picture, its label under it.
# Without this style the button stands below the picture and works the same.
STRIP_STYLE = """<style>
[class*="st-key-card-"] { position: relative; padding-bottom: 2.1rem; }
[class*="st-key-card-"] [data-testid="stElementToolbar"] { display: none; }
[class*="st-key-sample-"], [class*="st-key-sample-"] :not(button, button *) { position: static; }
[class*="st-key-sample-"] button { position: absolute; inset: -4px; width: auto; align-items: flex-end;
  padding: 0 0 0.35rem; border: 3px solid transparent; border-radius: 1rem; background: transparent; color: inherit; }
[class*="st-key-sample-"] button:hover { border-color: rgba(91, 43, 255, 0.35); background: transparent; }
[class*="st-key-sample-"] button[data-testid="stBaseButton-primary"] { border-color: #5b2bff; }
[class*="st-key-samples"] { padding: 6px; margin: -6px; }
</style>"""


@st.cache_data(show_spinner="Reading the codes…", max_entries=32)
def scanned_sample(file: str, folder: str, profile: str) -> tuple[bytes, dict, bytes]:
    """A sample, its report and its marked image. Samples only: an uploaded image is never kept."""
    data = scan_view.sample(file, folder)
    report = scan_view.scan(data, profile, 0)
    return data, report, scan_view.marked(data, report)


def choose(source: str) -> None:
    st.session_state.source = source


def sample_strip(source: str) -> None:
    """The samples as thumbnails in one row, which scrolls on a small screen."""
    st.html(STRIP_STYLE)
    with st.container(horizontal=True, wrap=False, gap="small", key="samples"):
        for label, item in scan_view.SAMPLES.items():
            with st.container(width=100, gap="xxsmall", key=f"card-{item.name}"):
                st.image(scan_view.sample(item.thumbnail, item.folder), alt=item.alt, width="stretch")
                st.button(label, key=f"sample-{item.name}", type="primary" if label == source else "tertiary",
                          width="stretch", on_click=choose, args=(label,))


def code_cards(report: dict) -> None:
    """Each code with its number on the image, its format, its exact text and its decoded fields.

    Text read from an image goes through st.code and st.text only: they show it as it is, so a code
    can put no link, picture or markup on the page.
    """
    found = scan_view.rows(report)
    if len(found) > MAX_CARDS:
        st.dataframe(found, hide_index=True)
        return
    for number, (row, detection) in enumerate(zip(found, report["detections"], strict=True), 1):
        with st.container(border=True, gap="xsmall"):
            st.markdown(f":violet-badge[{number}] **{scan_view.title(row)}**")
            st.code(row["Text"], language=None, wrap_lines=True)
            decoded = scan_view.fields(detection)
            if decoded:
                st.text("\n".join(f"{label}: {value}" for label, value in decoded))


def python_code(name: str, profile: str, budget: int) -> str:
    name, profile = json.dumps(name, ensure_ascii=False), json.dumps(profile)
    return (f"import qrcode_barcode_scanner as scanner\n\n"
            f"with open({name}, \"rb\") as image:\n"
            f"    report = scanner.scan(image.read(), {profile}, budget_ms={budget})\n\n"
            "for code in report[\"detections\"]:\n"
            "    print(code[\"symbology\"], code[\"content\"][\"text\"])")


def scanner_section() -> None:
    """The scanner: the image, the codes found, then the code to copy, the report and the options."""
    source = st.session_state.setdefault("source", next(iter(scan_view.SAMPLES)))
    if SAMPLE_ONLY and source == UPLOAD:
        source = st.session_state.source = next(iter(scan_view.SAMPLES))
    sample_strip(source)
    if not SAMPLE_ONLY:
        st.button(UPLOAD, key="upload", icon=":material/upload:", on_click=choose, args=(UPLOAD,),
                  type="primary" if source == UPLOAD else "secondary")
    result = st.container()
    code_tab, report_tab, options_tab = st.tabs(["Python code", "Full report (JSON)", "Scan options"])
    with options_tab:
        profile = st.selectbox("Scan profile", list(scan_view.PROFILES), format_func=scan_view.PROFILES.get)
        budget = int(st.number_input(
            "Time limit in milliseconds", min_value=0, max_value=scan_view.MAX_BUDGET_MS,
            value=scan_view.UPLOAD_BUDGET_MS if source == UPLOAD else 0, step=1000,
            help="0 lets the scan run to its end.") or 0)

    name, report = "image.png", None
    with result:
        if source == UPLOAD:
            upload = st.file_uploader("PNG, JPEG, WebP or GIF", type=["png", "jpg", "jpeg", "webp", "gif"],
                                      max_upload_size=scan_view.MAX_BYTES // (1024 * 1024))
            if upload is None:
                st.info("Choose an image to scan.")
            else:
                name = upload.name
                report = show_scan(name, upload.getvalue(), profile, budget)
        else:
            item = scan_view.SAMPLES[source]
            name = item.file
            report = show_scan(name, None, profile, budget, item)

    with code_tab:
        st.write("The same scan in your own program, after `pip install qrcode-barcode-scanner`:")
        st.code(python_code(name, profile, budget), language="python")
    with report_tab:
        if report is None:
            st.caption("The report appears here after a scan.")
            return
        st.json(report, expanded=1)
        st.download_button("Download the report (JSON)", json.dumps(report, ensure_ascii=False, indent=2),
                           file_name="scan-report.json", mime="application/json", icon=":material/download:")


def show_scan(name: str, data: bytes | None, profile: str, budget: int,
              item: scan_view.Sample | None = None) -> dict | None:
    """Scan one image and show its codes beside it; None when the image cannot be read."""
    shown = None
    try:
        if item and budget == 0:
            data, report, shown = scanned_sample(item.file, item.folder, profile)
        else:
            data = scan_view.sample(item.file, item.folder) if item else data
            report = scan_view.scan(data, profile, budget)
    except ValueError as error:
        st.error(f"This image cannot be read: {error}")
        return None

    # Side by side on a desktop; on a phone the codes come first, the image under them.
    codes, image = st.columns([2, 3], gap="medium")
    found = len(report["detections"])
    with codes:
        if found:
            st.success(f"{found} code{'' if found == 1 else 's'} found in {name}.", icon=":material/check_circle:")
            code_cards(report)
        else:
            st.warning(f"No QR code or barcode found in {name}.")
            st.markdown(page.NOTHING_FOUND)
        if report["trace"]["budget_exhausted"]:
            st.warning("The time limit stopped the scan, so codes may be missing. Raise it in Scan options.")
    with image:
        try:
            st.image(shown or scan_view.marked(data, report), width="stretch",
                     alt=item.alt if item else "The uploaded image, with each code marked and numbered",
                     caption=item.holds if item else "Each code is marked where it was found.")
        except (OSError, ValueError):
            st.caption("This image has no preview here; the report below is complete.")
    return report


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
             "server, and draws the marks from the report.")

    st.subheader("What it returns")
    picture(page.RETURNS)
    st.write("The picture is a recorded scan of the first sample, a parcel with a QR code and a Code 128 barcode. "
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


# A wide page with a column of its own width in the middle: room for the samples and the image.
with st.container(horizontal_alignment="center"), st.container(width=1060):
    st.title("Scan a QR code or barcode")
    st.write("Read every QR code and barcode in an image, free and open source. " + (
        "Pick a picture and see what it holds." if SAMPLE_ONLY else
        "Pick a picture and see what it holds, or upload your own."))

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
