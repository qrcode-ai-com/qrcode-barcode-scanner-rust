<?php

// SPDX-License-Identifier: MIT

declare(strict_types=1);

namespace QrcodeAi\BarcodeScanner\Exception;

/**
 * The installed qrscan is not one this package accepts: older than Scanner::SUPPORTED_ENGINE, of
 * another major version, or a command that does not say its version.
 */
final class UnsupportedVersion extends ScannerException
{
}
