"""Public README action format, shared by documentation producers (stdlib only)."""
import base64
import copy
import html
import json
import re
import xml.etree.ElementTree as ET
from urllib.parse import quote, urlencode, urlsplit

START = '<!-- qrcode-ai-readme-actions:v2 -->'
END = '<!-- /qrcode-ai-readme-actions:v2 -->'
ASSETS = 'https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/'
PROVIDERS = (
    ('chatgpt', 'ChatGPT', 'https://chatgpt.com/', 'q'),
    ('claude', 'Claude', 'https://claude.ai/new', 'q'),
    ('gemini', 'Gemini', 'https://gemini.google.com/', None),
    ('grok', 'Grok', 'https://grok.com/', 'q'),
    ('perplexity', 'Perplexity', 'https://www.perplexity.ai/', 'q'),
    ('copilot', 'Copilot', 'https://copilot.com/', None),
    ('deepseek', 'DeepSeek', 'https://chat.deepseek.com/', None),
    ('meta-ai', 'Meta AI', 'https://www.meta.ai/', None),
    ('qwen', 'Qwen', 'https://qwen.ai/', None),
)


def public_url(value):
    parsed = urlsplit(value)
    if (parsed.scheme != 'https' or not parsed.hostname or parsed.username or parsed.password
            or re.search(r'[\s<>`]', value)):
        raise ValueError('README context needs an HTTPS public URL without credentials')
    return value


DEFAULT_ASK = 'What does it do, what do I need before I start, and how do I check that my first scan is right?'


def question(title, source_url, links=(), scope='scanner', status='', context='', ask=DEFAULT_ASK):
    """The prompt an assistant opens with: one question a reader of this page would ask, the page's
    own summary, and the public pages that hold the answer."""
    if len(context) > 800 or any(c in title + status + context + ask for c in '\r\n`<>'):
        raise ValueError('README title, status, context and question must be plain single-line text')
    if not ask.endswith('?'):
        raise ValueError('The question of a README must end with a question mark')
    about = {'scanner': f'{title}, open source and published by QR Code AI' if 'QR Code & Barcode Scanner' in title
             else f'{title}, part of the open-source QR Code & Barcode Scanner by QR Code AI',
             'qrcodeai': f'{title}, part of QR Code AI, the connected product'}
    if scope not in about:
        raise ValueError('Unknown product scope')
    # A first paragraph that introduces a list or an example ends with a colon, and neither follows here.
    context = re.sub(r'\s*:\s*$', '.', context)
    sources = list(dict.fromkeys([public_url(source_url), *(public_url(url) for url in links)]))
    if len(sources) > 8:
        raise ValueError('Too many public context links')
    return (f'{ask} This is about {about[scope]}. '
            + (f'{status} ' if status else '')
            + (f'Provided README context (verify against the sources): {context} ' if context else '')
            + 'Read the public pages below first and cite them; if a page is unavailable or a fact cannot be '
            'checked, say so. Give me the shortest example that works and the output I should see, then the '
            'limits and the license. Do not invent installation commands, benchmark results or comparisons. '
            'Answer in my language. Public sources: ' + ' '.join(sources))


def ai_links(prompt):
    return [(key, label, base + ('?' + urlencode({param: prompt}, quote_via=quote) if param else ''))
            for key, label, base, param in PROVIDERS]


def mcp_links(config):
    # The policy is a reviewed public version, independent from the engine train.
    if (set(config) != {'command', 'args'} or config['command'] != 'npx'
            or len(config['args']) != 3 or config['args'][:2] != ['--yes', '--ignore-scripts']
            or not re.fullmatch(r'@qrcode-ai-com/qrcode-barcode-scanner-mcp@\d+\.\d+\.\d+', config['args'][2])):
        raise ValueError('Only the reviewed, pinned MCP launch configuration is supported')
    compact = lambda value: json.dumps(value, separators=(',', ':'))
    cursor = 'https://cursor.com/install-mcp?' + urlencode({
        'name': 'qrscan', 'config': base64.b64encode(compact(config).encode()).decode()}, quote_via=quote)
    vscode = 'vscode:mcp/install?' + quote(compact({'name': 'qrscan', **config}), safe='')
    return [('cursor', 'Add to Cursor', cursor),
            ('vscode', 'Add to VS Code', 'https://vscode.dev/redirect?' + urlencode({'url': vscode}, quote_via=quote))]


def file_access(version):
    """What the server of an install button reads on its own: 0.4.0 opened the project by default."""
    if tuple(map(int, version.split('.'))) < (0, 4, 0):
        return 'The server reads no file until you name a folder in its settings.'
    return ('The server can read the pictures of the project open in your editor; '
            'set `QRSCAN_MCP_FILE_ACCESS` to `off` to prevent it.')


def strip_actions(text):
    tokens = re.findall(r'<!-- /?qrcode-ai-readme-actions:v\d+ -->', text)
    if not tokens:
        return text
    if len(tokens) != 2:
        raise ValueError('Repeated or incomplete README action block')
    version = next((v for v in (1, 2) if tokens == [f'<!-- qrcode-ai-readme-actions:v{v} -->',
                                                   f'<!-- /qrcode-ai-readme-actions:v{v} -->']), None)
    if version is None:
        raise ValueError('Unknown or mismatched README action format')
    before, rest = text.split(tokens[0])
    block, after = rest.split(tokens[1])
    if block.startswith('\n') and after.startswith('\n\n'):
        return before + after[2:]
    # A block that ends its page (insert_actions wrote it after the last paragraph).
    if block.startswith('\n') and after in ('', '\n') and before.endswith('\n\n'):
        return before[:-2] + after
    raise ValueError('Malformed README action boundary')


def badge_url(key):
    return f'{ASSETS}{key}-v{2 if key in {p[0] for p in PROVIDERS} else 1}.svg'


def floated_badges(rows):
    """Linked badges that float into a row, for a page whose stylesheet makes every image a block.

    `align="left"` floats an image whatever its display, `hspace` keeps a gap beside it, and
    `<br clear="all">` ends the row; GitHub's sanitizer and hast-util-sanitize's default schema keep
    all three. The images sit in a `<div>`, not a paragraph, since a stylesheet can give an image
    inside a paragraph vertical margins (Obsidian's `.typeset p img`). The empty paragraph after
    the row restores the gap a Markdown paragraph leaves before the next one.
    """
    return ('<div>\n' + '\n'.join(
        f'<a href="{html.escape(url)}"><img src="{badge_url(key)}" alt="{html.escape(label)}" align="left" hspace="2"></a>'
        for key, label, url in rows) + '\n<br clear="all">\n</div>\n<p></p>')


def action_block(prompt, installers=(), access='', markdown_only=False, text_links=False, floated=False, line_breaks=False,
                 languages='', film=''):
    """The Ask AI block. installers are the install buttons, and access the sentence of file_access
    for the server they install; markdown_only unfolds the prompt (no HTML); text_links writes each assistant
    as a text link instead of a linked badge, for a page that drops the link around an image or
    shows each image as a block of its own; line_breaks keeps those links on one line, for a page
    that shows each line break of a paragraph; floated writes the badges as HTML images that float
    into a row, for a page whose stylesheet makes every image a block; languages is the paragraph that
    leads to the translated front pages (readme_languages.language_line); film is the picture that leads to
    the film of the page (readme_films.film_of)."""
    if floated and (markdown_only or text_links):
        raise ValueError('Floated badges are HTML badges: not for a Markdown-only or text-link page')
    if line_breaks and not text_links:
        raise ValueError('Only text links are joined on one line')
    badges = lambda rows: (floated_badges(rows) if floated else
                           '\n'.join(f'[![{label}]({badge_url(key)})]({url})' for key, label, url in rows))
    if bool(installers) != bool(access):
        raise ValueError('An install button says what its server can read')
    texts = lambda rows, prefix='': (' · ' if line_breaks else ' ·\n').join(f'[{prefix}{label}]({url})' for _, label, url in rows)
    assistants = texts(ai_links(prompt), 'Ask ') if text_links else badges(ai_links(prompt))
    installation = ''
    if installers:
        installation = ('\n\n' + (texts(installers) if text_links else badges(installers)) + '\n\n'
                        'Open your editor to review the pinned MCP configuration before adding it. '
                        'Node.js must already be installed. ' + access)
    return (START + '\n\n' + (film + '\n\n' if film else '') + (languages + '\n\n' if languages else '') + '### Ask AI\n\n' + assistants + '\n\n'
            'ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, '
            'DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer '
            'against the documentation.\n\n'
            + ('**Copy the plain-text prompt**\n\n' if markdown_only else '<details>\n<summary>Copy the plain-text prompt</summary>\n\n')
            + 'Use the code block\'s copy control, or select its complete text, then paste it into your assistant.\n\n'
            '```text\n' + prompt + '\n```' + ('' if markdown_only else '\n\n</details>')
            + installation + '\n\n' + END + '\n\n')


def html_tags(text):
    """The HTML tags of a Markdown page, outside its code and its comments.

    A registry that renders a README with HTML disabled shows each of them as text.
    """
    kept, fence = [], None
    for line in re.sub(r'<!--.*?-->', '', text, flags=re.S).splitlines():
        marker = re.match(r'^ {0,3}(`{3,}|~{3,})(.*)$', line)
        if fence is not None:
            if marker and marker[1][0] == fence[0] and len(marker[1]) >= fence[1] and not marker[2].strip():
                fence = None
        elif marker and not (marker[1][0] == '`' and '`' in marker[2]):
            fence = (marker[1][0], len(marker[1]))
        else:
            kept.append(re.sub(r'(`+).*?\1', '', line))
    return re.findall(r'</?[A-Za-z][\w-]*(?:\s[^<>]*)?/?>', '\n'.join(kept))


# The sections a reader needs before asking anything, by the first words of their heading.
QUICK_START = re.compile(r'quick start\b', re.I)
INSTALL_SECTION = re.compile(r'(?:install(?! notes)|get started|download|set up)\b', re.I)
EXAMPLE_SECTION = re.compile(r'(?:use|usage|scan|(?:your )?first scan|examples?|read an?|run|try|commands)\b', re.I)
LICENSE_SECTION = '<!-- qrscan-source-license:v1 -->'


def sections(text):
    """The level-two sections of a page as (heading, start, code blocks before the next one).

    The first row is the introduction, with an empty heading. Headings inside a code block or a
    <details> do not count, and a section starts at the comment that stands right above its heading.
    """
    rows, fence, folded, offset, comment = [['', 0, 0]], None, 0, 0, None
    for line in text.splitlines(keepends=True):
        marker = re.match(r'^ {0,3}(`{3,}|~{3,})(.*)$', line.rstrip('\r\n'))
        if fence is not None:
            if marker and marker[1][0] == fence[0] and len(marker[1]) >= fence[1] and not marker[2].strip():
                fence = None
        elif marker and not (marker[1][0] == '`' and '`' in marker[2]):
            fence = (marker[1][0], len(marker[1]))
            rows[-1][2] += 1
        else:
            folded += line.count('<details') - line.count('</details>')
            if line.startswith('## ') and not folded:
                rows.append([line[3:].strip(), offset if comment is None else comment, 0])
            if line.strip():
                comment = offset if re.fullmatch(r'<!--.*-->\s*', line) else None
        offset += len(line)
    return [tuple(row) for row in rows]


def action_position(text):
    """Where the Ask AI block goes: after the description, the installation and the first example.

    That is the end of the quick start of the page, else the end of the later of two sections among
    its first six, the one that installs and the first one that shows a use. A page without them gets the block after its
    second code block, else after its first, else after its first section. It never enters the
    source-license section, and a page of one section gets it at its end.
    """
    rows = sections(text)
    license_at = text.find(LICENSE_SECTION)
    ends = [start for _, start, _ in rows[1:]] + [len(text)]
    if license_at >= 0:
        rows, ends = zip(*[(row, min(end, license_at)) for row, end in zip(rows, ends) if row[1] < license_at])
    near = rows[:6]
    first = lambda pattern: next((i for i, (heading, _, _) in enumerate(near) if pattern.match(heading)), None)
    quick = first(QUICK_START)
    if quick is not None:
        return ends[quick]
    installs, shows = first(INSTALL_SECTION), first(EXAMPLE_SECTION)
    if shows is not None:
        return ends[max(shows, installs or 0)]
    counted, seen = [], 0
    for row in near:
        seen += row[2]
        counted.append(seen)
    for wanted in (2, 1):
        for index, count in enumerate(counted):
            if count >= wanted:
                return ends[max(index, installs or 0)]
    return ends[max(installs or 0, min(1, len(rows) - 1) if len(rows) > 2 else 0)]


def insert_actions(text, block):
    clean = strip_actions(text)
    if not re.search(r'^# .+\n\n', clean, re.M):
        raise ValueError('README needs a top-level heading')
    at = action_position(clean)
    if at < len(clean):
        return clean[:at] + block + clean[at:]
    body = clean.rstrip('\n')
    return body + '\n\n' + block.rstrip('\n') + clean[len(body):][:1]


SVG = 'http://www.w3.org/2000/svg'
ET.register_namespace('', SVG)


def _retained_svg(text):
    # Build-time retained inputs only: standalone badges never fetch or execute anything.
    if len(text) > 50000 or '<!' in text:
        raise ValueError('Unsupported retained SVG')
    root = ET.fromstring(text)
    allowed = {'svg', 'title', 'metadata', 'rect', 'path', 'g', 'defs', 'linearGradient', 'radialGradient', 'stop'}
    for node in root.iter():
        if node.tag not in {f'{{{SVG}}}{name}' for name in allowed}:
            raise ValueError('Unsupported SVG element')
        for name, value in node.attrib.items():
            if name.lower().startswith('on') or name.endswith('href') or 'javascript:' in value.lower():
                raise ValueError('Active SVG is not supported')
            if 'url(' in value and not re.fullmatch(r'url\(#[A-Za-z0-9_-]+\)', value):
                raise ValueError('Only local SVG paint references are supported')
    if root.tag != f'{{{SVG}}}svg':
        raise ValueError('Expected an SVG root')
    return root


def brand_logo(svg, color, provider, license_text):
    if provider not in {row[0] for row in PROVIDERS} or not re.fullmatch(r'#(?:[A-Fa-f0-9]{3}|[A-Fa-f0-9]{4}|[A-Fa-f0-9]{6}|[A-Fa-f0-9]{8})', color):
        raise ValueError('Unknown provider or display color')
    original = _retained_svg(svg)
    root = ET.Element(f'{{{SVG}}}svg', {'width': '24', 'height': '24', 'viewBox': '0 0 24 24', 'data-ai-logo': provider})
    ET.SubElement(root, f'{{{SVG}}}metadata').text = license_text
    # A fixed light tile keeps original black/colored geometry visible in either host theme.
    ET.SubElement(root, f'{{{SVG}}}rect', {'width': '24', 'height': '24', 'rx': '5', 'fill': '#fff'})
    original.attrib.update({'x': '2', 'y': '2', 'width': '20', 'height': '20', 'color': color})
    root.append(original)
    return ET.tostring(root, encoding='unicode') + '\n'


def badge_svg(label, logo=None):
    # Keep legacy v1 text-only bytes exact; v2 embeds retained, licensed brand geometry.
    width = len(label) * 8 + 32
    if logo is not None:
        mark = copy.deepcopy(_retained_svg(logo))
        mark.attrib.update({'x': '8', 'y': '6', 'width': '24', 'height': '24'})
        width += 28
        return (f'<svg xmlns="{SVG}" width="{width}" height="36" viewBox="0 0 {width} 36" role="img" aria-label="{html.escape(label)}">'
                f'<title>{html.escape(label)}</title><rect x=".5" y=".5" width="{width - 1}" height="35" rx="18" fill="#18181b" stroke="#52525b"/>'
                + ET.tostring(mark, encoding='unicode') +
                f'<text x="{(width + 32) / 2:g}" y="23" fill="#fafafa" font-family="system-ui, sans-serif" font-size="13" font-weight="600" text-anchor="middle">{html.escape(label)}</text></svg>\n')
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="36" viewBox="0 0 {width} 36" role="img" aria-label="{html.escape(label)}">'
            f'<title>{html.escape(label)}</title><rect x=".5" y=".5" width="{width - 1}" height="35" rx="18" fill="#18181b" stroke="#52525b"/>'
            f'<text x="{width / 2:g}" y="23" fill="#fafafa" font-family="system-ui, sans-serif" font-size="13" font-weight="600" text-anchor="middle">{html.escape(label)}</text></svg>\n')
