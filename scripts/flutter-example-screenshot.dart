// The pub.dev screenshot of the Flutter example, on a device or simulator.
//
// flutter-qualification.yml copies this file into the staged example as
// integration_test/screenshot.dart, and its driver,
// scripts/flutter-example-screenshot-driver.dart, as
// test_driver/screenshot_driver.dart, then runs, from the example:
//
//   flutter drive -d DEVICE --driver test_driver/screenshot_driver.dart \
//     --target integration_test/screenshot.dart
//
// The app opens on the market photo and scans it with the full profile and no
// time limit, so that a slow emulator cannot cut the scan; once the summary
// counts the five codes, the screenshot goes to the driver, which writes it. Both files stay outside
// bindings/flutter, so the pub.dev archive does not ship them, and the
// example's own integration tests do not run this one.

import 'dart:io' show Platform;

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:integration_test/integration_test.dart';
import 'package:qr_barcode_scanner/qr_barcode_scanner.dart';
import 'package:qrcode_ai_scanner_example/main.dart';

void main() {
  final binding = IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  testWidgets('the example lists the five codes of the market photo', (
    tester,
  ) async {
    await QrcodeAiScanner.init();
    await tester.pumpWidget(const DemoApp());
    await tester.enterText(find.byType(TextField), '0');
    await tester.testTextInput.receiveAction(TextInputAction.done);
    await tester.pump();
    await tester.tap(find.byKey(const Key('scan')));
    // The scan runs on the Rust worker pool: wait for its report in real
    // time, a frame every 200 ms.
    final deadline = DateTime.now().add(const Duration(minutes: 2));
    while (find.byKey(const Key('summary')).evaluate().isEmpty) {
      if (DateTime.now().isAfter(deadline)) {
        fail('no scan report on screen after 2 minutes');
      }
      await tester.pump(const Duration(milliseconds: 200));
    }
    expect(find.text('5 detections'), findsOneWidget);
    expect(find.text('https://qrcode-ai.com'), findsOneWidget);
    // Android renders to a surface the plugin cannot read until it is
    // converted to an image; elsewhere this is a no-op.
    await binding.convertFlutterSurfaceToImage();
    // A phone shows the photo and the five codes together once the page is at its end.
    await tester.drag(find.byType(ListView), const Offset(0, -1000));
    await tester.pumpAndSettle();
    await binding.takeScreenshot('example-${Platform.operatingSystem}');
  });
}
