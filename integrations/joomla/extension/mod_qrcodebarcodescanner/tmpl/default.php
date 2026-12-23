<?php

/**
 * @package     QRCodeBarcodeScanner
 * @copyright   (C) 2026 SuperNovae Studio, QR Code AI
 * @license     GNU General Public License version 3 or later; see LICENSE.txt. This file is also
 *              available under the MIT License, see LICENSE-MIT.txt.
 */

\defined('_JEXEC') or die;

use Joomla\CMS\Language\Text;

/** @var \Joomla\CMS\Application\SiteApplication $app */
/** @var array $scanner */

$wa = $app->getDocument()->getWebAssetManager();
$wa->getRegistry()->addExtensionRegistryFile('mod_qrcodebarcodescanner');
$wa->useStyle('mod_qrcodebarcodescanner.scanner')->useScript('mod_qrcodebarcodescanner.view');

$e        = static fn (string $value): string => htmlspecialchars($value, ENT_QUOTES, 'UTF-8');
$id       = $scanner['id'];
$profiles = [
    'full'  => Text::_('MOD_QRCODEBARCODESCANNER_PROFILE_FULL'),
    'fast'  => Text::_('MOD_QRCODEBARCODESCANNER_PROFILE_FAST'),
    'frame' => Text::_('MOD_QRCODEBARCODESCANNER_PROFILE_FRAME'),
];
?>
<div class="qrbs" data-qrbs-root
    data-qrbs-texts="<?php echo $e(json_encode($scanner['texts'], JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES)); ?>"
    data-qrbs-package="<?php echo $e($scanner['engine']['package']); ?>"
    data-qrbs-version="<?php echo $e($scanner['engine']['version']); ?>"
    data-qrbs-wasm-sha256="<?php echo $e($scanner['engine']['wasm_sha256']); ?>"
    data-qrbs-engine-version="">
    <div class="qrbs__drop" data-qrbs="drop">
        <svg class="qrbs__art" viewBox="0 0 40 40" aria-hidden="true" focusable="false">
            <path class="qrbs__art-frame" d="M3 12V8a5 5 0 0 1 5-5h4M28 3h4a5 5 0 0 1 5 5v4M37 28v4a5 5 0 0 1-5 5h-4M12 37H8a5 5 0 0 1-5-5v-4" />
            <path class="qrbs__art-code" d="M11.8 9.8H18a2 2 0 0 1 2 2V18a2 2 0 0 1-2 2h-6.2a2 2 0 0 1-2-2v-6.2a2 2 0 0 1 2-2zM12 12v5.8h5.8V12zM13.4 13.4h3v3h-3zM23.4 9.8h3.4v3.4h-3.4zM26.8 13.2h3.4v3.4h-3.4zM20 13.2h3.4v3.4h-3.4zM23.4 16.6h3.4v3.4h-3.4zM9.8 23.4h3.4v3.4h-3.4zM16.6 23.4h3.4v3.4h-3.4zM13.2 26.8h3.4v3.4h-3.4zM23.4 23.4h3.4v3.4h-3.4zM26.8 20h3.4v3.4h-3.4zM26.8 26.8h3.4v3.4h-3.4zM20 26.8h3.4v3.4h-3.4z" />
        </svg>
        <p class="qrbs__lead"><?php echo $e(Text::_('MOD_QRCODEBARCODESCANNER_LEAD')); ?></p>
        <p class="qrbs__actions">
            <label class="qrbs__button">
                <input type="file" class="qrbs__input" data-qrbs="file" id="<?php echo $e($id . '-file'); ?>"
                    accept="image/png,image/jpeg,image/webp,image/gif">
                <span><?php echo $e(Text::_('MOD_QRCODEBARCODESCANNER_CHOOSE')); ?></span>
            </label>
            <label class="qrbs__button qrbs__button--quiet">
                <input type="file" class="qrbs__input" data-qrbs="camera" accept="image/*" capture="environment">
                <span><?php echo $e(Text::_('MOD_QRCODEBARCODESCANNER_CAMERA')); ?></span>
            </label>
        </p>
    </div>
    <div class="qrbs__result" data-qrbs="result" data-state="idle" data-scan="0">
        <p class="qrbs__summary" data-qrbs="summary"><?php echo $e($scanner['texts']['idle']); ?></p>
        <ol class="qrbs__detections" data-qrbs="detections" role="list"></ol>
    </div>
    <p class="qrbs__controls" hidden>
        <label for="<?php echo $e($id . '-profile'); ?>"><?php echo $e(Text::_('MOD_QRCODEBARCODESCANNER_MODE_QUESTION')); ?></label>
        <select id="<?php echo $e($id . '-profile'); ?>" data-qrbs="profile">
            <?php foreach ($profiles as $value => $label) : ?>
                <option value="<?php echo $e($value); ?>"<?php echo $value === $scanner['profile'] ? ' selected' : ''; ?>><?php echo $e($label); ?></option>
            <?php endforeach; ?>
        </select>
    </p>
    <details class="qrbs__report"<?php echo $scanner['showReport'] ? '' : ' hidden'; ?>>
        <summary><?php echo $e(Text::_('MOD_QRCODEBARCODESCANNER_REPORT')); ?></summary>
        <pre data-qrbs="report" data-scan="0" data-profile=""></pre>
    </details>
    <?php if ($scanner['showCredit']) : ?>
        <p class="qrbs__credit"><?php echo Text::sprintf(
            'MOD_QRCODEBARCODESCANNER_CREDIT',
            '<a href="' . $e(Text::_('MOD_QRCODEBARCODESCANNER_CREDIT_URL')) . '" rel="noopener">QR Code AI</a>'
        ); ?></p>
    <?php endif; ?>
</div>
