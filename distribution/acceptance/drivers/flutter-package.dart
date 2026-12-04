// Destination acceptance, Flutter package: scan the mixed fixture with the three profiles through
// the installed package, on a device, and hand one JSON report per profile to the host side,
// flutter-package-driver.dart, which writes fast.json, frame.json and full.json for
// `scripts/destination-acceptance.py reports` to judge. It judges nothing itself.
//
// Copy it into the app that added the package, as integration_test/acceptance.dart, with the
// driver as test_driver/acceptance.dart and the staged fixture as the asset
// assets/mixed-code128-qr.png, then, from the app:
//
//   QRSCAN_REPORTS=OUT_DIR flutter drive -d DEVICE \
//     --driver test_driver/acceptance.dart --target integration_test/acceptance.dart
//
// A report is the package's own decoding of the native JSON (ScanReport.raw), encoded again.

import 'dart:convert';

import 'package:flutter/services.dart' show rootBundle;
import 'package:flutter_test/flutter_test.dart';
import 'package:integration_test/integration_test.dart';
import 'package:qr_barcode_scanner/qr_barcode_scanner.dart';

void main() {
  final binding = IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  testWidgets('scan the mixed fixture with the three profiles', (tester) async {
    await QrcodeAiScanner.init();
    final data = await rootBundle.load('assets/mixed-code128-qr.png');
    final bytes = data.buffer.asUint8List(data.offsetInBytes, data.lengthInBytes);
    final reports = <String, String>{};
    for (final profile in ['fast', 'frame', 'full']) {
      // 0 is no budget, as for every other destination.
      final report = await QrcodeAiScanner.scan(bytes, profile: profile, budgetMs: 0);
      reports[profile] = jsonEncode(report.raw);
      final read = (report.raw['detections'] as List)
          .map((detection) => '${detection['symbology']}:${detection['content']['text']}')
          .join(' ');
      // ignore: avoid_print
      print('QRSCAN_ACCEPTANCE $profile engine ${report.versions.scanner}: $read');
    }
    binding.reportData = reports;
  });
}
