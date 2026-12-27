"""Take a sample or upload an image, and read every QR code and barcode in it.

Run it with `streamlit run examples/streamlit/streamlit_app.py`. The engine runs in the process of
this app, on the machine that serves it. The image is read in memory and is not stored. With the
environment variable QRSCAN_SAMPLE_ONLY=1 the page offers its samples and takes no upload.

The page speaks the languages of page_content.LANGUAGES. The address says which one (?lang=fr), else
the visitor's browser does. Its words are in texts/, one file per language.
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

LANGUAGE = page.language(st.query_params.get("lang"), st.context.locale)
WORDS = page.texts(LANGUAGE)


def say(key: str, **values: object) -> str:
    """A text of the page in its language, with its values."""
    return WORDS[key].format(**values)


def number(value: int) -> str:
    """A number as the language of the page groups its digits: 4,096 or 4.096."""
    return f"{value:,}".replace(",", say("thousands"))


# Beside this file, wherever the app starts: a path that Streamlit cannot read would leave the tab without a picture.
ICON = os.path.join(os.path.dirname(os.path.abspath(__file__)), "media", "icon.png")
st.set_page_config(page_title=say("tab_title"), page_icon=ICON, layout="wide")
UPLOAD = "upload"
SAMPLE_ONLY = os.environ.get("QRSCAN_SAMPLE_ONLY") == "1"
MEGABYTES = scan_view.MAX_BYTES // (1024 * 1024)
# Above this number of codes, a table says it better than one card for each code.
MAX_CARDS = 8
# None until the browser has reported its theme: the light pictures, as on a light page.
DARK = st.context.theme.type == "dark"


def picture(item: page.Picture, alt: str = "") -> None:
    """One of the README's pictures, loaded by the browser from its absolute address."""
    st.image(item.url(DARK), alt=alt or item.alt, link=item.link, width="stretch")


# Smaller titles and two families in a row on a phone. A Japanese title breaks between two words only, and
# so does every Korean sentence. In Arabic the page is mirrored, and what a program reads stays as it is.
# The player of the film keeps the shape of the film: Streamlit gives an address 400 pixels of height.
PAGE_STYLE = """<style>
[data-testid="stMainBlockContainer"] { padding-top: 4rem; }
[data-testid="stMainBlockContainer"] :is(h1, h3) { text-wrap-style: balance; }
[data-testid="stMainBlockContainer"] p { text-wrap-style: pretty; }
:lang(ja) :is(h1, h3, .st-key-families strong), :lang(ko) [data-testid="stMainBlockContainer"] :is(h1, h3, p) {
  word-break: keep-all; overflow-wrap: anywhere; }
.st-key-player [data-testid="stElementContainer"] { flex: none; height: auto; max-width: 45rem; }
.st-key-player iframe { display: block; width: 100%; height: auto; aspect-ratio: 16 / 9; border-radius: 0.75rem; }
[dir="rtl"] [data-testid="stElementContainer"] { text-align: start; }
[dir="rtl"] :is(code, pre, [data-testid="stCode"], [data-testid="stJson"], [data-testid="stDataFrame"]) {
  direction: ltr; unicode-bidi: isolate; text-align: left; }
[dir="rtl"] .st-key-language [role="group"] { direction: ltr; }
[dir="rtl"] [data-testid="stExpander"] summary [data-testid="stIconMaterial"] { transform: scaleX(-1); }
@media (max-width: 640px) {
  [data-testid="stMainBlockContainer"] h1 { font-size: 2rem; }
  [data-testid="stMainBlockContainer"] h3 { font-size: 1.4rem; }
  .st-key-families [data-testid="stColumn"] { min-width: calc(50% - 1rem); flex: 1 1 calc(50% - 1rem); }
}
</style>"""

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

# Streamlit writes the words of its upload field in English and has no setting for them. This style puts
# the words of the page in their place, and says under the field why it refused a file.
UPLOAD_STYLE = """<style>
.st-key-file [data-testid="stFileUploaderDropzone"] [data-testid="stBaseButton-secondary"] p,
.st-key-file [data-testid="stFileUploaderDropzoneInstructions"] span { font-size: 0; }
.st-key-file [data-testid="stFileUploaderDropzone"] [data-testid="stBaseButton-secondary"] p::after {
  content: BROWSE; font-size: 1rem; }
.st-key-file [data-testid="stFileUploaderDropzoneInstructions"] span::after { content: LIMIT; font-size: 0.875rem; }
.st-key-file:has([aria-invalid="true"])::after { content: REFUSED; color: RED; font-size: 0.95rem; }
body:has(.st-key-file [aria-invalid="true"]) [data-testid="stTooltipErrorContent"] { display: none; }
</style>"""


def css(text: str) -> str:
    """A text as a string of a style sheet."""
    return json.dumps(text, ensure_ascii=False).replace("<", "\\3c ")


def choose_language() -> None:
    """The address follows the menu: it can be shared, and it wins over the language of the browser."""
    st.query_params["lang"] = st.session_state.language


def language_menu() -> None:
    """The languages, each under its own name, at the top right of the page."""
    # The browser, screen readers and translators read the language of the page from its root element.
    root = {"lang": page.texts_name(LANGUAGE), "dir": "rtl" if LANGUAGE in page.RIGHT_TO_LEFT else "ltr"}
    st.html(f"{PAGE_STYLE}<script>Object.assign(document.documentElement, {json.dumps(root)})</script>",
            unsafe_allow_javascript=True)
    st.session_state.language = LANGUAGE
    with st.container(horizontal=True, horizontal_alignment="right"):
        st.selectbox(say("menu"), list(page.LANGUAGES), format_func=page.LANGUAGES.get, key="language",
                     on_change=choose_language, icon=":material/language:", filter_mode=None,
                     label_visibility="collapsed", width=215)


@st.cache_data(show_spinner=False, max_entries=64)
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
        for name, item in scan_view.SAMPLES.items():
            words = WORDS["samples"][name]
            with st.container(width=100, gap="xxsmall", key=f"card-{name}"):
                st.image(scan_view.sample(item.thumbnail, item.place(LANGUAGE)), alt=words["alt"], width="stretch")
                st.button(words["label"], key=f"sample-{name}", type="primary" if name == source else "tertiary",
                          width="stretch", on_click=choose, args=(name,))


def code_table(report: dict) -> None:
    """Each code on one line: its number on the image, its format and its exact text."""
    st.dataframe([{"#": position, say("column_format"): scan_view.names(row, WORDS)[0], say("column_text"): row["text"]}
                  for position, row in enumerate(scan_view.rows(report), 1)],
                 hide_index=True, column_config={"#": st.column_config.NumberColumn(width=40)})


def code_cards(report: dict) -> None:
    """Each code with its number on the image, its format, its exact text and its decoded fields.

    Text read from an image goes through st.code and st.text only: they show it as it is, so a code
    can put no link, picture or markup on the page.
    """
    found = scan_view.rows(report)
    if len(found) > MAX_CARDS:
        code_table(report)
        return
    for position, (row, detection) in enumerate(zip(found, report["detections"], strict=True), 1):
        with st.container(border=True, gap="xsmall"):
            st.markdown(f":violet-badge[{position}] **{' · '.join(scan_view.names(row, WORDS))}**")
            st.code(row["text"], language=None, wrap_lines=True)
            decoded = scan_view.fields(detection, WORDS)
            if decoded:
                st.text("\n".join(say("field", name=name, value=value) for name, value in decoded))


def python_code(name: str, profile: str, budget: int) -> str:
    name, profile = json.dumps(name, ensure_ascii=False), json.dumps(profile)
    return (f"import qrcode_barcode_scanner as scanner\n\n"
            f"with open({name}, \"rb\") as image:\n"
            f"    report = scanner.scan(image.read(), {profile}, budget_ms={budget})\n\n"
            "for code in report[\"detections\"]:\n"
            "    print(code[\"symbology\"], code[\"content\"][\"text\"])")


def uploaded_image():
    """The upload field, in the words of the page."""
    style = UPLOAD_STYLE.replace("RED;", "#ff9b8f;" if DARK else "#b42318;")
    for name, text in (("BROWSE", say("upload_browse")), ("LIMIT", say("upload_limit", megabytes=MEGABYTES)),
                       ("REFUSED", say("upload_refused", megabytes=MEGABYTES))):
        style = style.replace(name, css(text))
    st.html(style)
    return st.file_uploader(say("upload_label"), type=["png", "jpg", "jpeg", "webp", "gif"],
                            max_upload_size=MEGABYTES, key="file")


def scanner_section() -> None:
    """The scanner: the image, the codes found, then the code to copy, the report and the options."""
    first = next(iter(scan_view.SAMPLES))
    source = st.session_state.setdefault("source", first)
    # An update can leave a choice that this version does not offer.
    if source not in scan_view.SAMPLES and (SAMPLE_ONLY or source != UPLOAD):
        source = st.session_state.source = first
    sample_strip(source)
    if not SAMPLE_ONLY:
        st.button(say("upload"), key="upload", icon=":material/upload:", on_click=choose, args=(UPLOAD,),
                  type="primary" if source == UPLOAD else "secondary")
    result = st.container()
    code_tab, report_tab, options_tab = st.tabs([say("tab_code"), say("tab_report"), say("tab_options")])
    with options_tab:
        profiles = WORDS["profiles"]
        profile = st.selectbox(say("profile"), scan_view.PROFILES, key="profile", filter_mode=None,
                               format_func=lambda name: profiles[name]["label"])
        st.caption(profiles[profile]["help"])
        budget = int(st.number_input(
            say("budget"), min_value=0, max_value=scan_view.MAX_BUDGET_MS, step=1000,
            value=scan_view.UPLOAD_BUDGET_MS if source == UPLOAD else 0,
            key="budget-upload" if source == UPLOAD else "budget-sample") or 0)
        st.caption(say("budget_help"))

    name, report = "image.png", None
    with result:
        if source == UPLOAD:
            upload = uploaded_image()
            if upload is None:
                st.info(say("upload_wait"))
            else:
                name = upload.name
                report = show_scan(name, upload.getvalue(), profile, budget)
        else:
            item = scan_view.SAMPLES[source]
            name = item.file
            report = show_scan(say("sample_name", label=WORDS["samples"][source]["label"]), None, profile, budget, item)

    with code_tab:
        st.write(say("code_intro"))
        st.code(python_code(name, profile, budget), language="python", wrap_lines=True)
    with report_tab:
        if report is None:
            st.caption(say("report_wait"))
            return
        st.json(report, expanded=1)
        st.download_button(say("report_download"), json.dumps(report, ensure_ascii=False, indent=2),
                           file_name="scan-report.json", mime="application/json", icon=":material/download:")


def show_scan(name: str, data: bytes | None, profile: str, budget: int,
              item: scan_view.Sample | None = None) -> dict | None:
    """Scan one image and show its codes beside it; None when the image cannot be read."""
    shown = None
    try:
        with st.spinner(say("reading")):
            if item and budget == 0:
                data, report, shown = scanned_sample(item.file, item.place(LANGUAGE), profile)
            else:
                data = scan_view.sample(item.file, item.place(LANGUAGE)) if item else data
                report = scan_view.scan(data, profile, budget)
    except ValueError as error:
        reason, code = scan_view.refusal(error)
        limits = {"side": number(scan_view.MAX_DIMENSION), "megapixels": scan_view.MAX_PIXELS // 1_000_000}
        st.error(say(reason, **limits) + (f" [{code}]" if code else ""))
        return None

    # Side by side on a desktop; on a phone the codes come first, the image under them.
    codes, image = st.columns([2, 3], gap="medium")
    found = len(report["detections"])
    with codes:
        if found:
            st.success(WORDS["found"][page.plural(LANGUAGE, found)].format(count=number(found), name=name),
                       icon=":material/check_circle:")
            code_cards(report)
        else:
            st.warning(say("nothing"))
            st.markdown(say("nothing_help"))
        if report["trace"]["budget_exhausted"]:
            st.warning(say("cut", options=say("tab_options")))
    with image:
        words = WORDS["samples"][item.name] if item else {"alt": say("marked_alt"), "holds": say("marked_caption")}
        try:
            st.image(shown or scan_view.marked(data, report), width="stretch", alt=words["alt"],
                     caption=words["holds"])
        except (OSError, ValueError):
            st.caption(say("no_preview"))
    return report


def cards(items: list[tuple[str, str, scan_view.Sample | None]]) -> None:
    """Cards of the same height, side by side on a desktop: a picture if there is one, a title, a text."""
    for column, (title, text, item) in zip(st.columns(len(items)), items, strict=True):
        with column, st.container(border=True, height="stretch", gap="small"):
            if item:
                st.image(scan_view.sample(item.thumbnail, item.place(LANGUAGE)), width="stretch",
                         alt=WORDS["samples"][item.name]["alt"])
            st.markdown(f"**{title}**")
            st.markdown(text)


@st.fragment
def film() -> None:
    """The film of the Python package in a closed panel: the player is on the page once a visitor opens it.

    A fragment, so that opening the panel does not scan the image again. st.video would drop the language
    and the captions from the address of the player, and st.iframe keeps them.
    """
    panel = st.expander(say("film_open"), key="film", icon=":material/play_circle:", on_change="rerun")
    if panel.open:
        with panel, st.container(key="player"):
            st.iframe(page.film_player(LANGUAGE), alt=say("film_title"))
    st.caption(say("film_player", film=page.FILM))


def ask_ai() -> None:
    """The nine assistants, then the prompt to copy."""
    st.subheader(say("ask_title"))
    prompt = say("prompt")
    if LANGUAGE == "en":
        st.markdown(page.ask_ai_badges(prompt))
    else:
        with st.container(horizontal=True, gap="small", key="assistants"):
            for key, name, address in page.ask_ai_links(prompt):
                st.link_button(f"![]({page.BADGES}{key}-logo-v1.svg) {name}", address)
    st.caption(say("ask_note"))
    with st.expander(say("ask_open")):
        st.code(prompt, language=None, wrap_lines=True)


def about_section() -> None:
    """Below the scanner: the QR Code AI pages, the film, Ask AI, then how the engine works and what it reads."""
    english = LANGUAGE == "en"
    st.divider()
    picture(page.BANNERS[LANGUAGE], say("banner_alt"))
    st.subheader(say("links_title"))
    for paragraph in ("links_camera", "links_make", "links_more"):
        st.markdown(say(paragraph))
    film()

    ask_ai()

    st.subheader(say("steps_title"))
    if english:
        picture(page.STEPS)
    cards([(f":violet-badge[{position}] {step['title']}", step["text"], None)
           for position, step in enumerate(WORDS["steps"], 1)])
    st.markdown(say("steps_text"))

    st.subheader(say("returns_title"))
    if english:
        picture(page.RETURNS)
    else:
        item = scan_view.SAMPLES["market"]
        _, report, shown = scanned_sample(item.file, item.place(LANGUAGE), "fast")
        image, codes = st.columns([1, 1], gap="medium", vertical_alignment="center")
        with image:
            st.image(shown, width="stretch", alt=WORDS["samples"][item.name]["alt"])
        with codes:
            code_table(report)
    st.markdown(say("returns_text"))

    st.subheader(say("formats_title"))
    families = WORDS["families"]
    if english:
        picture(page.FORMATS)
        st.markdown("\n".join(f"- {family['label']}: {family['text']}" for family in families.values()))
    else:
        with st.container(key="families"):
            # With a hyphen that does not break, UPC-A stays on one line.
            cards([(family["label"], family["text"].replace("UPC-", "UPC\u2011"), scan_view.SAMPLES[page.FAMILIES[name]])
                   for name, family in families.items()])
    st.markdown(say("formats_text"))

    st.subheader(say("runtimes_title"))
    if english:
        picture(page.RUNTIMES)
    st.markdown(say("runtimes_text"))


# A wide page with a column of its own width in the middle: room for the samples and the image.
with st.container(horizontal_alignment="center"), st.container(width=1060):
    language_menu()
    st.title(say("title"))
    st.write(say("intro", pick=say("pick" if SAMPLE_ONLY else "pick_or_upload")))

    scanner_section()

    if SAMPLE_ONLY:
        st.markdown(say("samples_only"))
    st.caption(say("note", version=scanner.__version__))

    about_section()
