<?php
/**
 * The scanner's markup, shared by the block and the shortcode.
 *
 * @package QRCodeBarcodeScanner
 */

defined( 'ABSPATH' ) || exit;

/**
 * The bundled engine: package name, version and WebAssembly SHA-256, written by the build from
 * the npm package it copied into assets/vendor/.
 *
 * @return array{package: string, version: string, wasm_sha256: string}
 */
function qrcode_barcode_scanner_engine() {
	static $engine = null;
	if ( null === $engine ) {
		$engine = require __DIR__ . '/engine.php';
	}
	return $engine;
}

/**
 * "1 code found", "2 codes found" and so on, for 1 to 20 codes. The plural forms of a language
 * are known here and not in the script module, which uses the "found" text for a larger number.
 *
 * @return string[]
 */
function qrcode_barcode_scanner_counts() {
	$counts = array();
	for ( $count = 1; $count <= 20; $count++ ) {
		/* translators: %s: the number of codes found in an image. */
		$counts[] = sprintf( _n( '%s code found', '%s codes found', $count, 'qr-code-ai-qr-barcode-scanner' ), number_format_i18n( $count ) );
	}
	return $counts;
}

/**
 * Texts the script module shows, translated here because script modules cannot load
 * translations themselves yet.
 *
 * @return array<string, mixed>
 */
function qrcode_barcode_scanner_texts() {
	return array(
		'idle'         => __( 'Choose an image to read its codes.', 'qr-code-ai-qr-barcode-scanner' ),
		'loading'      => __( 'Loading the scanner…', 'qr-code-ai-qr-barcode-scanner' ),
		/* translators: %s: the file name. */
		'scanning'     => __( 'Reading %s…', 'qr-code-ai-qr-barcode-scanner' ),
		'preview'      => __( 'The image you chose', 'qr-code-ai-qr-barcode-scanner' ),
		'private'      => __( 'Read in your browser, never uploaded', 'qr-code-ai-qr-barcode-scanner' ),
		'again'        => __( 'Read another image', 'qr-code-ai-qr-barcode-scanner' ),
		'counts'       => qrcode_barcode_scanner_counts(),
		/* translators: %d: the number of codes found. */
		'found'        => __( 'Codes found: %d.', 'qr-code-ai-qr-barcode-scanner' ),
		'empty'        => __( 'No QR code or barcode was found in this image. Try a sharper photo, taken closer, with the whole code in view.', 'qr-code-ai-qr-barcode-scanner' ),
		'inconclusive' => __( 'The scan stopped before it finished. Try the thorough reading mode.', 'qr-code-ai-qr-barcode-scanner' ),
		'unsupported'  => __( 'This file type is not supported. Choose a PNG, JPEG, WebP or GIF image.', 'qr-code-ai-qr-barcode-scanner' ),
		'unreadable'   => __( 'This file could not be read as a PNG, JPEG, WebP or GIF image. Choose another file.', 'qr-code-ai-qr-barcode-scanner' ),
		'csp'          => __( 'This site does not allow WebAssembly, so the scanner cannot start. A site administrator can allow it with the wasm-unsafe-eval source of the Content Security Policy.', 'qr-code-ai-qr-barcode-scanner' ),
		/* translators: %s: a short error code or message. */
		'loadFailed'   => __( 'The scanner could not start in this browser (%s). Reload the page to try again.', 'qr-code-ai-qr-barcode-scanner' ),
		/* translators: %s: the error message. */
		'scanFailed'   => __( 'The scan failed (%s). Try another image.', 'qr-code-ai-qr-barcode-scanner' ),
		'copy'         => __( 'Copy text', 'qr-code-ai-qr-barcode-scanner' ),
		'copied'       => __( 'Copied', 'qr-code-ai-qr-barcode-scanner' ),
		'copyFailed'   => __( 'Copy failed: select the text', 'qr-code-ai-qr-barcode-scanner' ),
		'openLink'     => __( 'Open link', 'qr-code-ai-qr-barcode-scanner' ),
		/* translators: The address of a site follows, for example: The site this link opens: example.com */
		'opens'        => __( 'The site this link opens:', 'qr-code-ai-qr-barcode-scanner' ),
		'linkNote'     => __( 'This link was not opened. Read the address before you open it.', 'qr-code-ai-qr-barcode-scanner' ),
		/* translators: %d: the number of invisible characters. */
		'hidden'       => __( 'This text holds %d invisible or direction-changing characters, shown by their code point. Copy keeps the exact text.', 'qr-code-ai-qr-barcode-scanner' ),
		'lossy'        => __( 'Some bytes are not text in a known character set and are shown as a replacement character.', 'qr-code-ai-qr-barcode-scanner' ),
		'kinds'        => array(
			'url'               => __( 'Link', 'qr-code-ai-qr-barcode-scanner' ),
			'wifi'              => __( 'Wi-Fi network', 'qr-code-ai-qr-barcode-scanner' ),
			'email'             => __( 'Email', 'qr-code-ai-qr-barcode-scanner' ),
			'sms'               => __( 'Text message', 'qr-code-ai-qr-barcode-scanner' ),
			'tel'               => __( 'Phone number', 'qr-code-ai-qr-barcode-scanner' ),
			'geo'               => __( 'Location', 'qr-code-ai-qr-barcode-scanner' ),
			'gs1'               => __( 'GS1 element string', 'qr-code-ai-qr-barcode-scanner' ),
			'gs1_digital_link'  => __( 'GS1 Digital Link', 'qr-code-ai-qr-barcode-scanner' ),
			'me_card'           => __( 'Contact (MECARD)', 'qr-code-ai-qr-barcode-scanner' ),
			'crypto'            => __( 'Payment address', 'qr-code-ai-qr-barcode-scanner' ),
			'v_card'            => __( 'Contact (vCard)', 'qr-code-ai-qr-barcode-scanner' ),
			'v_event'           => __( 'Calendar event', 'qr-code-ai-qr-barcode-scanner' ),
			'text'              => __( 'Text', 'qr-code-ai-qr-barcode-scanner' ),
		),
	);
}

/**
 * The credit line, shown only when the site owner turns it on.
 *
 * @return string
 */
function qrcode_barcode_scanner_credit() {
	$links = array(
		'qr_scanner'  => array( 'https://qrcode-ai.com/en-US/qr-code-scanner', __( 'QR code scanner', 'qr-code-ai-qr-barcode-scanner' ) ),
		'bar_scanner' => array( 'https://qrcode-ai.com/en-US/barcode-scanner', __( 'barcode scanner', 'qr-code-ai-qr-barcode-scanner' ) ),
		'qr_guide'    => array( 'https://qrcode-ai.com/en-US/qr-code-scanner/integrations/wordpress', __( 'QR code guide', 'qr-code-ai-qr-barcode-scanner' ) ),
		'bar_guide'   => array( 'https://qrcode-ai.com/en-US/barcode-scanner/integrations/wordpress', __( 'barcode guide', 'qr-code-ai-qr-barcode-scanner' ) ),
		'qr_maker'    => array( 'https://qrcode-ai.com/en-US/qr-code-generator', __( 'QR code generator', 'qr-code-ai-qr-barcode-scanner' ) ),
		'bar_maker'   => array( 'https://qrcode-ai.com/en-US/barcode-generator', __( 'barcode generator', 'qr-code-ai-qr-barcode-scanner' ) ),
	);
	$html = array();
	foreach ( $links as $key => $link ) {
		$html[ $key ] = sprintf( '<a href="%1$s" rel="noopener">%2$s</a>', esc_url( $link[0] ), esc_html( $link[1] ) );
	}
	return sprintf(
		/* translators: 1: QR code scanner link, 2: barcode scanner link, 3: QR code guide link, 4: barcode guide link, 5: QR code generator link, 6: barcode generator link. */
		esc_html__( 'Read by the open-source QR Code & Barcode Scanner engine of QR Code AI, also on the web as a %1$s and a %2$s. The %3$s and %4$s explain this plugin, and the %5$s and %6$s make test images.', 'qr-code-ai-qr-barcode-scanner' ),
		$html['qr_scanner'],
		$html['bar_scanner'],
		$html['qr_guide'],
		$html['bar_guide'],
		$html['qr_maker'],
		$html['bar_maker']
	);
}

/**
 * The scanner: an image chooser, a camera button, the results, a reading mode and the report.
 * The script module adds the row with the image that was read above the results.
 *
 * Decoded text is set by the script module as text, never as markup. Every value printed here
 * is escaped.
 *
 * @param array  $attributes         Block attributes: profile, showReport, showCredit.
 * @param string $wrapper_attributes The wrapper's attributes, already escaped.
 * @return string
 */
function qrcode_barcode_scanner_markup( $attributes, $wrapper_attributes ) {
	$profiles = array(
		'full'  => __( 'Thorough, for difficult images', 'qr-code-ai-qr-barcode-scanner' ),
		'fast'  => __( 'Fast, for clear images', 'qr-code-ai-qr-barcode-scanner' ),
		'frame' => __( 'Quickest, for very clear images', 'qr-code-ai-qr-barcode-scanner' ),
	);
	$profile = isset( $attributes['profile'] ) && isset( $profiles[ $attributes['profile'] ] )
		? $attributes['profile'] : 'full';
	$engine  = qrcode_barcode_scanner_engine();
	$id      = wp_unique_id( 'qrcode-barcode-scanner-' );
	$texts   = qrcode_barcode_scanner_texts();

	// The stylesheet of WordPress's own button block, which rounds the buttons of every theme that
	// says nothing else. The scanner's buttons then have the corners of the site's other buttons.
	wp_enqueue_style( 'wp-block-button' );

	ob_start();
	?>
	<div <?php echo $wrapper_attributes; // phpcs:ignore WordPress.Security.EscapeOutput.OutputNotEscaped -- built by get_block_wrapper_attributes() or a literal. ?>>
		<div class="qrbs" data-qrbs-root
			data-qrbs-texts="<?php echo esc_attr( wp_json_encode( $texts ) ); ?>"
			data-qrbs-package="<?php echo esc_attr( $engine['package'] ); ?>"
			data-qrbs-version="<?php echo esc_attr( $engine['version'] ); ?>"
			data-qrbs-wasm-sha256="<?php echo esc_attr( $engine['wasm_sha256'] ); ?>"
			data-qrbs-engine-version="">
			<div class="qrbs__drop" data-qrbs="drop">
				<svg class="qrbs__art" viewBox="0 0 40 40" aria-hidden="true" focusable="false">
					<path class="qrbs__art-frame" d="M3 12V8a5 5 0 0 1 5-5h4M28 3h4a5 5 0 0 1 5 5v4M37 28v4a5 5 0 0 1-5 5h-4M12 37H8a5 5 0 0 1-5-5v-4" />
					<path class="qrbs__art-code" d="M11.8 9.8H18a2 2 0 0 1 2 2V18a2 2 0 0 1-2 2h-6.2a2 2 0 0 1-2-2v-6.2a2 2 0 0 1 2-2zM12 12v5.8h5.8V12zM13.4 13.4h3v3h-3zM23.4 9.8h3.4v3.4h-3.4zM26.8 13.2h3.4v3.4h-3.4zM20 13.2h3.4v3.4h-3.4zM23.4 16.6h3.4v3.4h-3.4zM9.8 23.4h3.4v3.4h-3.4zM16.6 23.4h3.4v3.4h-3.4zM13.2 26.8h3.4v3.4h-3.4zM23.4 23.4h3.4v3.4h-3.4zM26.8 20h3.4v3.4h-3.4zM26.8 26.8h3.4v3.4h-3.4zM20 26.8h3.4v3.4h-3.4z" />
				</svg>
				<p class="qrbs__lead"><?php esc_html_e( 'Choose an image or take a photo of a QR code or a barcode. The image is read in your browser and is never uploaded.', 'qr-code-ai-qr-barcode-scanner' ); ?></p>
				<p class="qrbs__actions">
					<label class="qrbs__button">
						<input type="file" class="qrbs__input" data-qrbs="file" id="<?php echo esc_attr( $id . '-file' ); ?>"
							accept="image/png,image/jpeg,image/webp,image/gif">
						<span><?php esc_html_e( 'Choose an image', 'qr-code-ai-qr-barcode-scanner' ); ?></span>
					</label>
					<label class="qrbs__button qrbs__button--quiet">
						<input type="file" class="qrbs__input" data-qrbs="camera" accept="image/*" capture="environment">
						<span><?php esc_html_e( 'Take a photo', 'qr-code-ai-qr-barcode-scanner' ); ?></span>
					</label>
				</p>
			</div>
			<div class="qrbs__result" data-qrbs="result" data-state="idle" data-scan="0">
				<p class="qrbs__summary" data-qrbs="summary"><?php echo esc_html( $texts['idle'] ); ?></p>
				<ol class="qrbs__detections" data-qrbs="detections" role="list"></ol>
			</div>
			<p class="qrbs__controls" hidden>
				<label for="<?php echo esc_attr( $id . '-profile' ); ?>"><?php esc_html_e( 'Not the right result? Try another reading mode:', 'qr-code-ai-qr-barcode-scanner' ); ?></label>
				<select id="<?php echo esc_attr( $id . '-profile' ); ?>" data-qrbs="profile">
					<?php foreach ( $profiles as $value => $label ) : ?>
						<option value="<?php echo esc_attr( $value ); ?>" <?php selected( $profile, $value ); ?>><?php echo esc_html( $label ); ?></option>
					<?php endforeach; ?>
				</select>
			</p>
			<details class="qrbs__report" <?php echo empty( $attributes['showReport'] ) ? 'hidden' : ''; ?>>
				<summary><?php esc_html_e( 'Full report (JSON)', 'qr-code-ai-qr-barcode-scanner' ); ?></summary>
				<pre data-qrbs="report" data-scan="0" data-profile=""></pre>
			</details>
			<?php if ( ! empty( $attributes['showCredit'] ) ) : ?>
				<p class="qrbs__credit"><?php echo wp_kses( qrcode_barcode_scanner_credit(), array( 'a' => array( 'href' => array(), 'rel' => array() ) ) ); ?></p>
			<?php endif; ?>
		</div>
	</div>
	<?php
	return (string) ob_get_clean();
}
