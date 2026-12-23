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

   `npm run test:wordpress` needs Docker. It installs the zip on a new WordPress site, in French and
   in Japanese, and reads a code there as a visitor.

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

| Language | Locale of the scripts | Ending |
| --- | --- | --- |
| French | `fr_FR` | `fr` |
| German | `de_DE` | `de` |
| Spanish of Spain | `es_ES` | `es_ES` |
| Spanish of Latin America | `es_MX` | `es` |
| Brazilian Portuguese | `pt_BR` | `pt_BR` |
| Italian | `it_IT` | `it` |
| Japanese | `ja` | `ja` |

The words of the three sites and of the banner are in [scripts/sites.json](scripts/sites.json).
WordPress, the plugin and the site speak the language of the locale; the photographs come from a
folder with its own `scenes.json`, whose labels are in that language:

```sh
node scripts/screenshots.mjs --locale fr_FR --scenes FOLDER --out build/screenshots/fr_FR
node scripts/artwork.mjs --locale fr_FR --scenes FOLDER --out build/screenshots/fr_FR
npm run assets -- --screenshots build/screenshots/fr_FR
```

A language comes with its two banners and its three screenshots, or not at all: `npm test` refuses
an incomplete set. Do not add a copy of an English picture under another name, the directory
already falls back to it.

## Rules to keep

- At most five tags, a short description of 150 characters or fewer, and a `readme.txt` under 10 KB. `npm run inspect` checks the three.
- No line of `readme.txt` starts with a code span. The directory turns such a paragraph into a block of code, and its links show as raw Markdown. `npm run inspect` refuses it.
- The [plugin guidelines](https://developer.wordpress.org/plugins/wordpress-org/detailed-plugin-guidelines/) ask for a readme written for people, without repeated keywords. Each link to QR Code AI appears once, in a sentence that says what it is for.
- Links on the visitor's page stay off until the site owner turns the credit line on.
- The compiled engine needs a public source: `readme.txt` links the engine source and its build script at the exact version.
- The block name `qrcode-barcode-scanner/scanner` and the shortcode `[qrcode_barcode_scanner]` are saved in people's pages. They never change.
