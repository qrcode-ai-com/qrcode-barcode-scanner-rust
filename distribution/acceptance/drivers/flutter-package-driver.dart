// Host side of the Flutter package's destination acceptance: flutter drive runs it beside
// flutter-package.dart (read that file first). Once the device has scanned, it writes the three
// reports the device sent as fast.json, frame.json and full.json in the directory QRSCAN_REPORTS
// names. The integration_test driver hands the data over only when the device's test passed: a
// scan that threw leaves no report, and the judge then fails the receipt.

import 'dart:io';

import 'package:integration_test/integration_test_driver.dart';

Future<void> main() async {
  final out = Platform.environment['QRSCAN_REPORTS'];
  if (out == null || out.isEmpty) {
    stderr.writeln('QRSCAN_REPORTS must name the directory for the three reports');
    exit(2);
  }
  await integrationDriver(
    responseDataCallback: (data) async {
      await Directory(out).create(recursive: true);
      for (final profile in ['fast', 'frame', 'full']) {
        final report = data?[profile];
        if (report is! String) {
          throw StateError('the device sent no $profile report');
        }
        final file = File('$out/$profile.json');
        await file.writeAsString(report, flush: true);
        stdout.writeln('QRSCAN_REPORT ${file.path} ${report.length} characters');
      }
    },
  );
}
