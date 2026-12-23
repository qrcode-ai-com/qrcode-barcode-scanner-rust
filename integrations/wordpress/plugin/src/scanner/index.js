/**
 * The scanner block in the editor: the start of the scanner as visitors see it, with the same
 * stylesheet and the same measured theme colours, and its three settings. The page itself is
 * rendered by render.php, so the block saves no markup.
 */
import { registerBlockType } from '@wordpress/blocks';
import { InspectorControls, useBlockProps } from '@wordpress/block-editor';
import { PanelBody, SelectControl, ToggleControl } from '@wordpress/components';
import { useEffect, useRef } from '@wordpress/element';
import { __, sprintf } from '@wordpress/i18n';
import { followLook } from '../../assets/scanner/theme.js';
import metadata from './block.json';

// Three finder squares and a few modules: a small QR code drawn for the block inserter.
const icon = (
	<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" aria-hidden="true" focusable="false">
		<path d="M3 3h7v7H3V3zm2 2v3h3V5H5zm9-2h7v7h-7V3zm2 2v3h3V5h-3zM3 14h7v7H3v-7zm2 2v3h3v-3H5zm9-2h2v2h-2v-2zm2 2h2v2h-2v-2zm2-2h3v2h-3v-2zm-4 4h2v3h-2v-3zm4 0h3v3h-3v-3zm-2 2h2v1h-2v-1z" />
	</svg>
);

// The scanner before a scan, with the markup of includes/markup.php. Its buttons are drawn and do
// nothing: a click selects the block, as on any other block. Its words are in the language of the
// administration, which the frame of the editor does not say.
function Preview( { showCredit } ) {
	const root = useRef( null );
	useEffect( () => followLook( root.current ), [] );
	return (
		<div className="qrbs" ref={ root } lang={ document.documentElement.lang || undefined }>
			<div className="qrbs__drop">
				<svg className="qrbs__art" viewBox="0 0 40 40" aria-hidden="true" focusable="false">
					<path className="qrbs__art-frame" d="M3 12V8a5 5 0 0 1 5-5h4M28 3h4a5 5 0 0 1 5 5v4M37 28v4a5 5 0 0 1-5 5h-4M12 37H8a5 5 0 0 1-5-5v-4" />
					<path className="qrbs__art-code" d="M11.8 9.8H18a2 2 0 0 1 2 2V18a2 2 0 0 1-2 2h-6.2a2 2 0 0 1-2-2v-6.2a2 2 0 0 1 2-2zM12 12v5.8h5.8V12zM13.4 13.4h3v3h-3zM23.4 9.8h3.4v3.4h-3.4zM26.8 13.2h3.4v3.4h-3.4zM20 13.2h3.4v3.4h-3.4zM23.4 16.6h3.4v3.4h-3.4zM9.8 23.4h3.4v3.4h-3.4zM16.6 23.4h3.4v3.4h-3.4zM13.2 26.8h3.4v3.4h-3.4zM23.4 23.4h3.4v3.4h-3.4zM26.8 20h3.4v3.4h-3.4zM26.8 26.8h3.4v3.4h-3.4zM20 26.8h3.4v3.4h-3.4z" />
				</svg>
				<p className="qrbs__lead">
					{ __( 'Choose an image or take a photo of a QR code or a barcode. The image is read in your browser and is never uploaded.', 'qr-code-ai-qr-barcode-scanner' ) }
				</p>
				<p className="qrbs__actions">
					<span className="qrbs__button">
						{ __( 'Choose an image', 'qr-code-ai-qr-barcode-scanner' ) }
					</span>
					<span className="qrbs__button qrbs__button--quiet">
						{ __( 'Take a photo', 'qr-code-ai-qr-barcode-scanner' ) }
					</span>
				</p>
			</div>
			{ showCredit && (
				<p className="qrbs__credit">
					{ sprintf(
						/* translators: 1: QR Code AI, 2: QR code scanner, 3: barcode scanner, 4: QR codes, 5: barcodes, 6: QR code generator, 7: barcode generator, 8: QR code guide, 9: barcode guide. Each one is a link. */
						__( 'Open-source scanner by %1$s, also online as a %2$s and a %3$s, with a free app for %4$s and %5$s. Make codes with the %6$s and the %7$s, and learn more in the %8$s and the %9$s.', 'qr-code-ai-qr-barcode-scanner' ),
						'QR Code AI',
						__( 'QR code scanner', 'qr-code-ai-qr-barcode-scanner' ),
						__( 'barcode scanner', 'qr-code-ai-qr-barcode-scanner' ),
						__( 'QR codes', 'qr-code-ai-qr-barcode-scanner' ),
						__( 'barcodes', 'qr-code-ai-qr-barcode-scanner' ),
						__( 'QR code generator', 'qr-code-ai-qr-barcode-scanner' ),
						__( 'barcode generator', 'qr-code-ai-qr-barcode-scanner' ),
						__( 'QR code guide', 'qr-code-ai-qr-barcode-scanner' ),
						__( 'barcode guide', 'qr-code-ai-qr-barcode-scanner' )
					) }
				</p>
			) }
		</div>
	);
}

function Edit( { attributes, setAttributes } ) {
	const { profile, showReport, showCredit } = attributes;
	return (
		<div { ...useBlockProps() }>
			<InspectorControls>
				<PanelBody title={ __( 'Scanner', 'qr-code-ai-qr-barcode-scanner' ) }>
					<SelectControl
						__next40pxDefaultSize
						__nextHasNoMarginBottom
						label={ __( 'Reading mode chosen first', 'qr-code-ai-qr-barcode-scanner' ) }
						help={ __( 'Visitors can change it under the results.', 'qr-code-ai-qr-barcode-scanner' ) }
						value={ profile }
						options={ [
							{ value: 'full', label: __( 'Thorough, for difficult images', 'qr-code-ai-qr-barcode-scanner' ) },
							{ value: 'fast', label: __( 'Fast, for clear images', 'qr-code-ai-qr-barcode-scanner' ) },
							{ value: 'frame', label: __( 'Quickest, for very clear images', 'qr-code-ai-qr-barcode-scanner' ) },
						] }
						onChange={ ( value ) => setAttributes( { profile: value } ) }
					/>
					<ToggleControl
						__nextHasNoMarginBottom
						label={ __( 'Show the full report', 'qr-code-ai-qr-barcode-scanner' ) }
						help={ __( 'A section under the results, with the complete JSON report of the last scan.', 'qr-code-ai-qr-barcode-scanner' ) }
						checked={ showReport }
						onChange={ ( value ) => setAttributes( { showReport: value } ) }
					/>
					<ToggleControl
						__nextHasNoMarginBottom
						label={ __( 'Show a credit line', 'qr-code-ai-qr-barcode-scanner' ) }
						help={ __( 'A sentence about the open-source engine with links to QR Code AI. Off unless you turn it on.', 'qr-code-ai-qr-barcode-scanner' ) }
						checked={ showCredit }
						onChange={ ( value ) => setAttributes( { showCredit: value } ) }
					/>
				</PanelBody>
			</InspectorControls>
			<Preview showCredit={ showCredit } />
		</div>
	);
}

registerBlockType( metadata.name, { icon, edit: Edit, save: () => null } );
