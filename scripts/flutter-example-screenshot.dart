// The pub.dev screenshots of the Flutter example, on a device or simulator.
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
// time limit, so that a slow emulator cannot cut the scan. Three screenshots
// go to the driver, which writes them, SYSTEM being android or ios:
//
//   example-SYSTEM-photo    the photo with its five codes outlined
//   example-SYSTEM          the five codes, listed under the photo
//   example-SYSTEM-no-code  the answer to a photo that holds no code
//
// Both files stay outside bindings/flutter, so the pub.dev archive does not
// ship them, and the example's own integration tests do not run this one.

import 'dart:io' show Platform;

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:integration_test/integration_test.dart';
import 'package:qr_barcode_scanner/qr_barcode_scanner.dart';
import 'package:qrcode_ai_scanner_example/main.dart';

/// Taps Scan and waits for the report of the scan.
Future<void> scan(WidgetTester tester) async {
  final button = find.byKey(const Key('scan'));
  // The keyboard of the budget field moves the page while it closes: a tap
  // before the page is still falls beside the button.
  FocusManager.instance.primaryFocus?.unfocus();
  await tester.pumpAndSettle();
  await tester.ensureVisible(button);
  await tester.pumpAndSettle();
  await tester.tap(button);
  // The scan runs on the Rust worker pool: wait for its report in real
  // time, a frame every 200 ms.
  final deadline = DateTime.now().add(const Duration(minutes: 2));
  while (find.byKey(const Key('summary')).evaluate().isEmpty) {
    if (DateTime.now().isAfter(deadline)) {
      fail('no scan report on screen after 2 minutes');
    }
    await tester.pump(const Duration(milliseconds: 200));
  }
  await tester.pumpAndSettle();
}

/// Drags the page to its start or to its end.
Future<void> dragPage(WidgetTester tester, {required bool toEnd}) async {
  await tester.drag(find.byType(ListView), Offset(0, toEnd ? -1000 : 1000));
  await tester.pumpAndSettle();
}

void main() {
  final binding = IntegrationTestWidgetsFlutterBinding.ensureInitialized();
  // A tap that misses its button must say so, not wait two minutes.
  WidgetController.hitTestWarningShouldBeFatal = true;
  final system = Platform.operatingSystem;

  testWidgets('the example lists five codes in one photo, none in another', (
    tester,
  ) async {
    await QrcodeAiScanner.init();
    await tester.pumpWidget(const DemoApp());
    await tester.enterText(find.byType(TextField), '0');
    await tester.testTextInput.receiveAction(TextInputAction.done);
    await scan(tester);
    // The list builds only what is near the screen: go to its end to find
    // the five codes.
    await dragPage(tester, toEnd: true);
    expect(find.text('5 detections'), findsOneWidget);
    expect(find.text('https://qrcode-ai.com'), findsOneWidget);
    // Android renders to a surface the plugin cannot read until it is
    // converted to an image; elsewhere this is a no-op.
    await binding.convertFlutterSurfaceToImage();
    await tester.pumpAndSettle();
    // A phone shows the photo and the five codes together at the end of the page.
    await binding.takeScreenshot('example-$system');
    await dragPage(tester, toEnd: false);
    await binding.takeScreenshot('example-$system-photo');

    await tester.tap(find.text('No code'));
    await tester.pumpAndSettle();
    await scan(tester);
    expect(find.text('No code found'), findsOneWidget);
    await dragPage(tester, toEnd: false);
    await binding.takeScreenshot('example-$system-no-code');
  });
}
