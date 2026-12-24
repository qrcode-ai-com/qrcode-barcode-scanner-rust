// Fails unless pub.dev would detect exactly MIT, Apache-2.0 and ISC in a
// package.
//
// pub.dev learns a package's licenses from pana, its analyzer. pana reads the
// one file named LICENSE at the package root: detectLicenseInDir keeps each
// license text found with a confidence of at least 0.95, and nothing at all
// when more than half of the file's tokens, or 50 in a row, belong to no
// license; LicenseTags.fromLicenses turns what it keeps into the package's
// license tags. This program calls those same functions, from the pana that
// pubspec.lock resolves, on one package directory, prints what pana keeps
// with its confidences and tags, and exits 1 unless the licenses it keeps
// are exactly MIT, Apache-2.0 and ISC.
//
// It reads local files only: pana's SPDX corpus ships inside the pana
// package, which `dart run` resolves (a compiled executable would not find
// it). pana's own license_detector_bin is not used: in pana 0.23.19 it casts
// its --threshold option string to a double and crashes.
//
// pana finds the texts in any order, so the order is not checked here:
// scripts/stage-flutter-package.py holds the Flutter LICENSE to its exact
// bytes (the MIT text, the Apache-2.0 text and the ISC text, with a blank line
// between two).
//
// Usage: dart run bin/pana_license_check.dart <package-directory>

import 'dart:convert';
import 'dart:io';

import 'package:pana/pana.dart' show packageVersion;
import 'package:pana/src/license.dart' show detectLicenseInDir;
import 'package:pana/src/license_detection/license_detector.dart'
    show detectLicense;
import 'package:pana/src/tag/license_tags.dart' show LicenseTags;

const expected = {'MIT', 'Apache-2.0', 'ISC'};

// The threshold detectLicenseInDir applies; used here only to print the
// confidence of each match, never to decide.
const threshold = 0.95;

Future<void> main(List<String> args) async {
  if (args.length != 1 || !Directory(args.single).existsSync()) {
    stderr.writeln(
      'usage: dart run bin/pana_license_check.dart <package-directory>',
    );
    exit(2);
  }
  final directory = args.single;
  final file = File('$directory/LICENSE');
  stdout.writeln('pana $packageVersion on ${file.path}');

  if (file.existsSync()) {
    // Decoded as pana decodes it.
    final content = utf8.decode(await file.readAsBytes(), allowMalformed: true);
    final result = await detectLicense(content, threshold);
    stdout.writeln(
      '  ${file.lengthSync()} bytes; '
      'unclaimed tokens ${(result.unclaimedTokenPercentage * 100).toStringAsFixed(2)}%, '
      'longest unclaimed run ${result.longestUnclaimedTokenCount} tokens',
    );
    for (final match in result.matches) {
      stdout.writeln(
        '  match ${match.identifier.padRight(10)} '
        'confidence ${match.confidence.toStringAsFixed(4)} '
        'at characters ${match.start.offset}-${match.end.offset}',
      );
    }
  } else {
    stdout.writeln('  no LICENSE file');
  }

  final licenses = await detectLicenseInDir(directory);
  final found = {for (final license in licenses) license.spdxIdentifier};
  stdout.writeln(
    'licenses pub.dev records: ${found.isEmpty ? '(none)' : found.join(', ')}',
  );
  stdout.writeln('tags: ${LicenseTags.fromLicenses(licenses).tags.join(', ')}');

  final missing = expected.difference(found);
  final extra = found.difference(expected);
  if (missing.isEmpty && extra.isEmpty) {
    stdout.writeln('ok: pana detects ${expected.join(', ')}');
    return;
  }
  final reasons = [
    if (missing.isNotEmpty) 'missing ${missing.join(', ')}',
    if (extra.isNotEmpty) 'unexpected ${extra.join(', ')}',
  ];
  final annotation = Platform.environment['GITHUB_ACTIONS'] == 'true'
      ? '::error::'
      : '';
  stderr.writeln(
    '${annotation}pana would not record exactly '
    '${expected.join(', ')} for this package: ${reasons.join('; ')}',
  );
  exit(1);
}
