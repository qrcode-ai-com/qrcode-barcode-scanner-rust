<?php

// Destination acceptance, PHP package: scan one image with the three profiles through the
// installed package and write one JSON report per profile, for
// `scripts/destination-acceptance.py reports` to judge.
//
//   php php-package.php IMAGE OUT_DIR [QRSCAN [EDGES_DIR]]
//
// Run it from the project that installed the package: the autoloader is read from the current
// directory, not from this file's. QRSCAN is the installed command, `qrscan` on PATH by default.
// Each file is the text the command printed, unchanged. With EDGES_DIR, the folder `stage --edges`
// wrote, blank.json and not-an-image.json say how the package answers the two edge inputs: the
// report, or {"refused": "the message"}. This program judges nothing.

declare(strict_types=1);

[$image, $out, $binary, $edges] = array_slice($argv, 1) + [null, null, 'qrscan', null];
if ($image === null || $out === null) {
    fwrite(STDERR, "usage: php php-package.php IMAGE OUT_DIR [QRSCAN [EDGES_DIR]]\n");
    exit(2);
}
require getcwd() . '/vendor/autoload.php';

use QrcodeAi\BarcodeScanner\Exception\ScanFailed;
use QrcodeAi\BarcodeScanner\Profile;
use QrcodeAi\BarcodeScanner\Scanner;

if (!is_dir($out) && !mkdir($out, 0o777, true)) {
    fwrite(STDERR, "cannot create $out\n");
    exit(1);
}
$scanner = new Scanner($binary);
foreach ([Profile::Fast, Profile::Frame, Profile::Full] as $profile) {
    $report = $scanner->scan($image, $profile, 0);
    file_put_contents($out . '/' . $profile->value . '.json', $report->json);
    echo $profile->value, ' ', implode(' ', array_map(
        static fn (array $row): string => $row['symbology'] . ':' . $row['content']['text'],
        $report->detections(),
    )), "\n";
}
foreach ($edges === null ? [] : ['blank', 'not-an-image'] as $name) {
    try {
        $answer = $scanner->scan($edges . '/' . $name . '.png', Profile::Full, 0)->json;
    } catch (ScanFailed $error) {
        $answer = json_encode(['refused' => $error->engineCode . ' ' . $error->getMessage()], JSON_THROW_ON_ERROR);
    }
    file_put_contents($out . '/' . $name . '.json', $answer);
    echo $name, ' ', substr($answer, 0, 100), "\n";
}
