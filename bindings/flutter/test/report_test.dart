// Pins lib/report.dart against the canonical wire contract. Runs on the host
// (no native lib) — it exercises ScanReport.fromJson on the repo's golden
// examples (spec/examples/, CI-validated against scan-report.schema.json) plus
// hand-crafted unknown-value inputs that MUST decode without throwing.
//
// The native scan path (QrcodeAiScanner.scan) is covered by the example app's
// integration_test on a real device/emulator (CI), not here.

import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:qr_barcode_scanner/report.dart';

void main() {
  final examples = Directory('../../spec/examples');
  final hasGoldens = examples.existsSync();
  final skipReason = hasGoldens
      ? null
      : 'spec/examples goldens absent (run from the repo)';

  ScanReport golden(String name) =>
      ScanReport.parse(File('${examples.path}/$name').readAsStringSync());

  group('canonical spec goldens', () {
    test('every golden decodes without throwing + keeps the envelope', () {
      final files = examples
          .listSync()
          .whereType<File>()
          .where((f) => f.path.endsWith('.json'))
          .toList();
      expect(files, isNotEmpty);
      for (final f in files) {
        final r = ScanReport.parse(f.readAsStringSync());
        expect(r.versions.scoreContract, 6, reason: f.path);
        expect(r.detections, isA<List<Detection>>(), reason: f.path);
        // pipeline 5 and later write both: every detection is located at least once
        // (an unavailable occurrence when no reader measured it)
        expect(r.versions.pipeline, 6, reason: f.path);
        expect(r.trace.saturation, isNotNull, reason: f.path);
        for (final d in r.detections) {
          expect(d.occurrences, isNotEmpty, reason: f.path);
        }
      }
    }, skip: skipReason);

    test('transparent-envelope → alpha block, envelope, placement hint', () {
      final r = golden('transparent-envelope.json');
      final a = r.alpha!;
      expect(a.background, 'white');
      expect(a.mode, AlphaMode.auto);
      expect(a.fallbackUsed, isFalse);
      expect(a.coverage, closeTo(0.612, 0.001));
      final env = a.envelope!;
      expect(env.placement, AlphaPlacement.lightOnly);
      expect(env.probes, isNotEmpty);
      expect(env.probes.first.decoded, isFalse);
      expect(env.probes.last.decoded, isTrue);
      expect(env.safeLuma.last.last, 255);
      expect(r.hints.whereType<HintAlphaBackgroundDependent>(), isNotEmpty);
    }, skip: skipReason);

    test('opaque goldens carry no alpha block at all', () {
      expect(golden('clean-url.json').alpha, isNull);
      expect(golden('no-detection.json').alpha, isNull);
    }, skip: skipReason);

    test('clean-url → typed url payload + grades', () {
      final d = golden('clean-url.json').detections.single;
      expect(d.symbology, Symbology.qrCode);
      expect(d.content.text, 'https://qrc-ai.com/76xMa');
      expect(d.payload, isA<PayloadUrl>());
      expect((d.payload as PayloadUrl).url, 'https://qrc-ai.com/76xMa');
    }, skip: skipReason);

    test('clean-url → score grades decode to enums', () {
      final s = golden('clean-url.json').score!;
      expect(s.grade, Grade.excellent);
      expect(s.uec!.grade, LetterGrade.a);
    }, skip: skipReason);

    test('crypto-bitcoin → PayloadCrypto fields', () {
      final p = golden('crypto-bitcoin.json').detections.single.payload;
      expect(p, isA<PayloadCrypto>());
      p as PayloadCrypto;
      expect(p.scheme, 'bitcoin');
      expect(p.address, startsWith('bc1q'));
      expect(p.amount, '0.01');
    }, skip: skipReason);

    test('no-detection → empty detections, null score', () {
      final r = golden('no-detection.json');
      expect(r.detections, isEmpty);
      expect(r.score, isNull);
    }, skip: skipReason);
  });

  group('additive tolerance — unknown values never throw (#[non_exhaustive])', () {
    test('unknown enum / payload kind / hint fall back', () {
      const json = '''
      {
        "detections": [{
          "symbology": "future_symbology",
          "content": {"text": "x", "raw": "", "charset": "future_charset"},
          "payload": {"kind": "future_kind", "weird": 1},
          "corners": null,
          "meta": {"version": null, "ec_level": null, "mask": null, "modules": null, "inverted": null},
          "engines": ["future_engine"]
        }],
        "score": null,
        "hints": [{"hint": "future_hint", "x": 2}],
        "trace": {"stages": [], "engine_panics": 0, "total_ms": 0},
        "versions": {"scanner": "9.9.9", "pipeline": 99, "score_contract": 99}
      }''';
      final r = ScanReport.parse(json);
      final d = r.detections.single;
      expect(d.symbology, Symbology.unknown);
      // a newer label is a complete, checked decoding — never `unknown`
      expect(d.content.charset, Charset.unrecognized);
      expect(d.content.charset.isLossy, isFalse);
      expect(d.payload, isA<PayloadUnknown>());
      expect((d.payload as PayloadUnknown).kind, 'future_kind');
      expect(d.engines.single, EngineKind.unknown);
      expect(d.meta.inverted, isNull);
      expect(r.hints.single, isA<HintUnknown>());
    });

    test('base64 raw decodes to bytes; bad base64 → empty (no throw)', () {
      const ok =
          '{"detections":[{"symbology":"qr_code","content":{"text":"hi","raw":"aGk=","charset":"utf8"},"payload":{"kind":"text"},"corners":null,"meta":{"version":1,"ec_level":"m","mask":0,"modules":21,"inverted":false},"engines":["rxing"]}],"score":null,"hints":[],"trace":{"stages":[],"engine_panics":0,"total_ms":0},"versions":{"scanner":"0.3.0","pipeline":1,"score_contract":3}}';
      final d = ScanReport.parse(ok).detections.single;
      expect(d.content.raw, [0x68, 0x69]); // "hi"
      expect(d.payload, isA<PayloadText>());
      expect(d.meta.ecLevel, EcLevel.m);
      // no designator observed, no FNC1, no identifier: keys absent → null
      expect(d.content.eci, isNull);
      expect(d.content.fnc1, isNull);
      expect(d.content.symbologyIdentifier, isNull);
    });

    test('gs1 requisites: absent key → empty, listed ones kept', () {
      String report(String payload) =>
          '{"detections":[{"symbology":"code128","content":{"text":"x","raw":"eA==","charset":"utf8","fnc1":"first"},"payload":$payload,"corners":null,"meta":{"version":null,"ec_level":null,"mask":null,"modules":null,"inverted":false},"engines":["rxing"]}],"score":null,"hints":[],"trace":{"stages":[],"engine_panics":0,"total_ms":0},"versions":{"scanner":"0.3.0","pipeline":1,"score_contract":3}}';
      final none =
          ScanReport.parse(
                report(
                  '{"kind":"gs1","elements":[{"ai":"00","value":"106141411234567897"}],"gtin":null,"conformant":true,"issues":[]}',
                ),
              ).detections.single.payload
              as PayloadGs1;
      expect(none.conformant, isTrue);
      expect(none.requisites, isEmpty);
      const open =
          'AI (37) requires (00): none is in this symbol; another symbol on the same item may carry it (GenSpecs 4.13.2, Table 4-5)';
      final label =
          ScanReport.parse(
                report(
                  '{"kind":"gs1","elements":[{"ai":"02","value":"09506000134352"},{"ai":"37","value":"024"}],"gtin":null,"conformant":true,"issues":[],"requisites":["$open"]}',
                ),
              ).detections.single.payload
              as PayloadGs1;
      expect(label.conformant, isTrue);
      expect(label.issues, isEmpty);
      expect(label.requisites, [open]);
    });

    test(
      'gs1 restricted circulation: absent → null, scopes read, unknown kept',
      () {
        String report(String payload) =>
            '{"detections":[{"symbology":"ean13","content":{"text":"2012345000001","raw":"MjAxMjM0NTAwMDAwMQ==","charset":"utf8"},"payload":$payload,"corners":null,"meta":{"version":null,"ec_level":null,"mask":null,"modules":null,"inverted":false},"engines":["rxing"]}],"score":null,"hints":[],"trace":{"stages":[],"engine_panics":0,"total_ms":0},"versions":{"scanner":"0.3.0","pipeline":1,"score_contract":3}}';
        PayloadGs1 gs1(String extra) =>
            ScanReport.parse(
                  report(
                    '{"kind":"gs1","elements":[{"ai":"01","value":"02012345000001"}],"gtin":"02012345000001"$extra,"conformant":true,"issues":[]}',
                  ),
                ).detections.single.payload
                as PayloadGs1;
        expect(gs1('').restrictedCirculation, isNull);
        expect(
          gs1(',"restricted_circulation":"region"').restrictedCirculation,
          RestrictedCirculation.region,
        );
        expect(
          gs1(',"restricted_circulation":"company"').restrictedCirculation,
          RestrictedCirculation.company,
        );
        expect(
          gs1(',"restricted_circulation":"elsewhere"').restrictedCirculation,
          RestrictedCirculation.unknown,
        );
        final rcn = gs1(',"restricted_circulation":"region"');
        expect(rcn.gtin, '02012345000001');
        expect(rcn.conformant, isTrue);
        expect(rcn.digitalLink, isNull);
      },
    );

    test('gs1 digital link keys: absent → null or empty, present ones kept', () {
      String report(String payload) =>
          '{"detections":[{"symbology":"qr_code","content":{"text":"x","raw":"eA==","charset":"utf8"},"payload":$payload,"corners":null,"meta":{"version":1,"ec_level":"m","mask":0,"modules":21,"inverted":false},"engines":["rxing"]}],"score":null,"hints":[],"trace":{"stages":[],"engine_panics":0,"total_ms":0},"versions":{"scanner":"0.3.0","pipeline":1,"score_contract":3}}';
      final gs1 =
          ScanReport.parse(
                report(
                  '{"kind":"gs1","elements":[{"ai":"01","value":"09506000134352"}],"gtin":"09506000134352","conformant":true,"issues":[],"digital_link":"https://id.gs1.org/01/09506000134352"}',
                ),
              ).detections.single.payload
              as PayloadGs1;
      expect(gs1.digitalLink, 'https://id.gs1.org/01/09506000134352');
      final older =
          ScanReport.parse(
                report(
                  '{"kind":"gs1_digital_link","url":"https://example.com/01/09506000134352","elements":[{"ai":"01","value":"09506000134352"}],"gtin":"09506000134352","conformant":true,"issues":[]}',
                ),
              ).detections.single.payload
              as PayloadGs1DigitalLink;
      expect(older.elementString, isNull);
      expect(older.canonical, isNull);
      expect(older.ignored, isEmpty);
      expect(older.compressed, isFalse);
      final dl =
          ScanReport.parse(
                report(
                  '{"kind":"gs1_digital_link","url":"https://example.com/01/09506000134352?src=mail","elements":[{"ai":"01","value":"09506000134352"}],"gtin":"09506000134352","conformant":true,"issues":[],"element_string":"0109506000134352","canonical":"https://id.gs1.org/01/09506000134352","ignored":["src=mail"]}',
                ),
              ).detections.single.payload
              as PayloadGs1DigitalLink;
      expect(dl.elementString, '0109506000134352');
      expect(dl.canonical, 'https://id.gs1.org/01/09506000134352');
      expect(dl.ignored, ['src=mail']);
      final compressed =
          ScanReport.parse(
                report(
                  '{"kind":"gs1_digital_link","url":"https://example.com/exMBZFlvQMDly-mRqD?src=mail","elements":[{"ai":"01","value":"09528765123457"},{"ai":"21","value":"123456789123"}],"gtin":null,"conformant":false,"issues":["x"],"ignored":["src=mail"],"compressed":true}',
                ),
              ).detections.single.payload
              as PayloadGs1DigitalLink;
      expect(compressed.compressed, isTrue);
      expect(compressed.gtin, isNull);
      expect(compressed.requisites, isEmpty);
      expect(compressed.elements.map((e) => '${e.ai}=${e.value}'), [
        '01=09528765123457',
        '21=123456789123',
      ]);
      expect(compressed.elementString, isNull);
      expect(compressed.canonical, isNull);
      expect(compressed.ignored, ['src=mail']);
    });
  });

  group('budget flag (spec/02 § Budget semantics)', () {
    ScanReport withTrace(String trace) => ScanReport.parse(
      '{"detections":[],"score":null,"hints":[],"trace":$trace,'
      '"versions":{"scanner":"0.9.0","pipeline":3,"score_contract":5}}',
    );

    test('an older report without the flag reads as unknown, never final', () {
      final r = withTrace('{"stages":[],"engine_panics":0,"total_ms":0}');
      expect(r.trace.budgetExhausted, isNull);
    });

    test('a cut and a final report keep their flag', () {
      final cut = withTrace(
        '{"stages":[],"engine_panics":0,"total_ms":0,"budget_exhausted":true}',
      );
      expect(cut.trace.budgetExhausted, isTrue);
      final whole = withTrace(
        '{"stages":[],"engine_panics":0,"total_ms":0,"budget_exhausted":false}',
      );
      expect(whole.trace.budgetExhausted, isFalse);
    });
  });

  group('occurrences and saturation (spec/01 § Occurrences)', () {
    const detection =
        '"symbology":"code128",'
        '"content":{"text":"STOCK-4827","raw":"U1RPQ0stNDgyNw==","charset":"utf8"},'
        '"payload":{"kind":"text"},"corners":null,'
        '"meta":{"version":null,"ec_level":null,"mask":null,"modules":null,"inverted":null},'
        '"engines":["rxing"]';
    const bare = '{"stages":[],"engine_panics":0,"total_ms":0}';
    ScanReport report(String occurrences, String trace) => ScanReport.parse(
      '{"detections":[{$detection$occurrences}],"score":null,"hints":[],'
      '"trace":$trace,"versions":{"scanner":"0.11.0","pipeline":5,"score_contract":5}}',
    );

    test('an older report has neither: unknown, never empty or false', () {
      final r = report('', bare);
      expect(r.detections.single.occurrences, isNull);
      expect(r.trace.saturation, isNull);
      expect(r.trace.formats, isNull);
    });

    test('a restricted scan names its symbologies; a newer one is unknown', () {
      final r = report(
        '',
        '{"stages":[],"engine_panics":0,"total_ms":0,'
            '"formats":["qr_code","code128","future_code"]}',
      );
      expect(r.trace.formats, [
        Symbology.qrCode,
        Symbology.code128,
        Symbology.unknown,
      ]);
    });

    test('DataBar Limited has its own label', () {
      expect(Symbology.from('data_bar_limited'), Symbology.dataBarLimited);
      expect(Symbology.from('data_bar'), Symbology.dataBar);
    });

    test('two printed copies are one detection with two occurrences', () {
      final r = report(
        ',"occurrences":['
            '{"geometry":{"kind":"segment","points":[{"x":64.5,"y":60.5},{"x":427.5,"y":60.5}],"reader":"rxing"}},'
            '{"geometry":{"kind":"segment","points":[{"x":64.5,"y":240.5},{"x":427.5,"y":240.5}],"reader":"rxing"}}]',
        '{"stages":[],"engine_panics":0,"total_ms":0,"budget_exhausted":false,'
            '"saturation":{"reads":false,"detections":false,"occurrences":true}}',
      );
      final occurrences = r.detections.single.occurrences!;
      expect(occurrences, hasLength(2));
      final second = occurrences[1].geometry;
      expect(second.kind, GeometryKind.segment);
      expect(second.reader, EngineKind.rxing);
      expect(second.points.map((p) => p.y).toList(), [240.5, 240.5]);
      final s = r.trace.saturation!;
      expect([s.reads, s.detections, s.occurrences], [false, false, true]);
    });

    test('the red of a copy is a number, or null where it was not measured', () {
      final r = report(
        ',"occurrences":['
        '{"geometry":{"kind":"segment","points":[{"x":64.5,"y":60.5},{"x":427.5,"y":60.5}],"reader":"rxing"},"red_ratio":0.631},'
        '{"geometry":{"kind":"segment","points":[{"x":64.5,"y":240.5},{"x":427.5,"y":240.5}],"reader":"rxing"},"red_ratio":0},'
        '{"geometry":{"kind":"unavailable","points":[],"reader":null}}]',
        bare,
      );
      final occurrences = r.detections.single.occurrences!;
      expect(occurrences.map((o) => o.redRatio).toList(), [0.631, 0.0, null]);
    });

    test('what the picture shows of a copy, or null where it was not read', () {
      final r = report(
        ',"occurrences":['
        '{"geometry":{"kind":"quad","points":[{"x":8,"y":4},{"x":108,"y":4},{"x":108,"y":104},{"x":8,"y":104}],"reader":"rxing"},'
        '"surface":{"light_on_dark":true,"dark_reflectance":0.007,"light_reflectance":1.0,'
        '"quiet_zone":[{"clear":1,"seen":1},{"clear":1.5,"seen":4},{"clear":4,"seen":4},{"clear":2.3,"seen":2.3}]}},'
        '{"geometry":{"kind":"unavailable","points":[],"reader":null}}]',
        bare,
      );
      final occurrences = r.detections.single.occurrences!;
      final surface = occurrences[0].surface!;
      expect(surface.lightOnDark, isTrue);
      expect(surface.darkReflectance, 0.007);
      expect(surface.lightReflectance, 1.0);
      expect(surface.quietZone.map((s) => s.clear).toList(), [
        1.0,
        1.5,
        4.0,
        2.3,
      ]);
      expect(surface.quietZone.map((s) => s.seen).toList(), [
        1.0,
        4.0,
        4.0,
        2.3,
      ]);
      expect(occurrences[1].surface, isNull);
    });

    test('unavailable has no reader; a newer kind reads as unknown', () {
      final r = report(
        ',"occurrences":['
        '{"geometry":{"kind":"unavailable","points":[],"reader":null}},'
        '{"geometry":{"kind":"future_kind","points":[{"x":1,"y":2}],"reader":"rqrr"}}]',
        bare,
      );
      final occurrences = r.detections.single.occurrences!;
      expect(occurrences[0].geometry.kind, GeometryKind.unavailable);
      expect(occurrences[0].geometry.points, isEmpty);
      expect(occurrences[0].geometry.reader, isNull);
      expect(occurrences[1].geometry.kind, GeometryKind.unknown);
      expect(occurrences[1].geometry.reader, EngineKind.rqrr);
    });
  });

  group('content contract (spec/01 § Content)', () {
    test('every charset label decodes; unknown is the only lossy one', () {
      expect(Charset.from('utf8'), Charset.utf8);
      expect(Charset.from('shift_jis'), Charset.shiftJis);
      expect(Charset.from('latin1'), Charset.latin1);
      expect(Charset.from('gb18030'), Charset.gb18030);
      expect(Charset.from('eci'), Charset.eci);
      expect(Charset.from('unknown'), Charset.unknown);
      expect(Charset.from('future_x'), Charset.unrecognized);
      for (final c in Charset.values) {
        expect(c.isLossy, c == Charset.unknown, reason: '$c');
      }
    });

    test('fnc1 positions decode; a newer one is unrecognized', () {
      expect(Fnc1Position.from('first'), Fnc1Position.first);
      expect(Fnc1Position.from('second'), Fnc1Position.second);
      expect(Fnc1Position.from('fifth'), Fnc1Position.unrecognized);
    });

    test('eci entries, an unlocated declaration and fnc1 on the wire', () {
      DecodedContent content(String json) => ScanReport.parse(
        '{"detections":[{"symbology":"qr_code","content":$json,'
        '"payload":{"kind":"text"},"corners":null,'
        '"meta":{"version":null,"ec_level":null,"mask":null,"modules":null,"inverted":null},'
        '"engines":["rxing"]}],"score":null,"hints":[],'
        '"trace":{"stages":[],"engine_panics":0,"total_ms":0},'
        '"versions":{"scanner":"0.9.0","pipeline":3,"score_contract":5}}',
      ).detections.single.content;
      final declared = content(
        '{"text":"Ą€","raw":"oeKCrA==","charset":"eci","eci":[{"designator":4,"start":0},{"designator":26,"start":1}]}',
      );
      expect(declared.charset, Charset.eci);
      expect(declared.eci!.map((e) => [e.designator, e.start]).toList(), [
        [4, 0],
        [26, 1],
      ]);
      final unlocated = content(
        '{"text":"\\ufffd","raw":"oQ==","charset":"unknown","eci":[],"fnc1":"first"}',
      );
      expect(unlocated.eci, isEmpty);
      expect(unlocated.charset.isLossy, isTrue);
      expect(unlocated.fnc1, Fnc1Position.first);
      final unmarked = content(
        '{"text":"日本中文","raw":"k/qWe9bQzsQ=","charset":"unknown"}',
      );
      expect(unmarked.eci, isNull);
      expect(unmarked.charset, Charset.unknown);
      final aim = content(
        '{"text":"37abc","raw":"MzdhYmM=","charset":"utf8","fnc1":"second"}',
      );
      expect(aim.fnc1, Fnc1Position.second);
    });

    test('the symbology identifier reads verbatim; anything else is null', () {
      DecodedContent content(String json) => ScanReport.parse(
        '{"detections":[{"symbology":"qr_code","content":$json,'
        '"payload":{"kind":"text"},"corners":null,'
        '"meta":{"version":null,"ec_level":null,"mask":null,"modules":null,"inverted":null},'
        '"engines":["rxing"]}],"score":null,"hints":[],'
        '"trace":{"stages":[],"engine_panics":0,"total_ms":0},'
        '"versions":{"scanner":"0.15.0","pipeline":6,"score_contract":6}}',
      ).detections.single.content;
      final gs1 = content(
        '{"text":"0109506000134352","raw":"MDEwOTUwNjAwMDEzNDM1Mg==","charset":"utf8","fnc1":"first","symbology_identifier":"]Q3"}',
      );
      expect(gs1.symbologyIdentifier, ']Q3');
      expect(gs1.fnc1, Fnc1Position.first);
      final notString = content(
        '{"text":"x","raw":"eA==","charset":"utf8","symbology_identifier":3}',
      );
      expect(notString.symbologyIdentifier, isNull);
    });
  });

  group('retail transmission (spec/01 § Retail)', () {
    ScanReport withRetail(String retail) => ScanReport.parse(
      '{"detections":[],"score":null,"hints":[],'
      '"trace":{"stages":[],"engine_panics":0,"total_ms":0},'
      '"versions":{"scanner":"0.15.0","pipeline":6,"score_contract":6}$retail}',
    );

    test('a report without the option has no retail block', () {
      expect(withRetail('').retail, isNull);
    });

    test('a pack of two symbols reads every key', () {
      final r = withRetail(
        ',"retail":{"mode":"mode2","gtin_conflict":false,'
        '"packs":[{"gtin":"09506000134352","gtin_native":"9506000134352",'
        '"members":[0,1],"source":0,"syntax":"element_string",'
        '"data":"010950600013435210L4827\\u001d17271231"}]}',
      );
      final retail = r.retail!;
      expect(retail.mode, RetailMode.mode2);
      expect(retail.gtinConflict, isFalse);
      final pack = retail.packs.single;
      expect(pack.gtin, '09506000134352');
      expect(pack.gtinNative, '9506000134352');
      expect(pack.members, [0, 1]);
      expect(pack.source, 0);
      expect(pack.syntax, TransmitSyntax.elementString);
      expect(pack.data, '010950600013435210L4827\u001d17271231');
      expect(pack.conflicts, isEmpty);
      expect(pack.label, isNull);
      expect(pack.transmissions, isEmpty);
      expect(retail.restrictedCirculation, isEmpty);
    });

    test('mode 3 reads labels, transmissions and the set-aside RCNs', () {
      final r = withRetail(
        ',"retail":{"mode":"mode3","gtin_conflict":false,'
        '"packs":[{"gtin":"09506000134352","gtin_native":"9506000134352",'
        '"members":[0,2],"source":0,"syntax":"element_string",'
        '"data":"0109506000134352","label":"00000001","transmissions":['
        '{"source":0,"syntax":"element_string","data":"0109506000134352"},'
        '{"source":2,"syntax":"plain","data":"9506000134352"}]}],'
        '"restricted_circulation":[{"source":1,"scope":"region",'
        '"data":"2012345000001","label":"00000002"}]}',
      );
      final retail = r.retail!;
      expect(retail.mode, RetailMode.mode3);
      expect(retail.gtinConflict, isFalse);
      final pack = retail.packs.single;
      expect(pack.label, '00000001');
      expect(pack.transmissions.map((t) => t.source).toList(), [0, 2]);
      expect(pack.transmissions.map((t) => t.syntax).toList(), [
        TransmitSyntax.elementString,
        TransmitSyntax.plain,
      ]);
      expect(pack.transmissions.map((t) => t.data).toList(), [
        '0109506000134352',
        '9506000134352',
      ]);
      final rcn = retail.restrictedCirculation.single;
      expect(rcn.source, 1);
      expect(rcn.scope, RestrictedCirculation.region);
      expect(rcn.data, '2012345000001');
      expect(rcn.label, '00000002');
      // modes 1 and 2 write the set-aside list without labels
      final one = withRetail(
        ',"retail":{"mode":"mode1","gtin_conflict":false,'
        '"packs":[],"restricted_circulation":[{"source":0,"scope":"company",'
        '"data":"02345673"}]}',
      );
      final company = one.retail!.restrictedCirculation.single;
      expect(company.scope, RestrictedCirculation.company);
      expect(company.data, '02345673');
      expect(company.label, isNull);
    });

    test('a later mode or syntax reads as unknown; conflicts read as text', () {
      final r = withRetail(
        ',"retail":{"mode":"mode4","gtin_conflict":true,'
        '"packs":[{"gtin":"09506000134352","members":[1],"source":1,'
        '"syntax":"future_syntax","data":"09506000134352",'
        '"conflicts":["AI (10) differs"]}]}',
      );
      final retail = r.retail!;
      expect(retail.mode, RetailMode.unknown);
      expect(retail.gtinConflict, isTrue);
      final pack = retail.packs.single;
      expect(pack.gtinNative, isNull);
      expect(pack.members, [1]);
      expect(pack.syntax, TransmitSyntax.unknown);
      expect(pack.conflicts, ['AI (10) differs']);
      expect(['off', 'mode1', 'mode2', 'mode3'].map(RetailMode.from).toList(), [
        RetailMode.off,
        RetailMode.mode1,
        RetailMode.mode2,
        RetailMode.mode3,
      ]);
      expect(TransmitSyntax.from('plain'), TransmitSyntax.plain);
    });
  });
}
