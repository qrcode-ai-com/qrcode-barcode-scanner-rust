# Release the plugin to the WordPress Plugin Directory

The plugin was approved on WordPress.org as **QR Code AI – QR & Barcode Scanner**, with the address `https://wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/`. A release is one commit in its SVN repository, `https://plugins.svn.wordpress.org/qr-code-ai-qr-barcode-scanner`.

## Release a version

1. Change the version in `package.json`, `plugin/qr-code-ai-qr-barcode-scanner.php` (twice), `plugin/src/scanner/block.json` and `plugin/readme.txt`, and write its changelog entry in `plugin/readme.txt`. The directory only offers an update when the version goes up.
2. Build, check and prepare the folder to upload:

   ```sh
   npm ci --ignore-scripts
   npm run build
   npm run inspect
   npm test
   npm run test:wordpress
   npm run svn
   ```

   `npm run test:wordpress` needs Docker. It installs the zip on a new WordPress site, in Polish,
   Japanese, Korean, Arabic and Hebrew, and reads one, two and five codes there as a visitor.

3. See what the upload would change. This needs Docker, no account, and sends nothing:

   ```sh
   scripts/publish-svn.sh
   ```

4. After the pull request is merged and its checks are green, upload. The password is the SVN password of the WordPress.org account, read from standard input. It is set in **Account & Security › SVN credentials** of the WordPress.org profile, and is not the login password:

   ```sh
   scripts/publish-svn.sh --commit --username qrcodeai
   ```

5. Check what is public. The page and the zip can take a few hours to appear:

   ```sh
   npm run test:directory
   ```

A tag that is already published is refused. A mistake is fixed by a new version.

## What the directory shows

| Part of the page | Where it comes from |
| --- | --- |
| Name, short description, tags, text, questions, changelog | [plugin/readme.txt](plugin/readme.txt) |
| Lowest WordPress and PHP versions | the header of `plugin/qr-code-ai-qr-barcode-scanner.php` |
| Icon | `directory-assets/icon-128x128.png` and `icon-256x256.png`, the QR Code AI palm |
| Banner | `directory-assets/banner-772x250.png` and `banner-1544x500.png`, a parcel of [docs/assets/scenes](../../docs/assets/scenes) beside the title, drawn by `npm run artwork` |
| Screenshots | `directory-assets/screenshot-1.png` to `screenshot-3.png`, one per caption of `readme.txt` |
| Banner and screenshots in another language | the same names with an ending, such as `screenshot-1-fr.png`. See [Pictures in another language](#pictures-in-another-language) |
| Live Preview button | `directory-assets/blueprints/blueprint.json`. A committer turns it on once, in the **Advanced** view of the plugin page |

The screenshots are pictures of real runs, on the sites of three invented brands: a citrus shop, an
airline and a cafe. To take them again:

```sh
npm run build
node scripts/screenshots.mjs
npm run assets -- --screenshots build/screenshots/en_US
```

### Pictures in another language

The directory shows a reader the pictures of their own language when they exist. It looks for the
full locale first (`screenshot-1-pt_BR.png`), then for its language (`screenshot-1-fr.png`), then
takes the English picture. [How the names work](https://developer.wordpress.org/plugins/wordpress-org/plugin-assets/)

The plugin speaks 38 languages, and 42 sets of pictures cover them. The ending is the language, the
first part of the locale, except for the regions that have a set of their own:

| Set | Endings |
| --- | --- |
| A language | `af`, `ar`, `bg`, `ca`, `cs`, `da`, `de`, `el`, `es`, `fi`, `fr`, `he`, `hi`, `hu`, `id`, `is`, `it`, `ja`, `ko`, `lt`, `ms`, `nb`, `nl`, `pl`, `pt`, `ro`, `ru`, `sk`, `sl`, `sr`, `sv`, `ta`, `th`, `tr`, `uk`, `vi` |
| A region | `es_ES`, `fr_CA`, `pt_BR`, `zh_CN`, `zh_HK`, `zh_TW` |

`es` is the Spanish of Latin America, made in the locale `es_MX`, and `pt` the Portuguese of Portugal.

The words and the colours of the three sites, and the title of the banner, are in
[scripts/sites.json](scripts/sites.json). WordPress, the plugin and the site speak the language of
the locale; the photographs come from a folder with its own `scenes.json`, whose labels are in that
language and whose codes open the site in that language:

```sh
node scripts/screenshots.mjs --locale fr_FR --scenes FOLDER --out build/screenshots/fr_FR
node scripts/artwork.mjs --locale fr_FR --scenes FOLDER --out build/screenshots/fr_FR
npm run assets -- --screenshots build/screenshots/fr_FR
```

The last command makes the pictures about three times lighter with [pngquant](https://pngquant.org),
then reads their codes with the scanner: a picture is refused when a code no longer reads.
`npm run assets -- --read` reads again every picture of `directory-assets/`. Look at each picture
yourself too, above all where a title wraps.

Playground takes a few minutes for each language. For many of them, use one WordPress in Docker:
`npm run test:wordpress -- --keep` leaves it running and says what to remove afterwards. Set its
language in the settings, then add `--site http://127.0.0.1:8930` to the first command.

To add a language, translate its texts first ([README.md](README.md#add-a-language)), then add its
sites to `scripts/sites.json`. Take the colours of a page from its photograph: the panel around the
QR code of the label for the page, the centre of its corners for the buttons. A language comes with
its two banners and its three screenshots, or not at all: `npm test` refuses an incomplete set. Do
not add a copy of an English picture under another name, the directory already falls back to it.

## Rules to keep

- At most five tags, a short description of 150 characters or fewer, and a `readme.txt` under 10 KB. `npm run inspect` checks the three.
- No line of `readme.txt` starts with a code span. The directory turns such a paragraph into a block of code, and its links show as raw Markdown. `npm run inspect` refuses it.
- The [plugin guidelines](https://developer.wordpress.org/plugins/wordpress-org/detailed-plugin-guidelines/) ask for a readme written for people, without repeated keywords. Each link to QR Code AI appears once, in a sentence that says what it is for.
- Links on the visitor's page stay off until the site owner turns the credit line on.
- The compiled engine needs a public source: `readme.txt` links the engine source and its build script at the exact version.
- The block name `qrcode-barcode-scanner/scanner` and the shortcode `[qrcode_barcode_scanner]` are saved in people's pages. They never change.
