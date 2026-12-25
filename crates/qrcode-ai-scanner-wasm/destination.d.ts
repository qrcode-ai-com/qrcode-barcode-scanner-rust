// destination.d.ts · @qrcode-ai-com/qrcode-barcode-scanner-wasm/destination (0.11.0)
// Optional URL destination checks. No runtime imports; no network, DOM or timer work at
// import. Nothing is requested until resolve() runs with a transport the application supplied.
// Every URL a result reports is observation text: render it as text, never as a link,
// a navigation target or an open action.
import type { Detection, Payload } from './report-types.js';

// ---- Policy ---------------------------------------------------------------------------------

/** A sentence the built-in transports can put in `detail`. */
export interface DestinationDetailSentence {
  readonly text: string;
  /** True when the sentence may end with ' (CODE)', CODE matching ^[A-Z][A-Z0-9_]{1,63}$. */
  readonly code: boolean;
}

/**
 * The limits, tables and fixed sentences that every check applies. Read them to explain a refusal;
 * they cannot be changed.
 */
export declare const DESTINATION_POLICY: {
  /** Date the address, name, port and baseline tables were last checked against their sources. */
  readonly snapshot: '2026-11-02';
  /** Longest encodedUrl or requestUrl accepted, in UTF-16 code units. */
  readonly maxUrlLength: 16384;
  /** Highest accepted `maxHops`: redirects followed by one check. */
  readonly maxHopsLimit: 20;
  /** Highest accepted `timeoutMs`. */
  readonly maxTimeoutMs: 60000;
  readonly defaultMaxHops: 10;
  readonly defaultTimeoutMs: 10000;
  readonly redirectStatuses: readonly [301, 302, 303, 307, 308];
  /** WHATWG Fetch "bad port" list at the snapshot date (83 ports). */
  readonly badPorts: readonly number[];
  /** RFC 6052 §2.2 prefix lengths accepted in translationPrefixes. */
  readonly translationPrefixLengths: readonly [32, 40, 48, 56, 64, 96];
  /** Public-looking platform endpoints refused by default (range 'platform'). */
  readonly platformRanges: readonly ['168.63.129.16/32'];
  /** The only detail texts an endpoint response may carry; both ends turn any other into null. */
  readonly detailSentences: readonly DestinationDetailSentence[];
};

// ---- Platform shapes (structural: no DOM types or @types/node needed) ------------------------

/**
 * The part of an `AbortSignal` a check uses, so that no DOM or Node types are needed. Pass the
 * `signal` of an `AbortController`.
 */
export interface DestinationSignal {
  readonly aborted: boolean;
  readonly reason?: unknown;
  addEventListener(type: 'abort', listener: () => void, options?: { readonly once?: boolean }): void;
  removeEventListener(type: 'abort', listener: () => void): void;
}

/**
 * Each member is called unbound (this === undefined). A member that throws cannot strand a call
 * or an attempt. Before the transport is called (now, monotonic or setTimeout at the start), the
 * call ends unavailable/transport_error with detail 'Timers threw', requestSent false and the
 * error as cause. An end raised inside that member before it throws (a caller's abort, or the
 * verifier's cancel, forget, clear or destroy) stands instead: the verifier reports the error
 * once, and resolveDestination() keeps its canceled/aborted result. Any other failing read is
 * reported by the verifier, which falls back to Date.now() for settledAt and to 0 for durationMs;
 * resolveDestination() falls back to durationMs 0. When clearTimeout throws, that backstop stays
 * in your timers and does nothing when it fires.
 */
export interface DestinationTimers {
  /** Wall clock, epoch milliseconds. */
  now(): number;
  /** Monotonic milliseconds. */
  monotonic(): number;
  setTimeout(callback: () => void, ms: number): unknown;
  clearTimeout(handle: unknown): void;
}

/**
 * What a transport passes to your `fetch`: a `GET` to the destination, without credentials or
 * cache, or a `POST` to your endpoint.
 */
export interface DestinationFetchInit {
  readonly method: 'GET' | 'POST';
  readonly mode?: 'cors';
  readonly credentials: 'omit' | 'same-origin' | 'include';
  readonly cache: 'no-store';
  readonly redirect: 'follow' | 'error';
  readonly referrer?: '';
  readonly referrerPolicy?: 'no-referrer';
  readonly headers?: Readonly<Record<string, string>>;
  readonly body?: string;
  /** An AbortSignal. Typed any so DOM and Node fetch both assign to DestinationFetch. */
  readonly signal: any;
}

/** The part of a stream reader the endpoint transport uses to stop at its size limit. */
export interface DestinationBodyReader {
  read(): Promise<{ readonly done: boolean; readonly value?: Uint8Array }>;
  cancel(reason?: unknown): Promise<void>;
  releaseLock(): void;
}

/** The part of a response body a transport uses. The body of a destination is canceled unread. */
export interface DestinationResponseBody {
  cancel(reason?: unknown): Promise<void>;
  getReader(): DestinationBodyReader;
}

/**
 * The part of a `Response` a transport reads: a `fetch` you supply can return a plain object of
 * this shape.
 */
export interface DestinationFetchResponse {
  readonly type: string;
  readonly status: number;
  readonly url: string;
  readonly redirected: boolean;
  readonly headers: { get(name: string): string | null };
  readonly body: DestinationResponseBody | null;
}

/** Called unbound. Defaults to globalThis.fetch, read at each call. */
export type DestinationFetch = (
  input: string,
  init: DestinationFetchInit,
) => Promise<DestinationFetchResponse>;

// ---- Eligibility ----------------------------------------------------------------------------

/** Kind of payload the URL came from. */
export type DestinationSource = 'url' | 'gs1_digital_link' | 'me_card';

/**
 * Why a check is refused before anything is sent.
 *
 * - `no_url`: the payload holds no URL, or an empty one.
 * - `lossy_text`: the text is not a complete decoding.
 * - `not_http`: the value does not start with `http://` or `https://`.
 * - `control_or_space`: it holds a space, a control character or an invisible one.
 * - `invalid_url`: the URL parser refuses it.
 * - `credentials`: it holds a user name or a password.
 * - `too_long`: over 16384 UTF-16 code units.
 */
export type DestinationIneligibleReason =
  | 'no_url'
  | 'lossy_text'
  | 'not_http'
  | 'control_or_space'
  | 'invalid_url'
  | 'credentials'
  | 'too_long';

/** A URL that can be checked. Show `requestUrl` beside `encodedUrl` when they differ. */
export interface EligibleDestinationCandidate {
  readonly eligible: true;
  /** Payload field the URL came from; null for a raw string. */
  readonly source: DestinationSource | null;
  /** The exact decoded string: never trimmed, normalized or completed. */
  readonly encodedUrl: string;
  /** WHATWG serialization of encodedUrl without its fragment: what a check requests. */
  readonly requestUrl: string;
  readonly reason: null;
}

/** A content that cannot be checked. `resolve()` throws a TypeError for it. */
export interface IneligibleDestinationCandidate {
  readonly eligible: false;
  readonly source: DestinationSource | null;
  /** The exact string when a URL field or raw string existed; null for no_url and lossy_text. */
  readonly encodedUrl: string | null;
  readonly requestUrl: null;
  readonly reason: DestinationIneligibleReason;
}

/** The answer of `destinationCandidate()`. Test `eligible` before you offer a check. */
export type DestinationCandidate = EligibleDestinationCandidate | IneligibleDestinationCandidate;

/** Throws TypeError for anything that is not a Detection, a Payload or a string. */
export declare function destinationCandidate(input: Detection | Payload | string): DestinationCandidate;

// ---- Address and host policy ------------------------------------------------------------------

/**
 * Kind of block an address belongs to. A check contacts `public` only, and `translation` (NAT64)
 * when the IPv4 address inside it is public. `platform` is a cloud provider's internal endpoint on a
 * public-looking address; `denied` comes from your `deniedRanges`.
 */
export type DestinationAddressRange =
  | 'public'
  | 'unspecified'
  | 'loopback'
  | 'private'
  | 'shared'
  | 'link_local'
  | 'unique_local'
  | 'site_local'
  | 'multicast'
  | 'broadcast'
  | 'documentation'
  | 'benchmarking'
  | 'ipv4_mapped'
  | 'ipv4_compatible'
  | 'translation'
  | 'tunnel'
  | 'discard'
  | 'reserved'
  | 'platform'
  | 'denied';

/** Where an address stands, and whether a check may contact it. */
export interface DestinationAddressInfo {
  /** Dotted IPv4, or lowercase compressed IPv6 (RFC 5952) without brackets. */
  readonly address: string;
  readonly family: 4 | 6;
  readonly range: DestinationAddressRange;
  /** IPv4 carried by a mapped, compatible, translation or 6to4 address; null when malformed. */
  readonly embedded: DestinationAddressInfo | null;
  /** True only for 'public', or for 'translation' whose embedded IPv4 is allowed. */
  readonly allowed: boolean;
}

/** What your network adds to the built-in address tables. */
export interface DestinationAddressOptions {
  /** NAT64 prefixes, '<prefix>/<32|40|48|56|64|96>' (RFC 6052 §2.2), checked before the tables. */
  readonly translationPrefixes?: readonly string[];
  /** CIDRs refused before any allow decision, for the address and for its embedded IPv4. */
  readonly deniedRanges?: readonly string[];
}

/** null when the text is not canonical dotted IPv4 or a valid IPv6 literal (zones invalid). */
export declare function classifyAddress(
  address: string,
  options?: DestinationAddressOptions,
): DestinationAddressInfo | null;

/** Reserved name a host ends with. `single_label` is a host without a dot, such as `intranet`. */
export type DestinationSpecialUseName =
  | 'localhost'
  | 'local'
  | 'home.arpa'
  | 'internal'
  | 'invalid'
  | 'onion'
  | 'alt'
  | 'single_label';

/**
 * Whether the host of a URL is an address or a name, and whether a check may contact it. A name is
 * judged as text: the address behind it is not known yet.
 */
export type DestinationHostInfo =
  | {
      readonly kind: 'address';
      /** Host without brackets or trailing dots. */
      readonly host: string;
      readonly address: DestinationAddressInfo;
      readonly specialUse: null;
      readonly allowed: boolean;
    }
  | {
      readonly kind: 'name';
      readonly host: string;
      readonly address: null;
      readonly specialUse: DestinationSpecialUseName | null;
      readonly allowed: boolean;
    };

/**
 * Classifies a serialized URL host (URL.hostname) after removing every trailing dot.
 * null for an empty label, an invalid literal or a non-host; callers treat null as refused.
 * Never resolves names.
 */
export declare function classifyHost(
  hostname: string,
  options?: DestinationAddressOptions,
): DestinationHostInfo | null;

// ---- Results ----------------------------------------------------------------------------------

/**
 * State of one URL: `unverified`, never checked; `resolving`, a check waits or runs; `resolved`,
 * the final response was observed, whatever its status; `failed`, the destination could not be
 * reached or was refused; `canceled`; `unavailable`, no check could be made from here.
 */
export type DestinationState =
  | 'unverified'
  | 'resolving'
  | 'resolved'
  | 'failed'
  | 'canceled'
  | 'unavailable';

/**
 * Where a result comes from: `network`, a real request to what the URL names; `fixture`, a real
 * request to a local test server; `simulated`, prepared data and no request.
 */
export type DestinationProvenance = 'network' | 'fixture' | 'simulated';

/**
 * What makes the request: the browser (`fetch`), your server (`endpoint`), a Node process (`node`),
 * prepared data (`prepared`) or your own code (`custom`).
 */
export type DestinationTransportKind = 'fetch' | 'endpoint' | 'node' | 'prepared' | 'custom';

/**
 * Why a check failed.
 *
 * - `timeout`: no final response within the time given.
 * - `too_many_redirects`, `redirect_loop`, `invalid_location`: the chain of redirects is broken.
 * - `blocked_scheme`, `blocked_credentials`: a redirect left http(s), or held a password.
 * - `blocked_address`, `blocked_port`: an address that is not public, or a refused port.
 * - `left_fixture`: a local test left its own origin.
 * - `name_unusable`: the host has no usable public address. An endpoint answers this for every name
 *   failure, unless it sets `revealNameErrors`.
 * - `dns_error`, `connection_error`, `tls_error`: the step that failed.
 * - `invalid_response`: the server did not answer in valid HTTP.
 */
export type DestinationFailureReason =
  | 'timeout'
  | 'too_many_redirects'
  | 'redirect_loop'
  | 'invalid_location'
  | 'blocked_scheme'
  | 'blocked_credentials'
  | 'blocked_address'
  | 'blocked_port'
  | 'left_fixture'
  | 'name_unusable'
  | 'dns_error'
  | 'connection_error'
  | 'tls_error'
  | 'invalid_response';

/** Unavailable reasons a transport may return. */
export type DestinationTransportUnavailableReason =
  | 'transport_unsupported'
  | 'out_of_scope'
  | 'opaque_network_error'
  | 'opaque_response'
  | 'mixed_content'
  | 'endpoint_unreachable'
  | 'endpoint_http_error'
  | 'endpoint_invalid_response'
  | 'endpoint_timeout'
  | 'resolver_busy';

/** Produced by the shared guard in resolveDestination(), never by a transport. */
export type DestinationGuardUnavailableReason =
  | 'transport_error'
  | 'invalid_observation'
  | 'transport_unresponsive';

/** Produced by the verifier store only. */
export type DestinationVerifierUnavailableReason = 'no_transport' | 'queue_full';

/**
 * Every reason of the `unavailable` state. It says nothing of the destination: most sites do not
 * let a page read their response, so `opaque_network_error` is common in a browser.
 */
export type DestinationUnavailableReason =
  | DestinationTransportUnavailableReason
  | DestinationGuardUnavailableReason
  | DestinationVerifierUnavailableReason;

/** 'cleared' appears only in the promise of an attempt removed by forget/clear/destroy. */
export type DestinationCancelReason = 'canceled' | 'aborted' | 'cleared';

/** Every value `reason` can take. Translate these codes for your users. */
export type DestinationReason =
  | DestinationFailureReason
  | DestinationUnavailableReason
  | DestinationCancelReason;

/** One redirect response of the chain, in the order observed. */
export interface DestinationRedirectStep {
  /** URL requested at this hop: canonical http(s), no fragment. Observation text. */
  readonly url: string;
  readonly status: 301 | 302 | 303 | 307 | 308;
  /** Absolute http(s) Location, fragment removed; null if invalid, credentialed or not http(s). */
  readonly location: string | null;
  /** Protocol of a refused non-HTTP(S) Location, such as 'ftp:'; last step of blocked_scheme only. */
  readonly refusedScheme: string | null;
}

/** Who made the check. Show `label` with the result. */
export interface DestinationTransportInfo {
  readonly kind: DestinationTransportKind;
  /** Shown verbatim next to every result. */
  readonly label: string;
}

/** The two forms of the URL, on every snapshot. */
export interface DestinationSnapshotBase {
  /** The exact string the code carries. */
  readonly encodedUrl: string;
  /** What a check requests (WHATWG href without fragment). */
  readonly requestUrl: string;
}

/** A URL that was never checked, or whose result was forgotten. */
export interface DestinationUnverifiedSnapshot extends DestinationSnapshotBase {
  readonly state: 'unverified';
  readonly reason: null;
  readonly attemptId: null;
  readonly transport: null;
  readonly provenance: null;
  readonly requestSent: null;
  readonly finalUrl: null;
  readonly status: null;
  readonly redirected: null;
  readonly changed: null;
  readonly redirects: null;
  readonly hopCount: null;
  readonly startedAt: null;
  readonly settledAt: null;
  readonly durationMs: null;
  readonly detail: null;
}

/** A check that waits for its turn or runs. */
export interface DestinationResolvingSnapshot extends DestinationSnapshotBase {
  readonly state: 'resolving';
  readonly reason: null;
  readonly attemptId: number;
  readonly transport: DestinationTransportInfo;
  readonly provenance: DestinationProvenance;
  readonly requestSent: null;
  readonly finalUrl: null;
  readonly status: null;
  readonly redirected: null;
  readonly changed: null;
  readonly redirects: null;
  readonly hopCount: null;
  /** null while the attempt waits in the queue (nothing sent yet). */
  readonly startedAt: number | null;
  readonly settledAt: null;
  readonly durationMs: null;
  readonly detail: null;
}

/**
 * A check that observed a final response. It describes one chain of requests and never says that
 * the destination is safe.
 */
export interface DestinationResolvedSnapshot extends DestinationSnapshotBase {
  readonly state: 'resolved';
  readonly reason: null;
  readonly attemptId: number;
  readonly transport: DestinationTransportInfo;
  /** 'simulated' is prepared data: never present it as an observation. */
  readonly provenance: DestinationProvenance;
  /** false exactly with provenance 'simulated'. */
  readonly requestSent: boolean;
  /** Observation text: never a link or an open action. */
  readonly finalUrl: string;
  /** HTTP status of the final response, 404 or 500 included. */
  readonly status: number;
  /** null when the transport cannot tell. */
  readonly redirected: boolean | null;
  /** true when `finalUrl` differs from `requestUrl`. */
  readonly changed: boolean;
  /** null when the redirects are unknown: a browser hides them. */
  readonly redirects: readonly DestinationRedirectStep[] | null;
  /** Redirects followed: redirects.length, or null when the chain is unknown. */
  readonly hopCount: number | null;
  /** Wall clock, epoch milliseconds; `settledAt` too. */
  readonly startedAt: number;
  readonly settledAt: number;
  /** Milliseconds from the start, without the time spent waiting. */
  readonly durationMs: number;
  readonly detail: string | null;
}

/**
 * A check that ended without a final response. `redirects` holds the steps observed before that.
 */
export interface DestinationFailedSnapshot extends DestinationSnapshotBase {
  readonly state: 'failed';
  readonly reason: DestinationFailureReason;
  readonly attemptId: number;
  readonly transport: DestinationTransportInfo;
  readonly provenance: DestinationProvenance;
  /** null when it is not known whether a request left. */
  readonly requestSent: boolean | null;
  readonly finalUrl: null;
  readonly status: null;
  readonly redirected: boolean | null;
  readonly changed: null;
  readonly redirects: readonly DestinationRedirectStep[] | null;
  /**
   * Redirects followed; null when the chain is unknown. redirects.length when the failure came
   * while fetching the last location (timeout, dns_error, connection_error, tls_error,
   * invalid_response); otherwise one less, at least 0, as the last step was not followed.
   */
  readonly hopCount: number | null;
  readonly startedAt: number;
  readonly settledAt: number;
  readonly durationMs: number;
  readonly detail: string | null;
}

/** A check stopped by `cancel()`, by a caller's signal, or because its entry was removed. */
export interface DestinationCanceledSnapshot extends DestinationSnapshotBase {
  readonly state: 'canceled';
  readonly reason: DestinationCancelReason;
  readonly attemptId: number;
  readonly transport: DestinationTransportInfo;
  readonly provenance: DestinationProvenance;
  /** false when it was still waiting, null when a request may have left. */
  readonly requestSent: false | null;
  readonly finalUrl: null;
  readonly status: null;
  readonly redirected: null;
  readonly changed: null;
  readonly redirects: null;
  readonly hopCount: null;
  readonly startedAt: number | null;
  readonly settledAt: number;
  readonly durationMs: number | null;
  readonly detail: null;
}

/** A check that could not be made, or whose answer could not be read. */
export interface DestinationUnavailableSnapshot extends DestinationSnapshotBase {
  readonly state: 'unavailable';
  readonly reason: DestinationUnavailableReason;
  readonly attemptId: number;
  /** null only for no_transport. */
  readonly transport: DestinationTransportInfo | null;
  readonly provenance: DestinationProvenance | null;
  readonly requestSent: boolean | null;
  readonly finalUrl: null;
  readonly status: null;
  readonly redirected: null;
  readonly changed: null;
  readonly redirects: null;
  readonly hopCount: null;
  readonly startedAt: number | null;
  readonly settledAt: number;
  readonly durationMs: number | null;
  readonly detail: string | null;
}

/** Frozen; every variant has the same 18 keys at runtime. */
export type DestinationSnapshot =
  | DestinationUnverifiedSnapshot
  | DestinationResolvingSnapshot
  | DestinationResolvedSnapshot
  | DestinationFailedSnapshot
  | DestinationCanceledSnapshot
  | DestinationUnavailableSnapshot;

// ---- Transport contract -----------------------------------------------------------------------

/** The URL and the limits a transport receives for one check. */
export interface DestinationRequest {
  /** Canonical request URL (an eligible candidate's requestUrl). */
  readonly url: string;
  /** Redirects the transport may follow, integer 0..20. */
  readonly maxHops: number;
  /** The transport settles within this budget, integer 1..60000 ms. */
  readonly timeoutMs: number;
  /** Aborted on cancel, caller abort or backstop; any later result is ignored. */
  readonly signal: DestinationSignal;
}

/**
 * What a transport returns: what it saw, without times. A missing or unknown key, or a chain of
 * redirects that does not hold together, becomes `invalid_observation`.
 */
export type DestinationObservation =
  | {
      readonly outcome: 'resolved';
      readonly finalUrl: string;
      readonly status: number;
      readonly redirects: readonly DestinationRedirectStep[] | null;
      readonly redirected: boolean | null;
      readonly requestSent: boolean;
      readonly provenance?: DestinationProvenance;
      readonly detail?: string | null;
    }
  | {
      readonly outcome: 'failed';
      readonly reason: DestinationFailureReason;
      readonly redirects: readonly DestinationRedirectStep[] | null;
      readonly redirected?: boolean | null;
      readonly requestSent: boolean | null;
      readonly provenance?: DestinationProvenance;
      readonly detail?: string | null;
    }
  | {
      readonly outcome: 'unavailable';
      readonly reason: DestinationTransportUnavailableReason;
      readonly requestSent: boolean | null;
      readonly provenance?: DestinationProvenance;
      readonly detail?: string | null;
    };

/** What makes the requests. Use a built-in one, or write your own with `kind: 'custom'`. */
export interface DestinationTransport {
  /** Informational; UIs must not infer trust from it. */
  readonly kind: DestinationTransportKind;
  /** 1..80 code points; shown with every result. */
  readonly label: string;
  /** Ceiling: a higher observed provenance is rejected (invalid_observation); a lower one is kept. */
  readonly provenance: DestinationProvenance;
  /** Must settle within request.timeoutMs and honor request.signal. Called as a method. */
  resolve(request: DestinationRequest): Promise<DestinationObservation>;
}

// ---- One-shot, validated, backstopped call ----------------------------------------------------

/** One call of `resolveDestination()`. `url` is the `requestUrl` of an eligible candidate. */
export interface DestinationResolveRequest {
  readonly url: string;
  /** Default 10, 0..20. */
  readonly maxHops?: number;
  /** Default 10000, 1..60000. The backstop fires at timeoutMs + 1000 (transport_unresponsive). */
  readonly timeoutMs?: number;
  readonly signal?: DestinationSignal;
}

/** Clocks of the call, for tests. Default: the platform's. */
export interface ResolveDestinationOptions {
  readonly timers?: DestinationTimers;
}

/** Fields of every answer of `resolveDestination()`. */
export interface DestinationResolutionBase {
  readonly url: string;
  readonly transport: DestinationTransportInfo;
  readonly provenance: DestinationProvenance;
  /** Monotonic duration of the call, integer milliseconds. */
  readonly durationMs: number;
}

/** The final response observed. Fields as in `DestinationResolvedSnapshot`. */
export interface DestinationResolvedResolution extends DestinationResolutionBase {
  readonly outcome: 'resolved';
  readonly reason: null;
  readonly requestSent: boolean;
  readonly finalUrl: string;
  readonly status: number;
  readonly redirected: boolean | null;
  readonly changed: boolean;
  readonly redirects: readonly DestinationRedirectStep[] | null;
  readonly hopCount: number | null;
  readonly detail: string | null;
}

/** No final response. Fields as in `DestinationFailedSnapshot`. */
export interface DestinationFailedResolution extends DestinationResolutionBase {
  readonly outcome: 'failed';
  readonly reason: DestinationFailureReason;
  readonly requestSent: boolean | null;
  readonly finalUrl: null;
  readonly status: null;
  readonly redirected: boolean | null;
  readonly changed: null;
  readonly redirects: readonly DestinationRedirectStep[] | null;
  readonly hopCount: number | null;
  readonly detail: string | null;
}

/** No check could be made, or its answer could not be read. */
export interface DestinationUnavailableResolution extends DestinationResolutionBase {
  readonly outcome: 'unavailable';
  readonly reason: DestinationTransportUnavailableReason | DestinationGuardUnavailableReason;
  readonly requestSent: boolean | null;
  readonly finalUrl: null;
  readonly status: null;
  readonly redirected: null;
  readonly changed: null;
  readonly redirects: null;
  readonly hopCount: null;
  readonly detail: string | null;
  /**
   * transport_error only, never serialized: what the transport threw or rejected with (detail
   * 'Transport threw'), or what the timers threw before it was called (detail 'Timers threw').
   */
  readonly cause?: unknown;
}

/** The caller's signal stopped the call. */
export interface DestinationCanceledResolution extends DestinationResolutionBase {
  readonly outcome: 'canceled';
  readonly reason: 'aborted';
  readonly requestSent: false | null;
  readonly finalUrl: null;
  readonly status: null;
  readonly redirected: null;
  readonly changed: null;
  readonly redirects: null;
  readonly hopCount: null;
  readonly detail: null;
}

/** Answer of `resolveDestination()`. Test `outcome` first. */
export type DestinationResolution =
  | DestinationResolvedResolution
  | DestinationFailedResolution
  | DestinationUnavailableResolution
  | DestinationCanceledResolution;

/**
 * Never rejects. Throws TypeError or RangeError for invalid arguments, before anything starts.
 * A request.signal that is not an AbortSignal, or that throws when it is read or given the
 * abort listener, is refused with TypeError (its cause is what the signal threw). The listener is
 * in place before any injected code runs, so an abort raised inside timers or transport.resolve()
 * settles the call canceled/aborted at once; no listener stays on the signal after the call.
 */
export declare function resolveDestination(
  transport: DestinationTransport,
  request: DestinationResolveRequest,
  options?: ResolveDestinationOptions,
): Promise<DestinationResolution>;

// ---- Verifier store ---------------------------------------------------------------------------

/** A candidate, or the exact decoded string of a URL. */
export type DestinationTarget = string | DestinationCandidate;

/**
 * Settings of `createDestinationVerifier()`. Only `transport` is required. A value out of its range
 * throws a RangeError.
 */
export interface DestinationVerifierOptions {
  /** Required key. null means no transport: resolve() settles unavailable/no_transport. */
  readonly transport: DestinationTransport | null;
  /** Budget handed to the transport per attempt. Default 10000, 1..60000. */
  readonly timeoutMs?: number;
  /** Default 10, 0..20. */
  readonly maxHops?: number;
  /** Attempts running at once. Default 2, 1..8. */
  readonly maxConcurrent?: number;
  /**
   * Attempts waiting for a slot. Default 16, 0..256. Queued attempts start oldest first, and a
   * new attempt queues behind them even when a slot is free. resolve() settles
   * unavailable/queue_full once running and queued attempts reach maxConcurrent + maxQueued.
   */
  readonly maxQueued?: number;
  /** Stored entries. Default 64; greater than maxConcurrent + maxQueued, at most 1024. */
  readonly maxEntries?: number;
  readonly timers?: DestinationTimers;
  /**
   * Listener exceptions, transport errors and timers errors. Default globalThis.reportError,
   * else console.error, else nothing. Never rethrown.
   */
  readonly reportError?: (error: unknown) => void;
}

/** The caller's own way to stop one `verifier.resolve()`. */
export interface DestinationResolveOptions {
  /** Aborting it cancels the shared attempt with reason 'aborted'. */
  readonly signal?: DestinationSignal;
}

/**
 * What changed an entry: `attempt`, a check was asked for; `start`, a waiting one began; `settle`,
 * one ended; `cancel`, `forget`, `clear`, the call of that name; `evict`, `maxEntries` was reached.
 */
export type DestinationChangeCause =
  | 'attempt'
  | 'start'
  | 'settle'
  | 'cancel'
  | 'forget'
  | 'clear'
  | 'evict';

/** One change of the store, given to its listeners. */
export interface DestinationChange {
  readonly encodedUrl: string;
  readonly snapshot: DestinationSnapshot;
  readonly previous: DestinationSnapshot;
  readonly cause: DestinationChangeCause;
}

/**
 * Checks destinations on demand and keeps the last result of each URL. It sends nothing until
 * `resolve()` is called: call it only when the user asks, since a check is a real visit that a site
 * can count.
 */
export interface DestinationVerifier {
  readonly transport:
    | (DestinationTransportInfo & { readonly provenance: DestinationProvenance })
    | null;
  /** True when a transport is configured and the verifier is not destroyed. */
  readonly canResolve: boolean;
  /** Stable identity until the entry changes; null for an ineligible target. */
  get(target: DestinationTarget): DestinationSnapshot | null;
  /**
   * Starts or joins the attempt, as one change: an evict event it causes is delivered once the
   * new entry is in place. Never rejects. Throws TypeError for an ineligible target, from the
   * start of destroy() on, and for an options.signal that is not an AbortSignal or that throws
   * when it is read or given the abort listener (its cause is what the signal threw); nothing
   * changes then. The promise gets the attempt's own snapshot, which is stored unless a later
   * change to the entry superseded it (see subscribe()).
   */
  resolve(target: DestinationTarget, options?: DestinationResolveOptions): Promise<DestinationSnapshot>;
  /** Cancels a queued or running attempt; false when nothing was resolving. */
  cancel(target: DestinationTarget): boolean;
  /** Back to unverified; an in-flight promise resolves canceled/cleared. */
  forget(target: DestinationTarget): void;
  /**
   * forget() for every entry, as one change: every clear event is delivered before any change
   * that listeners or injected code cause meanwhile. The verifier stays usable.
   */
  clear(): void;
  /**
   * Synchronous, ordered; returns an idempotent unsubscribe. Timers, signals, the transport and
   * reportError may call back into the verifier while it writes. A change they cause before a
   * write is stored supersedes that write: its snapshot is then neither stored nor delivered (its
   * promise still gets it). Once delivery ends, get() agrees with the last change delivered for
   * its URL.
   */
  subscribe(listener: (change: DestinationChange) => void): () => void;
  /** clear(), then drop listeners; afterwards every method except destroy() throws TypeError. */
  destroy(): void;
}

/**
 * Creates a store of checks; nothing is sent.
 *
 * ```ts
 * const transport = createEndpointTransport({ endpoint: '/api/destination', label: 'App server' });
 * const verifier = createDestinationVerifier({ transport });
 * const candidate = destinationCandidate(detection);
 * if (candidate.eligible) console.log((await verifier.resolve(candidate)).state);
 * ```
 */
export declare function createDestinationVerifier(
  options: DestinationVerifierOptions,
): DestinationVerifier;

// ---- Selection binder -------------------------------------------------------------------------

/** The selected code's URL and its result, to render as one row. */
export interface DestinationSelectionView {
  readonly candidate: DestinationCandidate;
  /** null exactly when candidate.eligible is false. */
  readonly snapshot: DestinationSnapshot | null;
}

/** What to do when the selection moves or its result changes. */
export interface DestinationSelectionOptions {
  /** Called after the view changes: a new selection or a change of the selected entry. */
  readonly onChange?: (view: DestinationSelectionView | null) => void;
  /** Cancel the previous entry's attempt when the selection moves. Default false. */
  readonly cancelOnDeselect?: boolean;
}

/** Binds one verifier for its whole life; to change verifier, destroy it and create another. */
export interface DestinationSelection {
  readonly view: DestinationSelectionView | null;
  /** The new view is built first: when verifier.get() throws, nothing changes and it rethrows. */
  select(input: Detection | Payload | string | null): DestinationSelectionView | null;
  destroy(): void;
}

/**
 * Follows one selected code in a verifier, so that a late result for another code never shows under
 * it. Call `select()` with each newly selected detection.
 */
export declare function createDestinationSelection(
  verifier: DestinationVerifier,
  options?: DestinationSelectionOptions,
): DestinationSelection;

// ---- Built-in transports ----------------------------------------------------------------------

/** Name, `fetch` and clocks, the same for both scopes of `createFetchTransport()`. */
export interface FetchTransportBaseOptions {
  /** Default 'This browser', or 'Local fixture (this browser)' in fixture scope. */
  readonly label?: string;
  /** Called unbound instead of globalThis.fetch. Never changes where the transport may run. */
  readonly fetch?: DestinationFetch;
  readonly timers?: DestinationTimers;
}

/** A transport that requests the real destination from the page. */
export interface NetworkFetchTransportOptions extends FetchTransportBaseOptions {
  /**
   * Real requests to whatever the URL names. Only hop 0 (the URL given) is checked before
   * sending, by port and by classifyHost(); later redirect hops are left to the browser.
   */
  readonly scope: 'network';
}

/** A transport for tests: it accepts the URLs of one local origin only. */
export interface FixtureFetchTransportOptions extends FetchTransportBaseOptions {
  readonly scope: 'fixture';
  /**
   * Origin whose host is the literal 127.0.0.1 or [::1]. Results outside it are refused, but
   * the browser may already have contacted them; intermediate hops are not observed.
   */
  readonly fixtureOrigin: string;
}

/**
 * Options of `createFetchTransport()`. `scope` is required: forgetting it throws, and sends
 * nothing.
 */
export type FetchTransportOptions = NetworkFetchTransportOptions | FixtureFetchTransportOptions;

/** Browsers and module workers only: unavailable/transport_unsupported on server runtimes. */
export declare function createFetchTransport(options: FetchTransportOptions): DestinationTransport;

/** Options of `createEndpointTransport()`. `endpoint` and `label` are required. */
export interface EndpointTransportOptions {
  /** '/path' on the page origin, or an absolute http(s) URL, of a createDestinationEndpoint(). */
  readonly endpoint: string;
  /** Required: names the resolver for users. */
  readonly label: string;
  /** Credentials for the endpoint request only. Default 'same-origin'. */
  readonly credentials?: 'omit' | 'same-origin' | 'include';
  /** Extra endpoint headers (for example CSRF); content-type and accept are fixed. */
  readonly headers?: Readonly<Record<string, string>>;
  /** Provenance ceiling. Default 'network'. */
  readonly provenance?: DestinationProvenance;
  /** Allow an absolute endpoint on another origin from a page or worker. Default false. */
  readonly crossOrigin?: boolean;
  readonly fetch?: DestinationFetch;
  readonly timers?: DestinationTimers;
}

/**
 * Asks your own server to make the check, which sees each redirect that a browser hides. The server
 * side is `createDestinationEndpoint()` of `/destination-node`. Create it in client code: a `/path`
 * needs the page's address and throws a TypeError on a server.
 */
export declare function createEndpointTransport(
  options: EndpointTransportOptions,
): DestinationTransport;

/** Result to show for one URL without a request. Fields as in `DestinationObservation`. */
export type PreparedDestinationResult =
  | {
      readonly outcome: 'resolved';
      readonly finalUrl: string;
      readonly status: number;
      readonly redirects: readonly DestinationRedirectStep[] | null;
      readonly redirected?: boolean | null;
      readonly detail?: string | null;
    }
  | {
      readonly outcome: 'failed';
      readonly reason: DestinationFailureReason;
      readonly redirects?: readonly DestinationRedirectStep[] | null;
      readonly detail?: string | null;
    }
  | {
      readonly outcome: 'unavailable';
      readonly reason: DestinationTransportUnavailableReason;
      readonly detail?: string | null;
    };

/** One URL and its prepared result. */
export interface PreparedDestinationEntry {
  /** Canonical request URL the entry answers. */
  readonly url: string;
  /** 'pending' never settles by itself: canceled, or failed/timeout at the request budget. */
  readonly result: PreparedDestinationResult | 'pending';
}

/** Name and simulated delay of a prepared transport. */
export interface PreparedTransportOptions {
  /** Default 'Prepared example'. */
  readonly label?: string;
  /** Simulated latency, 0..60000 ms. Default 0. */
  readonly delayMs?: number;
  readonly timers?: DestinationTimers;
}

/** kind 'prepared', provenance 'simulated', requestSent always false. */
export declare function createPreparedTransport(
  entries: Iterable<PreparedDestinationEntry>,
  options?: PreparedTransportOptions,
): DestinationTransport;

// ---- Endpoint wire v1 (types only) ------------------------------------------------------------

/** Body a page sends to your endpoint, as JSON. */
export interface DestinationWireRequest {
  readonly version: 1;
  readonly url: string;
  readonly maxHops: number;
  readonly timeoutMs: number;
}

/**
 * Body your endpoint answers with status 200, as JSON. The keys are exact: one more or one less
 * makes the page read `endpoint_invalid_response`.
 */
export interface DestinationWireResponse {
  readonly version: 1;
  readonly url: string;
  readonly outcome: 'resolved' | 'failed' | 'unavailable';
  readonly reason: DestinationFailureReason | 'out_of_scope' | 'resolver_busy' | null;
  readonly finalUrl: string | null;
  readonly status: number | null;
  readonly redirected: boolean | null;
  readonly redirects: readonly DestinationRedirectStep[] | null;
  readonly requestSent: boolean | null;
  readonly provenance: DestinationProvenance;
  /** One of DESTINATION_POLICY.detailSentences (with ' (CODE)' where allowed), or null. */
  readonly detail: string | null;
}

/** Body your endpoint answers with an error status. The page reads it as `endpoint_http_error`. */
export interface DestinationWireError {
  readonly error:
    | 'method_not_allowed'
    | 'forbidden'
    | 'unsupported_media_type'
    | 'payload_too_large'
    | 'request_timeout'
    | 'bad_request'
    | 'body_already_read'
    | 'resolver_failed';
}
