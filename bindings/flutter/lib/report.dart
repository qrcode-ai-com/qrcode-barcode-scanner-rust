// Typed Dart mirror of the ScanReport wire contract.
//
// SSOT: `spec/scan-report.schema.json` + `bindings/report-types.d.ts`. This file
// ports that contract field-for-field. The native side returns a JSON string
// (the one serde contract every binding shares — py/node/wasm/uniffi); the
// facade `jsonDecode`s it and hands the map to `ScanReport.fromJson`.
//
// Additive tolerance is MANDATORY (the Rust enums are `#[non_exhaustive]`, the
// schema says consumers MUST accept unknown values): every enum has an
// `unknown` fallback — `Charset` and `Fnc1Position` call theirs
// `unrecognized`, because `unknown` is a real charset wire value — and
// `Payload`/`Hint` have catch-all variants that keep the raw map. `fromJson`
// NEVER throws on an unknown enum/kind.
//
// R2: `scripts/sync-report-types` could emit this from the same SSOT; for now
// it is hand-maintained, pinned by the round-trip test in test/report_test.dart.

import 'dart:convert';
import 'dart:typed_data';

// ─────────────────────────── enums ───────────────────────────

enum Symbology {
  qrCode,
  microQrCode,
  rectangularMicroQrCode,
  dataMatrix,
  aztec,
  pdf417,
  maxiCode,
  ean13,
  ean8,
  upcA,
  upcE,
  code128,
  code39,
  code93,
  codabar,
  itf,
  dataBar,
  dataBarExpanded,
  telepen,
  dataBarLimited,
  unknown;

  static Symbology from(Object? v) => switch (v) {
    'qr_code' => qrCode,
    'micro_qr_code' => microQrCode,
    'rectangular_micro_qr_code' => rectangularMicroQrCode,
    'data_matrix' => dataMatrix,
    'aztec' => aztec,
    'pdf417' => pdf417,
    'maxi_code' => maxiCode,
    'ean13' => ean13,
    'ean8' => ean8,
    'upc_a' => upcA,
    'upc_e' => upcE,
    'code128' => code128,
    'code39' => code39,
    'code93' => code93,
    'codabar' => codabar,
    'itf' => itf,
    'data_bar' => dataBar,
    'data_bar_expanded' => dataBarExpanded,
    'telepen' => telepen,
    'data_bar_limited' => dataBarLimited,
    _ => unknown,
  };
}

enum EngineKind {
  rxing,

  /// The scanner's own reader of QR grids.
  qrGrid,
  rescue,

  /// [qrGrid] in a report of 0.15 or older; no newer report holds it.
  rqrr,
  unknown;

  static EngineKind from(Object? v) => switch (v) {
    'rxing' => rxing,
    'qr_grid' => qrGrid,
    'rescue' => rescue,
    'rqrr' => rqrr,
    _ => unknown,
  };
}

enum EcLevel {
  l,
  m,
  q,
  h,
  unknown;

  static EcLevel from(Object? v) => switch (v) {
    'l' => l,
    'm' => m,
    'q' => q,
    'h' => h,
    _ => unknown,
  };
}

/// How [DecodedContent.text] relates to [DecodedContent.raw] (spec/01 §
/// Content). [unknown] is the only lossy value, forever; every other value,
/// [unrecognized] included, is a complete decoding the scanner checked (the
/// declared interpretation only when [DecodedContent.eci] lists it).
enum Charset {
  utf8,
  shiftJis,
  latin1,

  /// WHATWG gb18030 decoding of raw.
  gb18030,

  /// raw decoded under [DecodedContent.eci].
  eci,

  /// Not a complete decoding (U+FFFD = unread bytes): use raw.
  unknown,

  /// A newer wire value: still a complete, checked decoding.
  unrecognized;

  /// True only for [unknown], forever.
  bool get isLossy => this == Charset.unknown;

  static Charset from(Object? v) => switch (v) {
    'utf8' => utf8,
    'shift_jis' => shiftJis,
    'latin1' => latin1,
    'gb18030' => gb18030,
    'eci' => eci,
    'unknown' => unknown,
    _ => unrecognized,
  };
}

/// FNC1 position: [first] GS1 mode; [second] AIM application mode (raw
/// starts with the application indicator).
enum Fnc1Position {
  first,
  second,
  unrecognized;

  static Fnc1Position from(Object? v) => switch (v) {
    'first' => first,
    'second' => second,
    _ => unrecognized,
  };
}

/// The 0–100 scannability band.
enum Grade {
  excellent,
  good,
  acceptable,
  fair,
  poor,
  unknown;

  static Grade from(Object? v) => switch (v) {
    'excellent' => excellent,
    'good' => good,
    'acceptable' => acceptable,
    'fair' => fair,
    'poor' => poor,
    _ => unknown,
  };
}

/// ISO 15415 / UEC letter grade (A…F). Shared by `UecReport.grade`,
/// `Iso15415Report.overall`, and each `IsoParameter.grade`.
enum LetterGrade {
  a,
  b,
  c,
  d,
  f,
  unknown;

  static LetterGrade from(Object? v) => switch (v) {
    'a' => a,
    'b' => b,
    'c' => c,
    'd' => d,
    'f' => f,
    _ => unknown,
  };
}

enum StressAxis {
  resolution,
  blur,
  contrast,
  perspective,
  rotation,
  lighting,
  unknown;

  static StressAxis from(Object? v) => switch (v) {
    'resolution' => resolution,
    'blur' => blur,
    'contrast' => contrast,
    'perspective' => perspective,
    'rotation' => rotation,
    'lighting' => lighting,
    _ => unknown,
  };
}

// ─────────────────────────── helpers ───────────────────────────

Map<String, dynamic> _obj(Object? v) =>
    v is Map ? v.cast<String, dynamic>() : const {};
List<Map<String, dynamic>> _objList(Object? v) =>
    v is List ? v.map(_obj).toList() : const [];
List<String> _strList(Object? v) =>
    v is List ? v.map((e) => '$e').toList() : const [];
int? _int(Object? v) => v is num ? v.toInt() : null;
double _double(Object? v) => v is num ? v.toDouble() : 0;

/// A number that may be absent.
double? _doubleOrNull(Object? v) => v is num ? v.toDouble() : null;
String _str(Object? v) => v is String ? v : '';

// ─────────────────────────── leaf types ───────────────────────────

class Point {
  final double x, y;
  const Point(this.x, this.y);
  factory Point.fromJson(Map<String, dynamic> j) =>
      Point(_double(j['x']), _double(j['y']));
}

class Gs1Element {
  final String ai, value;
  const Gs1Element(this.ai, this.value);
  factory Gs1Element.fromJson(Map<String, dynamic> j) =>
      Gs1Element(_str(j['ai']), _str(j['value']));
}

/// One ECI designator (ISO/IEC 18004 §7.4.2): number 0–999999 and byte
/// offset into raw (-1 if missing).
class EciSegment {
  final int designator;
  final int start;
  const EciSegment(this.designator, this.start);
  factory EciSegment.fromJson(Map<String, dynamic> j) =>
      EciSegment(_int(j['designator']) ?? -1, _int(j['start']) ?? -1);
}

/// One exact reading of a symbol's data — compare contents by identity
/// (symbology, raw, fnc1, compatible eci), never by text.
class DecodedContent {
  final String text;

  /// QR family: the original bytes; other symbologies: the bytes of the
  /// engine's reading, which under an ECI can omit a segment the engine
  /// could not decode (base64-decoded from the wire `raw` string).
  final Uint8List raw;
  final Charset charset;

  /// null = none observed (key absent); empty = ECI signalled but not located.
  final List<EciSegment>? eci;

  /// null = none observed or not reported by the symbology.
  final Fnc1Position? fnc1;

  /// ISO/IEC 15424 symbology identifier of the symbol as read (`]Q3` for a
  /// GS1 QR Code): the symbology and the options of its transmission, which
  /// carries no ECI escape, so never an ECI modifier. [raw] keeps the
  /// decoding engine's form for DataBar, DataBar Expanded, UPC-A, UPC-E and
  /// Codabar (spec/01). Not part of the content identity. null = unknown
  /// (key absent).
  final String? symbologyIdentifier;
  const DecodedContent(
    this.text,
    this.raw,
    this.charset, [
    this.eci,
    this.fnc1,
    this.symbologyIdentifier,
  ]);

  factory DecodedContent.fromJson(Map<String, dynamic> j) {
    Uint8List raw;
    try {
      raw = base64.decode(_str(j['raw']));
    } catch (_) {
      raw = Uint8List(0);
    }
    final eci = j['eci'];
    final fnc1 = j['fnc1'];
    final identifier = j['symbology_identifier'];
    return DecodedContent(
      _str(j['text']),
      raw,
      Charset.from(j['charset']),
      eci is List ? _objList(eci).map(EciSegment.fromJson).toList() : null,
      fnc1 == null ? null : Fnc1Position.from(fnc1),
      identifier is String ? identifier : null,
    );
  }
}

class QrMeta {
  final int? version;
  final EcLevel? ecLevel;
  final int? mask;
  final int? modules;

  /// Symbol is photometrically inverted (light-on-dark); null when ungeometried.
  final bool? inverted;
  const QrMeta(
    this.version,
    this.ecLevel,
    this.mask,
    this.modules,
    this.inverted,
  );

  factory QrMeta.fromJson(Map<String, dynamic> j) => QrMeta(
    _int(j['version']),
    j['ec_level'] == null ? null : EcLevel.from(j['ec_level']),
    _int(j['mask']),
    _int(j['modules']),
    j['inverted'] as bool?,
  );
}

// ─────────────────────────── Payload (tagged union) ───────────────────────────

/// Typed payload classification. Unknown `kind`s decode to [PayloadUnknown]
/// (never a throw) — the schema mandates additive tolerance.
sealed class Payload {
  /// The wire discriminator (`url` · `wifi` · … · or an unrecognised value).
  String get kind;

  factory Payload.fromJson(Map<String, dynamic> j) {
    final kind = _str(j['kind']);
    return switch (kind) {
      'url' => PayloadUrl(_str(j['url'])),
      'wifi' => PayloadWifi(
        ssid: _str(j['ssid']),
        security: _str(j['security']),
        password: j['password'] as String?,
        hidden: j['hidden'] == true,
      ),
      'email' => PayloadEmail(
        to: _str(j['to']),
        subject: j['subject'] as String?,
        body: j['body'] as String?,
      ),
      'sms' => PayloadSms(
        number: _str(j['number']),
        body: j['body'] as String?,
      ),
      'tel' => PayloadTel(_str(j['number'])),
      'geo' => PayloadGeo(_double(j['lat']), _double(j['lon'])),
      'gs1' => PayloadGs1(
        elements: _objList(j['elements']).map(Gs1Element.fromJson).toList(),
        gtin: j['gtin'] as String?,
        restrictedCirculation: j['restricted_circulation'] == null
            ? null
            : RestrictedCirculation.from(j['restricted_circulation']),
        conformant: j['conformant'] == true,
        issues: _strList(j['issues']),
        requisites: _strList(j['requisites']),
        digitalLink: j['digital_link'] as String?,
      ),
      'gs1_digital_link' => PayloadGs1DigitalLink(
        url: _str(j['url']),
        elements: _objList(j['elements']).map(Gs1Element.fromJson).toList(),
        gtin: j['gtin'] as String?,
        conformant: j['conformant'] == true,
        issues: _strList(j['issues']),
        requisites: _strList(j['requisites']),
        elementString: j['element_string'] as String?,
        canonical: j['canonical'] as String?,
        ignored: _strList(j['ignored']),
        compressed: j['compressed'] == true,
      ),
      'me_card' => PayloadMeCard(
        name: j['name'] as String?,
        tel: j['tel'] as String?,
        email: j['email'] as String?,
        url: j['url'] as String?,
      ),
      'crypto' => PayloadCrypto(
        scheme: _str(j['scheme']),
        address: _str(j['address']),
        amount: j['amount'] as String?,
      ),
      'v_card' => PayloadVCard(_str(j['raw'])),
      'v_event' => PayloadVEvent(_str(j['raw'])),
      'text' => const PayloadText(),
      _ => PayloadUnknown(kind, j),
    };
  }
}

class PayloadUrl implements Payload {
  @override
  String get kind => 'url';
  final String url;
  const PayloadUrl(this.url);
}

class PayloadWifi implements Payload {
  @override
  String get kind => 'wifi';
  final String ssid, security;
  final String? password;
  final bool hidden;
  const PayloadWifi({
    required this.ssid,
    required this.security,
    required this.password,
    required this.hidden,
  });
}

class PayloadEmail implements Payload {
  @override
  String get kind => 'email';
  final String to;
  final String? subject, body;
  const PayloadEmail({
    required this.to,
    required this.subject,
    required this.body,
  });
}

class PayloadSms implements Payload {
  @override
  String get kind => 'sms';
  final String number;
  final String? body;
  const PayloadSms({required this.number, required this.body});
}

class PayloadTel implements Payload {
  @override
  String get kind => 'tel';
  final String number;
  const PayloadTel(this.number);
}

class PayloadGeo implements Payload {
  @override
  String get kind => 'geo';
  final double lat, lon;
  const PayloadGeo(this.lat, this.lon);
}

class PayloadGs1 implements Payload {
  @override
  String get kind => 'gs1';
  final List<Gs1Element> elements;

  /// AI 01 value when present. For an EAN/UPC symbol, its digits
  /// zero-filled to 14, also when they are a Restricted Circulation Number
  /// ([restrictedCirculation]).
  final String? gtin;

  /// An EAN-13, EAN-8, UPC-A or UPC-E symbol whose digits are a Restricted
  /// Circulation Number, not a GTIN (GS1 General Specifications 1.2.2.2.1):
  /// the scope it is valid in. Only these four symbols may carry one, so it
  /// is no issue there; under an AI (any other GS1 carrier, a Digital Link
  /// URI) it is. A UPC-E also carries numbers for one company's own use that
  /// are a GTIN in a UPC-A (2.1.11.3, 7.10). Null otherwise.
  final RestrictedCirculation? restrictedCirculation;
  final bool conformant;
  final List<String> issues;

  /// Requirements of the trade item that this symbol does not meet (GS1
  /// General Specifications 4.13.2): another symbol on the same item may
  /// carry them, so they do not affect [conformant]. Empty when the key is
  /// absent.
  final List<String> requisites;

  /// The GS1 Digital Link URI of this element string on
  /// `https://id.gs1.org` (DL URI Syntax 1.7.0 §4.12). Null when the element
  /// string has an issue, no primary key, an AI that a Digital Link does not
  /// carry as a data attribute, a key without the qualifier its path
  /// requires (a payment slip, 415, without its reference, 8020), or a key
  /// of four digits and nothing after them (§6.1.1), and for a Restricted
  /// Circulation Number.
  final String? digitalLink;
  const PayloadGs1({
    required this.elements,
    required this.gtin,
    this.restrictedCirculation,
    required this.conformant,
    required this.issues,
    this.requisites = const [],
    this.digitalLink,
  });
}

class PayloadGs1DigitalLink implements Payload {
  @override
  String get kind => 'gs1_digital_link';
  final String url;
  final List<Gs1Element> elements;

  /// The AI (01) path value when the primary key is a GTIN; null for a
  /// [compressed] URI, whose keys carry no check.
  final String? gtin;
  final bool conformant;
  final List<String> issues;

  /// Requirements of the trade item that the URI's AIs do not meet, as for
  /// [PayloadGs1.requisites]; they do not affect [conformant]. Empty for a
  /// [compressed] URI.
  final List<String> requisites;

  /// The element string the URI states, as a reader transmits it (a GS,
  /// 0x1D, after a variable-length value that another follows). Null when
  /// the URI's GS1 data has an issue, and for a compressed URI.
  final String? elementString;

  /// The canonical form of the URI (DL URI Syntax 1.7.0 §4.12):
  /// `https://id.gs1.org`, the data attributes in the lexical order of their
  /// AIs. Null when [elementString] is.
  final String? canonical;

  /// The query string parameters that are no AI, as written; every
  /// parameter of a compressed URI.
  final List<String> ignored;

  /// A compressed URI: its final path segment is an EPC binary string
  /// (SGTIN-96) decompressed offline to [elements], an issue of the URI's
  /// form, so the URI is not conformant. The compressed form carries no
  /// check digit: the keys are unverified and nothing is derived from them
  /// ([gtin], [elementString] and [canonical] are null, [requisites] is
  /// empty).
  final bool compressed;
  const PayloadGs1DigitalLink({
    required this.url,
    required this.elements,
    required this.gtin,
    required this.conformant,
    required this.issues,
    this.requisites = const [],
    this.elementString,
    this.canonical,
    this.ignored = const [],
    this.compressed = false,
  });
}

class PayloadMeCard implements Payload {
  @override
  String get kind => 'me_card';
  final String? name, tel, email, url;
  const PayloadMeCard({
    required this.name,
    required this.tel,
    required this.email,
    required this.url,
  });
}

class PayloadCrypto implements Payload {
  @override
  String get kind => 'crypto';
  final String scheme, address;
  final String? amount;
  const PayloadCrypto({
    required this.scheme,
    required this.address,
    required this.amount,
  });
}

class PayloadVCard implements Payload {
  @override
  String get kind => 'v_card';
  final String raw;
  const PayloadVCard(this.raw);
}

class PayloadVEvent implements Payload {
  @override
  String get kind => 'v_event';
  final String raw;
  const PayloadVEvent(this.raw);
}

class PayloadText implements Payload {
  @override
  String get kind => 'text';
  const PayloadText();
}

/// A `kind` this binding version doesn't model — keeps the raw map so callers
/// can still read it. Forward-compatible by construction.
class PayloadUnknown implements Payload {
  @override
  final String kind;
  final Map<String, dynamic> raw;
  const PayloadUnknown(this.kind, this.raw);
}

// ─────────────────────────── Detection ───────────────────────────

class Detection {
  final Symbology symbology;
  final DecodedContent content;
  final Payload payload;
  final List<Point>? corners;
  final QrMeta meta;
  final List<EngineKind> engines;

  /// Where each physical copy of this content was measured (spec/01
  /// § Occurrences): 1 to 16, earliest observed first. Two printed copies
  /// of one content are ONE detection with two occurrences. null: a report
  /// older than pipeline 5 (unknown). Independent of [corners].
  final List<Occurrence>? occurrences;
  const Detection(
    this.symbology,
    this.content,
    this.payload,
    this.corners,
    this.meta,
    this.engines, [
    this.occurrences,
  ]);

  factory Detection.fromJson(Map<String, dynamic> j) => Detection(
    Symbology.from(j['symbology']),
    DecodedContent.fromJson(_obj(j['content'])),
    Payload.fromJson(_obj(j['payload'])),
    j['corners'] is List
        ? (j['corners'] as List).map((c) => Point.fromJson(_obj(c))).toList()
        : null,
    QrMeta.fromJson(_obj(j['meta'])),
    (j['engines'] as List? ?? const []).map(EngineKind.from).toList(),
    j['occurrences'] is List
        ? _objList(j['occurrences']).map(Occurrence.fromJson).toList()
        : null,
  );
}

/// What an occurrence's points are (spec/01 § Occurrences). Later versions
/// may add kinds: they read as [unknown].
enum GeometryKind {
  quad,
  segment,
  partial,
  unavailable,
  unknown;

  static GeometryKind from(Object? v) => switch (v) {
    'quad' => quad,
    'segment' => segment,
    'partial' => partial,
    'unavailable' => unavailable,
    _ => unknown,
  };
}

/// What was measured of one symbol, in stored-pixel image coordinates
/// (y down), never completed, extended or reconstructed. The quad of a QR Code
/// is the one its reader measured, laid on the picture where the picture shows
/// its outline. A quad is
/// clockwise; for the QR family its first point is the symbol's origin
/// corner in every rotation, mirrored or not.
class OccurrenceGeometry {
  final GeometryKind kind;

  /// quad 4 · segment 2 · partial 1-8 · unavailable none.
  final List<Point> points;

  /// The decoder that measured the points (never rescue: a rescued grid is
  /// qr_grid's); null exactly when [kind] is unavailable.
  final EngineKind? reader;
  const OccurrenceGeometry(this.kind, this.points, this.reader);
  factory OccurrenceGeometry.fromJson(Map<String, dynamic> j) =>
      OccurrenceGeometry(
        GeometryKind.from(j['kind']),
        _objList(j['points']).map(Point.fromJson).toList(),
        j['reader'] == null ? null : EngineKind.from(j['reader']),
      );
}

/// The space beside one side of a QR Code, in modules of the symbol, 0 to 4.
class QuietSide {
  /// How far out it keeps the tone of the symbol's ground: equal to [seen]
  /// when nothing else stands there. Null when what stands there has neither
  /// of the symbol's two tones: a pale print or a shadow, not told apart.
  final double? clear;

  /// How far out it lies in the picture. Under 4, the picture ends before the
  /// quiet zone does, and what stands further is unknown.
  final double seen;
  const QuietSide(this.clear, this.seen);
  factory QuietSide.fromJson(Map<String, dynamic> j) => QuietSide(
    j['clear'] == null ? null : _double(j['clear']),
    _double(j['seen']),
  );
}

/// What the picture shows of one copy of a QR Code: a description, with no
/// grade and no limit.
class OccurrenceSurface {
  /// The symbol is light on a dark ground.
  final bool lightOnDark;

  /// The median reflectance of the darker of its two tones, 0 to 1: the linear
  /// light of the picture's grey, not what a verifier measures of a print.
  final double darkReflectance;

  /// The median reflectance of the lighter of its two tones, the same way.
  final double lightReflectance;

  /// The space beside each of its four sides: side i runs from the point i of
  /// the geometry to the next one, so the first is the top of an upright symbol
  /// and the others follow clockwise.
  final List<QuietSide> quietZone;
  const OccurrenceSurface(
    this.lightOnDark,
    this.darkReflectance,
    this.lightReflectance,
    this.quietZone,
  );
  factory OccurrenceSurface.fromJson(Map<String, dynamic> j) =>
      OccurrenceSurface(
        j['light_on_dark'] == true,
        _double(j['dark_reflectance']),
        _double(j['light_reflectance']),
        _objList(j['quiet_zone']).map(QuietSide.fromJson).toList(),
      );
}

/// One physical copy of a detection's content.
class Occurrence {
  final OccurrenceGeometry geometry;

  /// The red light its dark part sends back over the red light its light part
  /// does: 0 for black on white, near 1 when the two hold the same red, over 1
  /// when the dark part holds more. An estimate from the red channel of this
  /// picture, in linear light, not a measure of ink. Null when it was not
  /// measured: a picture without colour or with a transparent background, a
  /// [GeometryKind] that is neither quad nor segment, pixels that cannot be
  /// parted, or an older report.
  final double? redRatio;

  /// What the pixels of the picture say of this copy of a QR Code. Null for
  /// another symbology, a geometry that is no quad, a transparent picture, an
  /// outline on which the symbol's function patterns are not found, and an
  /// older report.
  final OccurrenceSurface? surface;
  const Occurrence(this.geometry, {this.redRatio, this.surface});
  factory Occurrence.fromJson(Map<String, dynamic> j) => Occurrence(
    OccurrenceGeometry.fromJson(_obj(j['geometry'])),
    redRatio: _doubleOrNull(j['red_ratio']),
    surface: j['surface'] == null
        ? null
        : OccurrenceSurface.fromJson(_obj(j['surface'])),
  );
}

// ─────────────────────────── Score ───────────────────────────

class AxisScore {
  final StressAxis axis;
  final int passed, total;

  /// Wire label of the first failed cell ("blur 2.5", "glare", "128px"…) —
  /// null when every cell passed.
  final String? failedAt;

  /// The bisected knee — absent when no refinement ran.
  final String? refinedFailedAt;
  const AxisScore(
    this.axis,
    this.passed,
    this.total,
    this.failedAt,
    this.refinedFailedAt,
  );
  factory AxisScore.fromJson(Map<String, dynamic> j) => AxisScore(
    StressAxis.from(j['axis']),
    _int(j['passed']) ?? 0,
    _int(j['total']) ?? 0,
    j['failed_at'] as String?,
    j['refined_failed_at'] as String?,
  );
}

class StructuralReport {
  // 0.0-1.0 per corner — int truncation would collapse any partial
  // integrity (e.g. 0.96) to 0.
  final List<double> finderIntegrity; // [a, b, c]
  final bool quietZoneOk;
  const StructuralReport(this.finderIntegrity, this.quietZoneOk);
  factory StructuralReport.fromJson(Map<String, dynamic> j) => StructuralReport(
    (j['finder_integrity'] as List? ?? const []).map(_double).toList(),
    j['quiet_zone_ok'] == true,
  );
}

class UecReport {
  // 0.0-1.0 (1.0 = pristine) — int truncation read every real margin as 0.
  final double margin;
  final LetterGrade grade;
  // Errors the worst RS block corrected, of its capacity (parity codewords);
  // for a detection whose engines include rescue, the errors-only count of
  // its stream: a distrust marker (typically margin 0), not errors corrected.
  final int worstBlockErrors, worstBlockCapacity;
  const UecReport(
    this.margin,
    this.grade,
    this.worstBlockErrors,
    this.worstBlockCapacity,
  );
  factory UecReport.fromJson(Map<String, dynamic> j) => UecReport(
    _double(j['margin']),
    LetterGrade.from(j['grade']),
    _int(j['worst_block_errors']) ?? 0,
    _int(j['worst_block_capacity']) ?? 0,
  );
}

class IsoParameter {
  final double value;
  final LetterGrade grade;
  const IsoParameter(this.value, this.grade);
  factory IsoParameter.fromJson(Map<String, dynamic> j) =>
      IsoParameter(_double(j['value']), LetterGrade.from(j['grade']));
}

class Iso15415Report {
  final IsoParameter symbolContrast;
  final IsoParameter modulation;
  final IsoParameter axialNonuniformity;
  final IsoParameter fixedPatternDamage;

  /// The synthetic UEC margin in ISO bands — null without a measured margin,
  /// or withheld when the `uec` check is skipped (its grade still counts in
  /// [overall]).
  final IsoParameter? unusedErrorCorrection;

  /// The ISO rule: the lowest MEASURED parameter — a withheld one counts
  /// too, so a skipped check never moves it.
  final LetterGrade overall;
  const Iso15415Report(
    this.symbolContrast,
    this.modulation,
    this.axialNonuniformity,
    this.fixedPatternDamage,
    this.unusedErrorCorrection,
    this.overall,
  );

  factory Iso15415Report.fromJson(Map<String, dynamic> j) => Iso15415Report(
    IsoParameter.fromJson(_obj(j['symbol_contrast'])),
    IsoParameter.fromJson(_obj(j['modulation'])),
    IsoParameter.fromJson(_obj(j['axial_nonuniformity'])),
    IsoParameter.fromJson(_obj(j['fixed_pattern_damage'])),
    j['unused_error_correction'] == null
        ? null
        : IsoParameter.fromJson(_obj(j['unused_error_correction'])),
    LetterGrade.from(j['overall']),
  );
}

class Score {
  final int value;
  final Grade grade;

  /// Σ contract weights of the axes that ran (100 = the full contract).
  /// 0 when parsing pre-0.9 reports (the key is absent there).
  final int weightsRun;
  final List<AxisScore> axes;
  final StructuralReport? structural;

  /// The synthetic UEC margin of the verified orientation's stream — null
  /// when no stream error-corrects errors-only, or when the `uec` check is
  /// skipped (the measured margin still caps [value]).
  final UecReport? uec;
  final Iso15415Report? iso15415;
  const Score(
    this.value,
    this.grade,
    this.weightsRun,
    this.axes,
    this.structural,
    this.uec,
    this.iso15415,
  );

  factory Score.fromJson(Map<String, dynamic> j) => Score(
    _int(j['value']) ?? 0,
    Grade.from(j['grade']),
    _int(j['weights_run']) ?? 0,
    _objList(j['axes']).map(AxisScore.fromJson).toList(),
    j['structural'] == null
        ? null
        : StructuralReport.fromJson(_obj(j['structural'])),
    j['uec'] == null ? null : UecReport.fromJson(_obj(j['uec'])),
    j['iso15415'] == null ? null : Iso15415Report.fromJson(_obj(j['iso15415'])),
  );
}

// ─────────────────────────── alpha handling ───────────────────────────

/// The requested alpha-background handling (config echo).
enum AlphaMode {
  auto,
  white,
  black,
  custom,
  unknown;

  static AlphaMode from(Object? v) => switch (v) {
    'auto' => auto,
    'white' => white,
    'black' => black,
    'custom' => custom,
    _ => unknown,
  };
}

/// Placement verdict spelled by the envelope's decoded bands.
enum AlphaPlacement {
  any,
  lightOnly,
  darkOnly,
  mixed,
  none,
  unknown;

  static AlphaPlacement from(Object? v) => switch (v) {
    'any' => any,
    'light_only' => lightOnly,
    'dark_only' => darkOnly,
    'mixed' => mixed,
    'none' => none,
    _ => unknown,
  };
}

/// One neutral-background decode probe of the placement envelope.
class AlphaProbe {
  /// Neutral background luma composited under the content (0-255).
  final int backgroundLuma;

  /// One of the composite's reads denotes the same content as the primary.
  final bool decoded;
  const AlphaProbe(this.backgroundLuma, this.decoded);
  factory AlphaProbe.fromJson(Map<String, dynamic> j) =>
      AlphaProbe(_int(j['background_luma']) ?? 0, j['decoded'] == true);
}

/// One HOST-requested palette probe (`alpha_palette` config).
class AlphaPaletteProbe {
  /// The requested color — `"white"` · `"black"` · `"#rrggbb"`.
  final String background;
  final int backgroundLuma;
  final bool decoded;
  const AlphaPaletteProbe(this.background, this.backgroundLuma, this.decoded);
  factory AlphaPaletteProbe.fromJson(Map<String, dynamic> j) =>
      AlphaPaletteProbe(
        _str(j['background']),
        _int(j['background_luma']) ?? 0,
        j['decoded'] == true,
      );
}

/// The placement envelope — over which backgrounds the transparent design
/// keeps decoding. Every reported endpoint is a TESTED background.
class AlphaEnvelope {
  final List<AlphaProbe> probes;

  /// Contiguous decoded bands `[lo, hi]`.
  final List<List<int>> safeLuma;
  final AlphaPlacement placement;

  /// HOST palette verdicts, request order — empty when none requested.
  final List<AlphaPaletteProbe> palette;
  const AlphaEnvelope(this.probes, this.safeLuma, this.placement, this.palette);
  factory AlphaEnvelope.fromJson(Map<String, dynamic> j) => AlphaEnvelope(
    _objList(j['probes']).map(AlphaProbe.fromJson).toList(),
    [
      for (final band
          in (j['safe_luma'] is List ? j['safe_luma'] as List : const []))
        [for (final v in (band is List ? band : const [])) _int(v) ?? 0],
    ],
    AlphaPlacement.from(j['placement']),
    _objList(j['palette']).map(AlphaPaletteProbe.fromJson).toList(),
  );
}

/// How transparency was handled — absent for opaque inputs and under
/// `alphaBackground: "none"` (the report then carries no block at all).
class AlphaReport {
  /// Fraction of pixels with alpha < 255, rounded to 3 decimals.
  final double coverage;

  /// Alpha-weighted mean BT.601 luma of the visible content.
  final int contentLuma;
  final AlphaMode mode;

  /// `"white"` · `"black"` · `"#rrggbb"`.
  final String background;

  /// The opposite background rescued a zero-detection scan (auto only).
  final bool fallbackUsed;

  /// Full profile only; null when skipped, cut by the budget
  /// (`trace.budgetExhausted == true`), or when no probe class reads the
  /// design.
  final AlphaEnvelope? envelope;
  const AlphaReport(
    this.coverage,
    this.contentLuma,
    this.mode,
    this.background,
    this.fallbackUsed,
    this.envelope,
  );
  factory AlphaReport.fromJson(Map<String, dynamic> j) => AlphaReport(
    _double(j['coverage']),
    _int(j['content_luma']) ?? 0,
    AlphaMode.from(j['mode']),
    _str(j['background']),
    j['fallback_used'] == true,
    j['envelope'] == null ? null : AlphaEnvelope.fromJson(_obj(j['envelope'])),
  );
}

// ─────────────────────────── retail transmission ───────────────────────────

/// A GS1 retail scanning mode (spec/02 § Retail transmit mode). A report's
/// [RetailReport.mode] is never [off]; a later mode reads as [unknown].
enum RetailMode {
  off,
  mode1,
  mode2,
  mode3,
  unknown;

  static RetailMode from(Object? v) => switch (v) {
    'off' => off,
    'mode1' => mode1,
    'mode2' => mode2,
    'mode3' => mode3,
    _ => unknown,
  };
}

/// Where a Restricted Circulation Number is valid (GS1 General
/// Specifications 1.2.2.2.1): one geographic region, under rules its GS1
/// Member Organisation sets (GS1 Prefixes 02 and 20 to 29), or one company,
/// for its own use (GS1 Prefixes 04 and 0000000, GS1-8 Prefixes 000 to 099
/// and 200 to 299, and the UPC-E numbers 2.1.11.3 keeps for it). [unknown]: a value newer than this mirror.
enum RestrictedCirculation {
  region,
  company,
  unknown;

  static RestrictedCirculation from(Object? v) => switch (v) {
    'region' => region,
    'company' => company,
    _ => unknown,
  };
}

/// How [RetailPack.data] is written: plain digits, or a GS1 element string
/// (each AI then its value, and a GS, U+001D, after a value of no predefined
/// length that another element follows). A later syntax reads as [unknown].
enum TransmitSyntax {
  plain,
  elementString,
  unknown;

  static TransmitSyntax from(Object? v) => switch (v) {
    'plain' => plain,
    'element_string' => elementString,
    _ => unknown,
  };
}

/// One item of the image: the GS1 symbols without a data issue that carry
/// one GTIN, and what a point-of-sale host receives for them (spec/01
/// § Retail).
class RetailPack {
  /// The GTIN-14 every member carries.
  final String gtin;

  /// The GTIN at the length of the first EAN/UPC member (13, 12 or 8
  /// digits); null when no member is an EAN/UPC symbol.
  final String? gtinNative;

  /// Indexes in [ScanReport.detections] of the symbols that carry the GTIN,
  /// ascending.
  final List<int> members;

  /// The member whose data is transmitted; in mode 3, the one set of data
  /// the host keeps for the item.
  final int source;
  final TransmitSyntax syntax;

  /// What the host receives for the item, without symbology identifier.
  final String data;

  /// Mode 3 only: the item's 8-digit label identification, its 1-based rank
  /// in the block zero-filled (`00000001`); a rank within one report, not an
  /// identifier across images. Null in modes 1 and 2 (the wire omits it).
  final String? label;

  /// Mode 3 only: what is transmitted of each member, in member order, each
  /// after [label]; empty in modes 1 and 2 (the wire omits the key).
  final List<RetailTransmission> transmissions;

  /// Each AI other than (01) that two members state with different values;
  /// empty when there is none (the wire omits the key).
  final List<String> conflicts;
  const RetailPack(
    this.gtin,
    this.gtinNative,
    this.members,
    this.source,
    this.syntax,
    this.data,
    this.conflicts, {
    this.label,
    this.transmissions = const [],
  });
  factory RetailPack.fromJson(Map<String, dynamic> j) {
    final gtinNative = j['gtin_native'];
    final members = j['members'];
    final label = j['label'];
    return RetailPack(
      _str(j['gtin']),
      gtinNative is String ? gtinNative : null,
      [for (final v in (members is List ? members : const [])) _int(v) ?? 0],
      _int(j['source']) ?? 0,
      TransmitSyntax.from(j['syntax']),
      _str(j['data']),
      _strList(j['conflicts']),
      label: label is String ? label : null,
      transmissions: _objList(
        j['transmissions'],
      ).map(RetailTransmission.fromJson).toList(),
    );
  }
}

/// One symbol a scanner in mode 3 transmits, after its item's label
/// identification (spec/01 § Retail).
class RetailTransmission {
  /// The member transmitted, by index in [ScanReport.detections].
  final int source;
  final TransmitSyntax syntax;

  /// What the host receives for the symbol, as mode 2 writes a source.
  final String data;
  const RetailTransmission(this.source, this.syntax, this.data);
  factory RetailTransmission.fromJson(Map<String, dynamic> j) =>
      RetailTransmission(
        _int(j['source']) ?? 0,
        TransmitSyntax.from(j['syntax']),
        _str(j['data']),
      );
}

/// An EAN/UPC symbol whose digits are a Restricted Circulation Number, set
/// aside from the packs: an RCN is no GTIN (GS1 General Specifications
/// 1.2.2.2.1), so no pack takes it and it never sets
/// [RetailReport.gtinConflict].
class RetailRestricted {
  /// The symbol, by index in [ScanReport.detections].
  final int source;

  /// The scope the number is valid in.
  final RestrictedCirculation scope;

  /// The digits the host receives, at the length of the symbol (13, 12 or 8).
  final String data;

  /// Mode 3 only: its label identification, after the packs'; null in modes
  /// 1 and 2 (the wire omits it).
  final String? label;
  const RetailRestricted(this.source, this.scope, this.data, {this.label});
  factory RetailRestricted.fromJson(Map<String, dynamic> j) {
    final label = j['label'];
    return RetailRestricted(
      _int(j['source']) ?? 0,
      RestrictedCirculation.from(j['scope']),
      _str(j['data']),
      label: label is String ? label : null,
    );
  }
}

/// What a point-of-sale scanner in a GS1 retail mode transmits for the image:
/// its GS1 symbols without a data issue, one pack per GTIN-14, and its EAN/UPC
/// symbols of a Restricted Circulation Number set aside. Null unless the scan's
/// retail mode is mode1, mode2 or mode3 (the wire omits the key).
class RetailReport {
  final RetailMode mode;

  /// More than one GTIN in the image: several items, or one item whose
  /// symbols disagree. A still image cannot tell which. A Restricted
  /// Circulation Number never counts.
  final bool gtinConflict;

  /// One pack per GTIN-14, in the order of their first member.
  final List<RetailPack> packs;

  /// The EAN/UPC symbols of a Restricted Circulation Number, in detection
  /// order; empty when there is none (the wire omits the key).
  final List<RetailRestricted> restrictedCirculation;
  const RetailReport(
    this.mode,
    this.gtinConflict,
    this.packs, {
    this.restrictedCirculation = const [],
  });
  factory RetailReport.fromJson(Map<String, dynamic> j) => RetailReport(
    RetailMode.from(j['mode']),
    j['gtin_conflict'] == true,
    _objList(j['packs']).map(RetailPack.fromJson).toList(),
    restrictedCirculation: _objList(
      j['restricted_circulation'],
    ).map(RetailRestricted.fromJson).toList(),
  );
}

// ─────────────────────────── Hint (tagged union) ───────────────────────────

/// A machine-actionable improvement hint. Unknown hints decode to [HintUnknown].
sealed class Hint {
  String get hint;

  factory Hint.fromJson(Map<String, dynamic> j) {
    final h = _str(j['hint']);
    return switch (h) {
      'raise_error_correction' => HintRaiseErrorCorrection(
        EcLevel.from(j['current']),
      ),
      'increase_contrast' => const HintIncreaseContrast(),
      'enlarge_modules' => const HintEnlargeModules(),
      'fix_finder_pattern' => HintFixFinderPattern(_int(j['corner']) ?? 0),
      'restore_quiet_zone' => const HintRestoreQuietZone(),
      'reduce_art_texture' => const HintReduceArtTexture(),
      'low_correction_margin' => HintLowCorrectionMargin(
        errors: _int(j['errors']) ?? 0,
        capacity: _int(j['capacity']) ?? 0,
      ),
      'alpha_background_dependent' => HintAlphaBackgroundDependent(
        AlphaPlacement.from(j['placement']),
      ),
      'add_background_plate' => HintAddBackgroundPlate(_str(j['color'])),
      _ => HintUnknown(h, j),
    };
  }
}

class HintRaiseErrorCorrection implements Hint {
  @override
  String get hint => 'raise_error_correction';
  final EcLevel current;
  const HintRaiseErrorCorrection(this.current);
}

class HintIncreaseContrast implements Hint {
  @override
  String get hint => 'increase_contrast';
  const HintIncreaseContrast();
}

class HintEnlargeModules implements Hint {
  @override
  String get hint => 'enlarge_modules';
  const HintEnlargeModules();
}

class HintFixFinderPattern implements Hint {
  @override
  String get hint => 'fix_finder_pattern';
  final int corner;
  const HintFixFinderPattern(this.corner);
}

class HintRestoreQuietZone implements Hint {
  @override
  String get hint => 'restore_quiet_zone';
  const HintRestoreQuietZone();
}

class HintReduceArtTexture implements Hint {
  @override
  String get hint => 'reduce_art_texture';
  const HintReduceArtTexture();
}

class HintLowCorrectionMargin implements Hint {
  @override
  String get hint => 'low_correction_margin';
  final int errors, capacity;
  const HintLowCorrectionMargin({required this.errors, required this.capacity});
}

class HintAlphaBackgroundDependent implements Hint {
  @override
  String get hint => 'alpha_background_dependent';
  final AlphaPlacement placement;
  const HintAlphaBackgroundDependent(this.placement);
}

class HintAddBackgroundPlate implements Hint {
  @override
  String get hint => 'add_background_plate';

  /// `'white'` or `'black'`: a background the design was read over.
  final String color;
  const HintAddBackgroundPlate(this.color);
}

class HintUnknown implements Hint {
  @override
  final String hint;
  final Map<String, dynamic> raw;
  const HintUnknown(this.hint, this.raw);
}

// ─────────────────────────── trace + versions ───────────────────────────

class StageTrace {
  final String stage;
  final int transformsTried, detectionsFound;
  final double ms;
  const StageTrace(
    this.stage,
    this.transformsTried,
    this.ms,
    this.detectionsFound,
  );
  factory StageTrace.fromJson(Map<String, dynamic> j) => StageTrace(
    _str(j['stage']),
    _int(j['transforms_tried']) ?? 0,
    _double(j['ms']),
    _int(j['detections_found']) ?? 0,
  );
}

class PipelineTrace {
  final List<StageTrace> stages;
  final int enginePanics;

  /// Wall-clock milliseconds of the ladder walk(s) and of the looks at
  /// images that a scan may take last.
  final double totalMs;

  /// true: partial (the budget cut planned work); false: final; null: a
  /// report older than score_contract 5 (unknown, never false).
  final bool? budgetExhausted;

  /// The capacities the scan reached. `occurrences` alone can also be true
  /// for want of time: a QR Code shows that was not read. Null: a report
  /// older than pipeline 5 (unknown, never false).
  final Saturation? saturation;

  /// The symbologies the scan was restricted to, in the engine's order;
  /// null: every symbology was read (an unrestricted scan, or a report
  /// older than the option).
  final List<Symbology>? formats;
  const PipelineTrace(
    this.stages,
    this.enginePanics,
    this.totalMs, [
    this.budgetExhausted,
    this.saturation,
    this.formats,
  ]);
  factory PipelineTrace.fromJson(Map<String, dynamic> j) => PipelineTrace(
    _objList(j['stages']).map(StageTrace.fromJson).toList(),
    _int(j['engine_panics']) ?? 0,
    _double(j['total_ms']),
    j['budget_exhausted'] as bool?,
    j['saturation'] is Map ? Saturation.fromJson(_obj(j['saturation'])) : null,
    j['formats'] is List
        ? (j['formats'] as List).map(Symbology.from).toList()
        : null,
  );
}

/// A true flag: what that capacity left out is unknown, not absent.
class Saturation {
  /// Distinct reads past a walk's 64 were counted, not reconciled, or the
  /// refusal records failed closed.
  final bool reads;

  /// Contents past the 16 published detections were left out.
  final bool detections;

  /// Some detection's occurrences are incomplete, or a QR Code shows that is not one of those read.
  final bool occurrences;
  const Saturation(this.reads, this.detections, this.occurrences);
  factory Saturation.fromJson(Map<String, dynamic> j) => Saturation(
    j['reads'] == true,
    j['detections'] == true,
    j['occurrences'] == true,
  );
}

class Versions {
  final String scanner;
  final int pipeline, scoreContract;
  const Versions(this.scanner, this.pipeline, this.scoreContract);
  factory Versions.fromJson(Map<String, dynamic> j) => Versions(
    _str(j['scanner']),
    _int(j['pipeline']) ?? 0,
    _int(j['score_contract']) ?? 0,
  );
}

// ─────────────────────────── ScanReport ───────────────────────────

class ScanReport {
  /// Empty = no QR found (a valid outcome, not an error) — final only when
  /// `trace.budgetExhausted == false`.
  final List<Detection> detections;

  /// The judgment of `detections[0]`; null when no judgment was published: no
  /// detection · a configuration that computes no score (the `frame`
  /// profile, every axis skipped) · a judgment the budget interrupted
  /// (`trace.budgetExhausted == true`: not judged, retry with a larger or no
  /// budget) · a contained fault. Never partial; never read null as 0.
  final Score? score;
  final List<Hint> hints;

  /// null for opaque inputs (the wire omits the key entirely) and under
  /// `alphaBackground: "none"`.
  final AlphaReport? alpha;
  final PipelineTrace trace;
  final Versions versions;

  /// The original decoded JSON map — escape hatch for any field this typed
  /// view does not yet model.
  final Map<String, dynamic> raw;

  /// null unless the scan's GS1 retail mode is mode1, mode2 or mode3 (the wire
  /// omits the key entirely).
  final RetailReport? retail;

  const ScanReport(
    this.detections,
    this.score,
    this.hints,
    this.alpha,
    this.trace,
    this.versions,
    this.raw, [
    this.retail,
  ]);

  factory ScanReport.fromJson(Map<String, dynamic> j) => ScanReport(
    _objList(j['detections']).map(Detection.fromJson).toList(),
    j['score'] == null ? null : Score.fromJson(_obj(j['score'])),
    _objList(j['hints']).map(Hint.fromJson).toList(),
    j['alpha'] == null ? null : AlphaReport.fromJson(_obj(j['alpha'])),
    PipelineTrace.fromJson(_obj(j['trace'])),
    Versions.fromJson(_obj(j['versions'])),
    j,
    j['retail'] == null ? null : RetailReport.fromJson(_obj(j['retail'])),
  );

  /// Parse a raw JSON string (what the native bindings return).
  factory ScanReport.parse(String jsonString) =>
      ScanReport.fromJson(jsonDecode(jsonString) as Map<String, dynamic>);
}
