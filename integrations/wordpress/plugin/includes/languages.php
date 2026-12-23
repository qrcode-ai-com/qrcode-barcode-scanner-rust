<?php
/**
 * The scanner in the language of the site.
 *
 * The plugin ships its translations in languages/, one file for each language, for PHP and for the
 * block editor. A translation from translate.wordpress.org comes first: WordPress looks in its own
 * languages folder before it asks this plugin, and the filters below only answer when nothing was
 * found there.
 *
 * WordPress 6.8 reads the Domain Path of the plugin header; 6.6 and 6.7 need the first filter.
 *
 * @package QRCodeBarcodeScanner
 */

defined( 'ABSPATH' ) || exit;

add_filter( 'lang_dir_for_domain', 'qrcode_barcode_scanner_language_folder', 10, 3 );
add_filter( 'load_textdomain_mofile', 'qrcode_barcode_scanner_language_mofile', 10, 2 );
add_filter( 'pre_load_script_translations', 'qrcode_barcode_scanner_script_translations', 10, 4 );
add_filter( 'plugin_row_meta', 'qrcode_barcode_scanner_row_meta', 10, 2 );

/**
 * Which translation answers for a locale without its own file, the region of qrcode-ai.com for a
 * language, and the pages of each region. The build writes the file.
 *
 * @return array{serves: array<string, string>, regions: array<string, string>, pages: array<string, array<string, string>>}
 */
function qrcode_barcode_scanner_site_languages() {
	static $languages = null;
	if ( null === $languages ) {
		$languages = require __DIR__ . '/site-languages.php';
	}
	return $languages;
}

/**
 * The pages of qrcode-ai.com in the language of a locale, or in English when there are none.
 *
 * @param string $locale A WordPress locale, for example fr_FR.
 * @return array<string, string> Addresses: home, scanners, phone app, generators and guides.
 */
function qrcode_barcode_scanner_pages( $locale ) {
	$languages = qrcode_barcode_scanner_site_languages();
	$parts     = explode( '_', $locale );
	$region    = implode( '-', array_slice( $parts, 0, 2 ) );
	if ( ! isset( $languages['pages'][ $region ] ) ) {
		$region = isset( $languages['regions'][ $parts[0] ] ) ? $languages['regions'][ $parts[0] ] : 'en-US';
	}
	return $languages['pages'][ $region ];
}

/**
 * The folder of this plugin's translations, with a slash at its end.
 *
 * @return string
 */
function qrcode_barcode_scanner_language_root() {
	return dirname( QRCODE_BARCODE_SCANNER_FILE ) . '/languages/';
}

/**
 * The plugin's own translation file for a locale: the file of that locale, or the one that serves
 * it (es_AR reads es_MX, fr_CA reads fr_FR).
 *
 * @param string $locale A WordPress locale.
 * @return string The path of an .l10n.php file, or an empty string.
 */
function qrcode_barcode_scanner_language_file( $locale ) {
	$serves   = qrcode_barcode_scanner_site_languages()['serves'];
	$language = explode( '_', $locale )[0];
	foreach ( array( $locale, $serves[ $locale ] ?? '', $serves[ $language ] ?? '' ) as $name ) {
		$file = qrcode_barcode_scanner_language_root() . 'qr-code-ai-qr-barcode-scanner-' . $name . '.l10n.php';
		if ( preg_match( '/^[A-Za-z0-9_]+$/', $name ) && is_readable( $file ) ) {
			return $file;
		}
	}
	return '';
}

/**
 * Points WordPress to this plugin's translations when it found none in its own folder.
 *
 * @param string|false $path   The folder WordPress found, or false.
 * @param string       $domain The text domain.
 * @param string       $locale The locale.
 * @return string|false
 */
function qrcode_barcode_scanner_language_folder( $path, $domain, $locale ) {
	if ( $path || 'qr-code-ai-qr-barcode-scanner' !== $domain || '' === qrcode_barcode_scanner_language_file( $locale ) ) {
		return $path;
	}
	return qrcode_barcode_scanner_language_root();
}

/**
 * Gives a locale without its own file in this plugin the translation that serves it.
 *
 * @param string $mofile The file WordPress is about to load. It tries .l10n.php before .mo.
 * @param string $domain The text domain.
 * @return string
 */
function qrcode_barcode_scanner_language_mofile( $mofile, $domain ) {
	$start = qrcode_barcode_scanner_language_root() . 'qr-code-ai-qr-barcode-scanner-';
	if ( 'qr-code-ai-qr-barcode-scanner' !== $domain || 0 !== strpos( $mofile, $start ) ) {
		return $mofile;
	}
	$file = qrcode_barcode_scanner_language_file( substr( $mofile, strlen( $start ), -strlen( '.mo' ) ) );
	return '' === $file ? $mofile : substr( $file, 0, -strlen( '.l10n.php' ) ) . '.mo';
}

/**
 * Gives the block editor the same translations. WordPress looks for the files of
 * translate.wordpress.org first, then asks once more with no file: that is the call answered here.
 *
 * @param string|false|null $translations Translations found so far, as JSON.
 * @param string|false      $file         The file WordPress is about to read, or false.
 * @param string            $handle       The script.
 * @param string            $domain       The text domain.
 * @return string|false|null
 */
function qrcode_barcode_scanner_script_translations( $translations, $file, $handle, $domain ) {
	if ( null !== $translations || $file || 'qr-code-ai-qr-barcode-scanner' !== $domain ) {
		return $translations;
	}
	$own = qrcode_barcode_scanner_language_file( determine_locale() );
	if ( '' === $own ) {
		return $translations;
	}
	$language = require $own;
	$messages = array(
		'' => array(
			'domain'       => 'messages',
			'lang'         => $language['language'],
			'plural-forms' => $language['plural-forms'],
		),
	);
	foreach ( $language['messages'] as $text => $translation ) {
		$messages[ $text ] = explode( "\0", $translation );
	}
	return wp_json_encode( array( 'locale_data' => array( 'messages' => $messages ) ) );
}

/**
 * Opens the plugin's links of the Plugins screen in the language of the person who reads them.
 *
 * @param string[] $meta The parts of the line under the description, as HTML.
 * @param string   $file The plugin of this line.
 * @return string[]
 */
function qrcode_barcode_scanner_row_meta( $meta, $file ) {
	if ( plugin_basename( QRCODE_BARCODE_SCANNER_FILE ) !== $file ) {
		return $meta;
	}
	$english = qrcode_barcode_scanner_pages( 'en_US' );
	$pages   = qrcode_barcode_scanner_pages( determine_locale() );
	foreach ( array( 'home', 'qr_guides' ) as $page ) {
		$meta = str_replace(
			'href="' . esc_url( $english[ $page ] ) . '"',
			'href="' . esc_url( $pages[ $page ] ) . '"',
			$meta
		);
	}
	return $meta;
}
