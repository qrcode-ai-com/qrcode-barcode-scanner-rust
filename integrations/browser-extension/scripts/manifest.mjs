// The manifest of each store package, from one description. Chrome, Edge and Safari run the
// background as a service worker; Firefox runs the same file as an event page and needs its
// add-on ID and its data-collection declaration. Safari's package is the one the Xcode project
// wraps (listing/safari.md).

export const TARGETS = ['chrome', 'edge', 'firefox', 'safari'];

// The product name, for the Safari app and the store texts. In the browser, the name and the
// description come from the catalogs of src/_locales, in the browser's language.
export const NAME = 'QR Code & Barcode Scanner';
export const ICON_SIZES = [16, 32, 48, 96, 128];

// Chromium has no interface in Icelandic, and opens zh_TW for Hong Kong: their catalogs would never
// be read there. A Norwegian browser asks for `nb`, while the stores name the language `no`, so
// the package holds both. Firefox and Safari take every catalog.
const NOT_IN_CHROMIUM = ['is', 'zh_HK'];

/** The catalogs of src/_locales that go into the package of `target`. */
export function localesFor(target, all) {
  const chromium = target === 'chrome' || target === 'edge';
  return all.filter((code) => !(chromium && NOT_IN_CHROMIUM.includes(code)));
}

/** The languages of a Chromium store page: those of the package, less the two the stores do not list. */
export function storeLanguages(all) {
  return localesFor('chrome', all).filter((code) => code !== 'af' && code !== 'nb');
}

export const GECKO_ID = 'qrcode-barcode-scanner@qrcode-ai.com';

// Compiling WebAssembly needs 'wasm-unsafe-eval'. Scripts come from the package only ('self').
export const CSP = "script-src 'self' 'wasm-unsafe-eval'; object-src 'self'";

// contextMenus: the "Scan this image" item. activeTab: after that click, the extension may read
// the image again from the site of the page it was clicked on. Images from other sites need
// that site's permission, asked for on a click in the scanner page only: an optional
// permission, never granted at install.
// Firefox's activeTab does not open the page's site to a request of the background
// (test/firefox-addon.mjs reads such an image after a real click), so its package does not ask for
// it: there, the page's own site is asked for like any other.
export const PERMISSIONS = {
  chrome: ['contextMenus', 'activeTab'],
  edge: ['contextMenus', 'activeTab'],
  firefox: ['contextMenus'],
  safari: ['contextMenus', 'activeTab'],
};
export const OPTIONAL_HOST_PERMISSIONS = ['https://*/*', 'http://*/*'];

function icons(sizes) {
  return Object.fromEntries(sizes.map((size) => [String(size), `icons/icon-${size}.png`]));
}

export function manifestFor(target, version) {
  if (!TARGETS.includes(target)) throw new Error(`unknown target ${target}`);
  const manifest = {
    manifest_version: 3,
    default_locale: 'en',
    name: '__MSG_extensionName__',
    version,
    description: '__MSG_extensionDescription__',
    icons: icons([16, 32, 48, 128]),
    action: {
      default_title: '__MSG_extensionName__',
      default_popup: 'scanner.html?view=popup',
      default_icon: icons([16, 32]),
    },
    permissions: PERMISSIONS[target],
    optional_host_permissions: OPTIONAL_HOST_PERMISSIONS,
    content_security_policy: { extension_pages: CSP },
  };
  if (target === 'firefox') {
    manifest.icons = icons([48, 96, 128]);
    manifest.background = { scripts: ['background.js'] };
    manifest.browser_specific_settings = {
      gecko: {
        id: GECKO_ID,
        // Desktop Firefox reads data_collection_permissions from 140 and Firefox for Android
        // from 142. 142 keeps `web-ext lint` free of warnings; the supported releases (160, and
        // ESR 153) are above both. Without a gecko_android key the add-on is offered on desktop
        // only.
        strict_min_version: '142.0',
        data_collection_permissions: { required: ['none'] },
      },
    };
  } else if (target === 'safari') {
    manifest.background = { service_worker: 'background.js' };
    // Safari reads 'wasm-unsafe-eval' in an extension's policy from 26.0; an older Safari would
    // refuse to compile the module.
    manifest.browser_specific_settings = { safari: { strict_min_version: '26.0' } };
  } else {
    manifest.background = { service_worker: 'background.js' };
    // 'wasm-unsafe-eval' in a Manifest V3 extension policy needs Chrome 103.
    manifest.minimum_chrome_version = '103';
  }
  return manifest;
}
