import type {
  Detection, Point, RestrictedCirculation, RetailMode, ScanReport, Symbology, TransmitSyntax,
} from './report-types.js';

// ------------------------------------------------------------------------- limits

/** Fixed bounds of one update; every assignment problem is at most 16 x 16. */
export const TRACKER_LIMITS: Readonly<{
  /** Detections read per report, in wire order. */
  detections: 16;
  /** Occurrences read per detection, in wire order. */
  occurrences: 16;
  /** Observations of one content key entering association per frame. */
  observationsPerKey: 16;
  /** Live tracks per content key. */
  tracksPerKey: 16;
  /** Live tracks in total. */
  tracks: 64;
  /** Retired slots held back from reuse; the oldest is released first. */
  quarantine: 64;
}>;

// --------------------------------------------------------------------- identities

/**
 * spec/01 dedupe key: JSON of [symbology, content.raw, content.fnc1 ?? null,
 * content.eci !== undefined]. Two located ECI lists can share one key; use sameContent.
 */
export type ContentKey = string;
/** One track. Serials only grow, including across clear(). */
export type TrackId = `track-${number}`;
/** One retained decoded content (a card). Serials only grow. */
export type ResultId = `result-${number}`;

/**
 * The key that groups the detections of one content. When two keys are equal, `sameContent()`
 * decides: it also compares the ECI lists.
 */
export function contentKey(detection: Detection): ContentKey;
/**
 * Equal keys and compatible ECI lists: both absent, either [] (signalled, not located),
 * or both located and equal entry by entry. Not transitive.
 */
export function sameContent(a: Detection, b: Detection): boolean;

/** Wire position of one observation in one accepted frame; never compared across frames. */
export interface ObservationAddress {
  readonly sequence: number | null;
  readonly detectionIndex: number;
  /** null for a detection without occurrences (pipeline 4 and older). */
  readonly occurrenceIndex: number | null;
}

// --------------------------------------------------------------------------- time

/**
 * Injectable time source. Every time in this module is in milliseconds on this clock.
 * Default: performance.now() and the global timers.
 */
export interface Clock {
  now(): number;
  setTimeout(callback: () => void, ms: number): unknown;
  clearTimeout(handle: unknown): void;
}

/** The frame a report was made from. The `CameraFrame` of a camera controller is one. */
export interface TrackerFrame {
  /** Pixel size of the RGBA frame that was scanned. */
  width: number;
  height: number;
  /**
   * When these pixels were current, in ms on the tracker's clock. Required. A value more
   * than 1000 ms after now, or more than 60000 ms before it, throws a RangeError: it comes
   * from another clock (Date.now(), or mediaTime in seconds).
   */
  observedAt: number;
  /** Capture session: larger expires every track, smaller is rejected. Omitted: unchanged. */
  epoch?: number;
  /**
   * Strictly increasing within one epoch, with observedAt never decreasing. Without it,
   * observedAt itself must strictly increase.
   */
  sequence?: number;
}

/** The last accepted frame as the tracker stored it. */
export interface AcceptedFrame {
  readonly width: number;
  readonly height: number;
  readonly observedAt: number;
  readonly epoch: number;
  readonly sequence: number | null;
}

/**
 * What an update cannot read from its input: when the result arrived, and whether a bare array of
 * detections is the whole result.
 */
export interface TrackerUpdateOptions {
  /** Processing time. Default clock.now(); raised to observedAt and to the previous now. */
  now?: number;
  /**
   * true: the caller asserts that a bare array is the complete result (for a ScanReport the
   * trace still decides). false: treat any input as incomplete. Default: a bare array is
   * incomplete and proves no absence.
   */
  complete?: boolean;
}

// ------------------------------------------------------------------------ tracker

/** Any other value or kind throws a RangeError at tracker creation. */
export type Smoothing =
  /** Fixed blend factor in (0, 1]; the default is 0.35. */
  | number
  | { kind: 'fixed'; alpha: number }
  | { kind: 'none' };

/**
 * Settings of `createDetectionTracker()`, all optional. Durations are in milliseconds on the
 * tracker's clock. A value out of its range throws a RangeError.
 */
export interface DetectionTrackerOptions {
  /** Default 0.35. */
  smoothing?: Smoothing;
  /** Geometry older than this is withheld; tracked/held become lost. Default 1200 (> 0). */
  staleMs?: number;
  /**
   * Identity lifetime after the last evidence. A track expires at lastSeenAt + reacquireMs
   * once a frame observed at or after that time arrives, and by time staleMs later.
   * Default 2000 (>= staleMs).
   */
  reacquireMs?: number;
  /** Consecutive complete misses shown as held. Default 1 (integer >= 0). */
  maxMisses?: number;
  /** Results without a live track are dropped after this. Default Infinity (>= reacquireMs). */
  retainMs?: number;
  /** Retained results; exceeded only while more contents have live tracks. Default 32 (>= 16). */
  maxResults?: number;
  clock?: Clock;
  /**
   * Receives the snapshot of every update(), reset(), clear() and successful forget(), and
   * of every advance() or deadline wake that applied a transition. The deadline timer is
   * armed only when onChange is given. Never called by snapshot() or after destroy().
   */
  onChange?(snapshot: TrackerSnapshot): void;
  /**
   * Receives an exception thrown by onChange. It never propagates into the method that
   * produced the snapshot. Default: rethrown from a microtask.
   */
  onError?(error: unknown): void;
  /** Removed in 0.11; passing it throws a TypeError naming staleMs and reacquireMs. */
  holdMs?: never;
}

/**
 * `tracked`: matched by the latest frame. `held`: missed by at most `maxMisses` frames in a row, or
 * by a frame that could not prove it gone. `lost`: missed more often, or without evidence for
 * `staleMs`; the track has no geometry, and keeps its identity until `reacquireMs`.
 */
export type TrackState = 'tracked' | 'held' | 'lost';
/**
 * spatial: follows one measured physical copy. content: a decoded content whose position
 * was not measured; it claims no physical copy and emits no continuity events.
 */
export type TrackBasis = 'spatial' | 'content';
/** Published kinds; the wire kind 'unavailable' never becomes a track geometry. */
export type TrackGeometryKind = 'quad' | 'segment' | 'partial';
/**
 * Why the measured corners do not form a valid quad or segment.
 *
 * - `count`: the wrong number of points.
 * - `not-finite`: a coordinate is not a finite number.
 * - `outside`: a point lies beyond the frame by more than 2 px and 2 % of its longer side.
 * - `area`: a quad under 4 square px.
 * - `not-convex`, `counter-clockwise`: the corners are not in the order of a quad.
 * - `length`: a segment under 1 px.
 */
export type GeometryDowngrade =
  | 'count' | 'not-finite' | 'outside' | 'area' | 'not-convex' | 'counter-clockwise' | 'length';
/**
 * Why the outline takes the measurement as it is, without blending it with the previous one.
 *
 * - `new`: the first measurement.
 * - `kind`: another kind of geometry than before.
 * - `reacquired`: the track was lost.
 * - `gap`: `staleMs` or more since the previous measurement, or no time at all.
 * - `reoriented`: the order of the corners is in doubt.
 * - `jump`: the code moved by more than half its size, or its area more than halved or doubled.
 * - `invalid-blend`: the blended shape was not valid.
 */
export type SmoothingRestart =
  | 'new' | 'kind' | 'reacquired' | 'gap' | 'reoriented' | 'jump' | 'invalid-blend';

/**
 * Where a track is, from 0 to 1 across the frame. To draw it, pass it to `projectVideoGeometry()`,
 * which returns CSS pixels.
 */
export interface TrackGeometry {
  readonly kind: TrackGeometryKind;
  /**
   * Published estimate, normalized to the frame (x / width, y / height), never clamped.
   * quad: 4 points clockwise in y-down source pixels, points[0] = the engine's origin for
   * the QR family. segment: 2 endpoints. partial: 1 to 8 measured points.
   */
  readonly points: readonly Point[];
  /** Latest validated measurement, same normalization and vertex order. */
  readonly measured: readonly Point[];
  /** Evidence time of measured (ms, tracker clock). */
  readonly observedAt: number;
  /** Display age: snapshot.now - observedAt (ms). */
  readonly age: number;
  /** Largest distance between a published point and its measured vertex, in source px. */
  readonly lag: number;
  readonly reader: 'rxing' | 'qr_grid' | 'rqrr' | null;
  /** Why a reported quad or segment was kept only as partial points. */
  readonly downgrade: GeometryDowngrade | null;
  /** points blend this measurement with the previous estimate. */
  readonly smoothed: boolean;
  /** Why smoothing restarted (then points equal measured). */
  readonly restart: SmoothingRestart | null;
  /**
   * points may drive a sharp mask: tracked, quad, measured by the latest match, every
   * measured and published point within 1 source px of the frame, and lag at most
   * max(2 px, 5% of the measured size). Brackets may use any published quad.
   */
  readonly precise: boolean;
}

/**
 * One code followed from frame to frame. Two printed copies of one content are two tracks with the
 * same `key`.
 */
export interface Track {
  readonly id: TrackId;
  /** Lowest free display slot at creation, kept for life. */
  readonly slot: number;
  readonly state: TrackState;
  readonly basis: TrackBasis;
  readonly key: ContentKey;
  /** null after forget() until the next match or read. */
  readonly resultId: ResultId | null;
  /** Engine object of the latest matched observation (spatial) or read (content), by reference. */
  readonly detection: Detection;
  /** Address of that observation. */
  readonly observation: ObservationAddress;
  /** Evidence time of the first observation, in ms on the tracker's clock. */
  readonly firstSeenAt: number;
  /** Evidence time of the latest measurement (spatial) or read (content). */
  readonly lastSeenAt: number;
  /** Consecutive complete-frame misses. */
  readonly misses: number;
  /** Always null for content tracks; null while lost, or once age >= staleMs. */
  readonly geometry: TrackGeometry | null;
}

/**
 * One decoded content, kept after its code leaves the view. List these to the user; `trackIds` says
 * which codes in view carry it now.
 */
export interface TrackedResult {
  readonly id: ResultId;
  readonly key: ContentKey;
  /** Latest engine detection of this content; a located ECI list is never replaced by []. */
  readonly detection: Detection;
  /** Evidence time of the first read, in ms on the tracker's clock. */
  readonly firstObservedAt: number;
  /** Evidence time of the latest read, in ms on the tracker's clock. */
  readonly lastObservedAt: number;
  /** now < lastObservedAt + staleMs: decoded recently, which says nothing about position. */
  readonly present: boolean;
  /** Live tracks of this content, in slot order. */
  readonly trackIds: readonly TrackId[];
}

/**
 * Why a track ended.
 *
 * - `timeout`: no evidence for `reacquireMs`.
 * - `ambiguous`: copies of one content could not be told apart.
 * - `superseded`: tracks with a position replaced a content track.
 * - `capacity`: a limit of `TRACKER_LIMITS` needed its place.
 * - `reset`: a call to `reset()` or `clear()`.
 * - `epoch`: a new capture session.
 * - `frame_changed`: the frame's proportions changed by more than 1 %.
 */
export type ExpiryReason =
  | 'timeout' | 'ambiguous' | 'superseded' | 'capacity' | 'reset' | 'epoch' | 'frame_changed';

/**
 * at is evidence time: the frame's observedAt or the deadline that passed, raised when
 * needed so that at never decreases across one tracker's events.
 */
export type TrackerEvent =
  | { readonly type: 'entered'; readonly trackId: TrackId; readonly at: number;
      readonly cause: 'new' | 'split' }
  /** A content track took a measured position; no claim that the copy read before is this one. */
  | { readonly type: 'localized'; readonly trackId: TrackId; readonly at: number }
  | { readonly type: 'held'; readonly trackId: TrackId; readonly at: number;
      readonly reason: 'missed' | 'unobserved' }
  /** Spatial tracks only. */
  | { readonly type: 'resumed'; readonly trackId: TrackId; readonly at: number }
  | { readonly type: 'lost'; readonly trackId: TrackId; readonly at: number;
      readonly reason: 'missed' | 'stale' }
  /** Spatial tracks only; gap = observedAt - previous lastSeenAt. */
  | { readonly type: 'reappeared'; readonly trackId: TrackId; readonly at: number;
      readonly gap: number }
  | { readonly type: 'expired'; readonly trackId: TrackId; readonly at: number;
      readonly reason: ExpiryReason;
      /** ambiguous and superseded: the tracks that took the contested observations. */
      readonly successors?: readonly TrackId[] }
  | { readonly type: 'unresolved'; readonly key: ContentKey; readonly at: number;
      readonly trackIds: readonly TrackId[] };

/**
 * A read of the last frame that joined no track: `unresolved`, it has no position while a track of
 * its content exists; `capacity`, no place was left for a new track.
 */
export interface UnassignedObservation extends ObservationAddress {
  readonly key: ContentKey;
  readonly reason: 'unresolved' | 'capacity';
}

/**
 * A copy read in the last frame whose position could not be used. Its content still counts as read.
 * `unavailable` means that nothing was measured, `unknown-kind` that this version does not know the
 * kind of geometry, `malformed` that the points are not usable.
 */
export interface DroppedGeometry {
  readonly detectionIndex: number;
  readonly occurrenceIndex: number;
  readonly reason: GeometryDowngrade | 'unavailable' | 'unknown-kind' | 'malformed';
}

/**
 * Which limits of `TRACKER_LIMITS` the last frame exceeded. true means that something was left out.
 */
export interface TrackerSaturation {
  /** More than 16 detections in the report. */
  readonly detections: boolean;
  /** More than 16 copies of one detection. */
  readonly occurrences: boolean;
  /** More than 16 observations of one content. */
  readonly observations: boolean;
  /** No track could be freed for a new observation. */
  readonly tracks: boolean;
}

/**
 * What the call that made a snapshot did.
 *
 * - `updated`: the frame was applied.
 * - `content_only`: the result came `staleMs` or more after its frame, so it updated the results
 *   and moved no outline.
 * - `rejected`: the frame was refused; `rejection` says why.
 * - `time`: deadlines passed, from `advance()` or the timer.
 * - `reset`: `reset()` or `clear()`.
 * - `forget`: `forget()` removed a result.
 * - `peek`: `snapshot()`, which changes nothing.
 * - `destroyed`: the tracker no longer works.
 */
export type TrackerStatus =
  | 'updated' | 'content_only' | 'rejected' | 'time' | 'reset' | 'forget' | 'peek' | 'destroyed';
/**
 * Why a frame was refused: `stale_epoch`, an older capture session; `stale_sequence`, a sequence
 * that does not increase; `stale_time`, a frame not newer than the last one or than the last reset.
 */
export type FrameRejection = 'stale_epoch' | 'stale_sequence' | 'stale_time';

/**
 * The whole state of a tracker at one moment, a new object on each call. Draw `tracks` over the
 * video and list `results`.
 */
export interface TrackerSnapshot {
  readonly status: TrackerStatus;
  /** null unless `status` is `rejected`. */
  readonly rejection: FrameRejection | null;
  /** Time this snapshot describes, in ms on the tracker's clock. */
  readonly now: number;
  /** Current capture session. */
  readonly epoch: number;
  /** null before the first accepted frame. */
  readonly frame: AcceptedFrame | null;
  /** now - frame.observedAt; null before the first accepted frame. */
  readonly frameAge: number | null;
  /** Whether the last accepted frame proves absence; null before the first frame. */
  readonly complete: boolean | null;
  /** Slot order. */
  readonly tracks: readonly Track[];
  /** firstObservedAt order, then canonical observation order. */
  readonly results: readonly TrackedResult[];
  /** From the last accepted frame. */
  readonly unassigned: readonly UnassignedObservation[];
  /**
   * From the last accepted frame (empty for content_only), ordered by content key, ECI list,
   * reason and then address, so that the order does not depend on wire order.
   */
  readonly dropped: readonly DroppedGeometry[];
  readonly saturated: TrackerSaturation;
  /** Events applied by the call that produced this snapshot; empty for peek and destroyed. */
  readonly events: readonly TrackerEvent[];
  /**
   * When something next expires, in ms on the tracker's clock, or null. Without `onChange`, call
   * `advance()` at that time.
   */
  readonly nextDeadline: number | null;
}

/**
 * Follows each printed copy of a code across frames, and says when it is gone. Pass it to
 * `createCameraScanner()` as `tracker`, or call `update()` with every report, in order.
 */
export interface DetectionTracker {
  /**
   * A ScanReport proves absence through its trace; a bare array only with
   * { complete: true }. To filter, pass { ...report, detections: kept }, where kept is
   * chosen by content only, never by position.
   */
  update(input: ScanReport | readonly Detection[], frame: TrackerFrame,
    options?: TrackerUpdateOptions): TrackerSnapshot;
  /** Pure read: the state projected at now (default clock.now()), status 'peek', no events. */
  snapshot(now?: number): TrackerSnapshot;
  /** Applies the deadlines up to now (default clock.now()); status 'time'. */
  advance(now?: number): TrackerSnapshot;
  /** The snapshot field of the same name, without a snapshot. */
  nextDeadline(): number | null;
  /**
   * Expires every track and keeps results, within retainMs and maxResults at once. Frames
   * observed at or before now are rejected afterwards. A larger epoch becomes current (reason
   * 'epoch'); a smaller one throws a RangeError; otherwise the reason is 'reset'.
   */
  reset(options?: { epoch?: number }): TrackerSnapshot;
  /** Removes one result; its live tracks continue and their next match opens a new one. */
  forget(id: ResultId): boolean;
  /** reset() plus removal of every result; serials continue. */
  clear(): TrackerSnapshot;
  /**
   * Cancels the timer and drops onChange and onError without emitting. Afterwards every
   * method does nothing: snapshots have status 'destroyed', forget() returns false and
   * nextDeadline() returns null. Idempotent.
   */
  destroy(): void;
}

/**
 * Creates a tracker. With `onChange`, one timer also wakes it when an outline or a track expires.
 *
 * ```ts
 * const tracker = createDetectionTracker({ onChange: (snapshot) => overlay.update(snapshot) });
 * ```
 */
export function createDetectionTracker(options?: DetectionTrackerOptions): DetectionTracker;

// --------------------------------------------------------------------- projection

/** How the video fills its box, as the CSS `object-fit` value of the same name. */
export type VideoFit = 'contain' | 'cover' | 'fill';

/** Centered object-fit only; the overlay module handles object-position, none and scale-down. */
export interface VideoView {
  sourceWidth: number;
  sourceHeight: number;
  viewWidth: number;
  viewHeight: number;
  /** Default 'contain'. */
  fit?: VideoFit;
  /** The displayed video is mirrored. */
  mirror?: boolean;
}

/**
 * Moves a point of the frame (0 to 1 on each axis) to CSS pixels in the video's box. Throws a
 * RangeError for a size that is not positive and finite, an unknown `fit` or a point that is not
 * finite.
 */
export function projectVideoPoint(point: Point, view: VideoView): Point;

/** A track's geometry in CSS pixels. Draw it only when `valid` is true. */
export interface ProjectedGeometry {
  readonly kind: TrackGeometryKind;
  /** CSS pixels in the view box. */
  readonly points: readonly Point[];
  /**
   * quad: finite, all turns non-zero with one sign, |area| >= minArea. segment: finite and
   * at least 1 px long. partial: finite.
   */
  readonly valid: boolean;
  /** Every point within [-1, viewWidth + 1] x [-1, viewHeight + 1]: nothing is cropped. */
  readonly inView: boolean;
  /** geometry.precise && valid && inView. */
  readonly precise: boolean;
}

/**
 * Moves a track's geometry to CSS pixels in the video's box, which must show the video centered.
 * For any other `object-position`, use `projectOverlayGeometry()` of `/camera-overlay`.
 */
export function projectVideoGeometry(
  geometry: Pick<TrackGeometry, 'kind' | 'points' | 'precise'>,
  view: VideoView,
  /** minArea in CSS px squared, default 16. */
  options?: { minArea?: number },
): ProjectedGeometry;

// ------------------------------------------------------------------------ capture

/**
 * What paces the capture: `video-frame-callback`, the browser's `requestVideoFrameCallback`;
 * `timer`, where the browser has none, skipping a capture whose sampled pixels did not change.
 */
export type CameraFrameSource = 'video-frame-callback' | 'timer';

/**
 * A captured frame and its times, given to `onResult` with the report. Times are in ms on the
 * controller's clock, except `mediaTime`.
 */
export interface CameraFrame extends TrackerFrame {
  /** Capture session the frame belongs to. */
  epoch: number;
  /** Position in its session. It starts again with each `epoch`. */
  sequence: number;
  readonly source: CameraFrameSource;
  /**
   * requestVideoFrameCallback metadata.captureTime (ms, same time origin as observedAt) when
   * finite and <= observedAt, else null. Absent on many devices and on the timer path.
   */
  readonly captureTime: number | null;
  /** metadata.mediaTime: seconds on the media timeline, not comparable with observedAt. */
  readonly mediaTime: number | null;
  /**
   * Frames the browser has presented so far (`metadata.presentedFrames`); null on the timer path.
   */
  readonly presentedFrames: number | null;
  /** Intrinsic video size before the maxDimension downscale. */
  readonly videoWidth: number;
  readonly videoHeight: number;
  /** clock.now() when scanFrame was called. */
  readonly decodeStartedAt: number;
  /** clock.now() when the report arrived. */
  readonly completedAt: number;
  /** Decoder that read the frame: 0, then one more after each successful `recover()`. */
  readonly decoderGeneration: number;
}

/**
 * `idle` before the first start; `starting` while the camera opens, the permission prompt included;
 * `running`; `recovering` while `recover()` prepares a new decoder; `stopped` after `stop()` or
 * when the page is hidden; `failed` after an error. `start()` leaves `stopped` and `failed`.
 */
export type CameraScannerState =
  | 'idle' | 'starting' | 'running' | 'recovering' | 'stopped' | 'failed';

/**
 * Why a session failed.
 *
 * - `unsupported`: no `getUserMedia`, outside HTTPS for example.
 * - `permission_denied`: the user or the browser refused the camera.
 * - `device_not_found`, `device_busy`: no camera, or one that another program holds.
 * - `constraints_unsatisfied`: no camera fits `constraints`.
 * - `start_failed`: any other refusal of `getUserMedia`.
 * - `play_failed`: the video element did not play.
 * - `canvas_unavailable`: no 2D canvas, or its pixels could not be read.
 * - `stream_ended`: the camera track ended.
 * - `decode_failed`, `decode_timeout`: `scanFrame` rejected, or took longer than `decodeTimeoutMs`.
 * - `recover_failed`: `recover` rejected or took longer than `recoverTimeoutMs`.
 * - `callback_failed`: a callback or the tracker threw. From `onState` or the tracker's reset it is
 *   only reported: the session goes on.
 */
export type CameraScannerErrorCode =
  | 'unsupported' | 'permission_denied' | 'device_not_found' | 'device_busy'
  | 'constraints_unsatisfied' | 'start_failed' | 'play_failed' | 'canvas_unavailable'
  | 'stream_ended' | 'decode_failed' | 'decode_timeout' | 'recover_failed' | 'callback_failed';

/** What `start()` rejects with and `onError` receives. Choose the message to show from `code`. */
export class CameraScannerError extends Error {
  constructor(code: CameraScannerErrorCode, message?: string, options?: { cause?: unknown });
  readonly name: 'CameraScannerError';
  readonly code: CameraScannerErrorCode;
  /** The native error (DOMException, worker or callback error, timeout) when there is one. */
  readonly cause: unknown;
}

/**
 * What caused a state change.
 *
 * - `start`, `stop`, `constraints`: a call to `start()`, `stop()` or `setConstraints()`.
 * - `hidden`, `pagehide`: the page was hidden or left.
 * - `muted`, `unmuted`: the camera track stopped or started to deliver.
 * - `stalled`, `frames-resumed`: no new frame for `stallMs`, then one.
 * - `recover`, `recovered`: a new decoder is being prepared, then is ready.
 * - `error`: the session failed.
 */
export type CameraStateReason =
  | 'start' | 'stop' | 'hidden' | 'pagehide' | 'constraints' | 'muted' | 'unmuted'
  | 'stalled' | 'frames-resumed' | 'recover' | 'recovered' | 'error';

/** One transition of the controller, or one change of `muted` or `stalled` in the same state. */
export interface CameraStateChange {
  readonly state: CameraScannerState;
  /** Equal to `state` when only `muted` or `stalled` changed. */
  readonly previous: CameraScannerState;
  readonly reason: CameraStateReason;
  /** The cause of `failed` and `recovering`, null otherwise. */
  readonly error: CameraScannerError | null;
  readonly epoch: number;
  /** 0, then one more after each successful `recover()`. */
  readonly decoderGeneration: number;
  readonly muted: boolean;
  readonly stalled: boolean;
  readonly source: CameraFrameSource | null;
}

/** What `scanFrame` receives beside the pixels: the frame's description, and the signal to stop. */
export interface ScanFrameContext {
  /**
   * Aborted only when the decode timeout fires. The adapter never settles while its decoder
   * still works on this frame: on abort it terminates the decoder, then rejects.
   */
  readonly signal: AbortSignal;
  readonly frame: Omit<CameraFrame, 'completedAt'>;
}

/**
 * Settings of `createCameraScanner()`. `video` and `scanFrame` are required, and at least one of
 * `tracker` and `onResult`. Durations are in milliseconds. A limit out of its range throws a
 * RangeError.
 */
export interface CameraScannerOptions {
  /** Element that shows the camera. `start()` sets it muted and `playsInline`. */
  video: HTMLVideoElement;
  /**
   * Prefer a module worker to keep the main thread responsive. At most one call is
   * outstanding, across sessions. Reuse one loaded scanner (for example in one module
   * worker); never initialize an engine per call.
   */
  scanFrame(rgba: Uint8ClampedArray, width: number, height: number,
    context: ScanFrameContext): ScanReport | Promise<ScanReport>;
  /**
   * When given, the controller calls tracker.update(report, frame, { now: completedAt })
   * before onResult, and tracker.reset({ epoch }) whenever an epoch ends. A throw from that
   * reset stops no step of the end; it is reported as callback_failed (see onError).
   */
  tracker?: DetectionTracker;
  /**
   * Required unless tracker is given. snapshot is the tracker's, or null without one. A throw
   * from onResult or tracker.update fails the session with callback_failed.
   */
  onResult?(report: ScanReport, frame: CameraFrame, snapshot: TrackerSnapshot | null): void;
  /**
   * Receives the error of each failed session, and a callback_failed for each throw from
   * onState or from the tracker's reset. The callback_failed of an onState throw arrives
   * inside the transition that threw, so start(), stop() and setConstraints() called from
   * onError then act as they would from onState. Without onError, such a callback_failed is
   * rethrown from a microtask, as is a throw from onError while it receives one.
   */
  onError?(error: CameraScannerError): void;
  /**
   * Called after each transition. A throw from it changes no transition, camera request or
   * timer, and start() and setConstraints() still return their promise: it is reported as
   * callback_failed with the throw as cause (see onError).
   */
  onState?(change: CameraStateChange): void;
  /**
   * Replaces a hung or failed decoder, for example by terminating and recreating the
   * worker. Without it a decode timeout fails the session. Runs at most maxRecoveries times
   * per session; with maxRecoveries 0 it is never called.
   */
  recover?(cause: CameraScannerError,
    context: { readonly signal: AbortSignal; readonly decoderGeneration: number }):
    Promise<void>;
  /**
   * Longest side of the scanned frame, in pixels. A smaller cap is faster and can lose narrow
   * barcodes. Default 1280.
   */
  maxDimension?: number;
  /** Delay from a result to the next frame request. Default 100. */
  intervalMs?: number;
  /** Longest wait for `scanFrame`, after which `context.signal` aborts. Default 5000. */
  decodeTimeoutMs?: number;
  /** Longest wait for `recover`. Default 20000. */
  recoverTimeoutMs?: number;
  /** Recoveries per session; start() and setConstraints() each begin one. Default 2. */
  maxRecoveries?: number;
  /**
   * No new frame for this long while running and unmuted sets stalled, measured from the
   * frame request; repeated frames do not restart it. Default 2000.
   */
  stallMs?: number;
  /** Default { facingMode: { ideal: 'environment' } }. */
  constraints?: MediaTrackConstraints;
  /** Default `navigator.mediaDevices`. */
  mediaDevices?: Pick<MediaDevices, 'getUserMedia'>;
  clock?: Clock;
}

/**
 * A camera session on a video element: it opens the camera, scans one frame at a time and releases
 * the camera when it stops, fails or its page is hidden.
 */
export interface CameraScanner {
  readonly state: CameraScannerState;
  /**
   * Current capture session. Epochs come from one counter shared by every controller of
   * this module instance, so a tracker reused with a new controller never sees one decrease.
   * start() takes the next value when another controller has taken one since.
   */
  readonly epoch: number;
  /** 0, then one more after each successful `recover()`. */
  readonly decoderGeneration: number;
  /** Frame source of the session; null before the first start(). */
  readonly source: CameraFrameSource | null;
  /** True while no new frame has arrived for stallMs (running, unmuted). A mute clears it. */
  readonly stalled: boolean;
  /**
   * Concurrent calls share one start, including a call from onState, from onError or from the
   * tracker's onChange during the start. Rejects with the CameraScannerError that onError
   * receives when the session fails before the start settles.
   */
  start(): Promise<void>;
  /**
   * Ends the epoch and releases the camera; late permission answers and results are discarded.
   * Final when called from a callback (onState, onError, the tracker's onChange) during a
   * transition: the interrupted step captures, recovers and attaches no stream after it, and
   * a start or switch in progress opens nothing.
   */
  stop(): void;
  /**
   * Ends the epoch, releases the current device, then opens these constraints. When not
   * started, stores them for the next start(). Rejects like start().
   */
  setConstraints(constraints: MediaTrackConstraints): Promise<void>;
}

/**
 * Creates a controller without opening the camera: call `start()`, from a button for example. Here
 * `scanner` is what `loadScanner()` returns; a module worker keeps the page more responsive.
 *
 * ```ts
 * const camera = createCameraScanner({
 *   video,
 *   scanFrame: (data, width, height) => scanner.scanFrame({ data, width, height }),
 *   onResult: (report) => show(report.detections),
 * });
 * await camera.start();
 * ```
 */
export function createCameraScanner(options: CameraScannerOptions): CameraScanner;

// -------------------------------------------------------------------------- retail window

/** Settings of `createRetailWindow()`. `mode` and `onItem` are required. */
export interface RetailWindowOptions {
  /** The retail mode the scans run in: every report pushed carries a `retail` block of it. */
  mode: Exclude<RetailMode, 'off'>;
  /**
   * The window in ms (default 400), finite and positive. Modes 2 and 3 hold an item at most this
   * long after it opened, waiting for its QR Code or Data Matrix, and an item ends once its GTIN
   * (or number) has gone unseen this long. A point-of-sale scanner keeps such a window, typically 200 to 700 ms.
   */
  windowMs?: number;
  /** Receives each item once, synchronously, from push(), flush() or the window's timer. */
  onItem: (item: RetailItem) => void;
  clock?: Clock;
}

/** One symbol of an item, as mode 3 transmits it after the item's label. */
export interface RetailItemTransmission {
  /** The symbology of the detection it was read from. */
  source: Symbology;
  syntax: TransmitSyntax;
  data: string;
}

/**
 * One item of a camera session: what the mode transmits for one GTIN, or for one Restricted
 * Circulation Number, sent once.
 */
export interface RetailItem {
  /**
   * The GTIN-14 of the item; for a Restricted Circulation Number, its digits zero-filled to 14,
   * as its EAN/UPC payload's `gtin` writes them.
   */
  gtin: string;
  /**
   * The `data` of the pack sent: mode 1 the first pack's, modes 2 and 3 the best pack's. For a
   * Restricted Circulation Number, its digits at the symbol's length.
   */
  data: string;
  syntax: TransmitSyntax;
  /** The symbology of the detection the data comes from. */
  source: Symbology;
  /** Clock time of the push() that brought the pack sent, or that showed the number first. */
  at: number;
  /**
   * The `conflicts` of the item's packs until it was sent, each once, in the order first seen:
   * in mode 1 those of the pack that opened it. Empty when there is none.
   */
  conflicts: string[];
  /**
   * An item marked only by a Restricted Circulation Number, which the report sets aside
   * (`retail.restricted_circulation`): its scope. ABSENT for a GTIN item.
   */
  restricted_circulation?: RestrictedCirculation;
  /**
   * Mode 3 only: the item's 8-digit label identification, its 1-based rank among the items this
   * window sent since it was created or reset() (`00000001`). A rank within one session, not an
   * identifier, and not the report's own `label`. ABSENT in modes 1 and 2.
   */
  label?: string;
  /**
   * Mode 3 only: each symbol transmitted for the item in the frames until it was sent, once by
   * syntax and data, in the order first seen. ABSENT in modes 1 and 2.
   */
  transmissions?: RetailItemTransmission[];
}

/** The items of one point-of-sale session. Push every report, and flush when the session stops. */
export interface RetailWindow {
  /**
   * Reads `report.retail.packs` and `report.retail.restricted_circulation`. A pack with a new
   * GTIN opens an item: mode 1 sends it at once, modes 2 and 3 hold it until a pack of that GTIN
   * from a QR Code or a Data Matrix arrives or the window closes, then send the best pack seen.
   * A pack of an open item adds its conflicts (and in mode 3 its transmissions) until the item
   * is sent and is otherwise absorbed. A Restricted Circulation Number opens an item of its own,
   * timed the same way, except in a frame that also holds a QR Code or Data Matrix pack: the 2D
   * symbol wins, and that number is never sent. Throws a TypeError, before any change, for a
   * report without `retail`, with another mode, or with a malformed pack or number.
   */
  push(report: ScanReport): void;
  /** Sends every held item now, in the order they opened, and ends every item. */
  flush(): void;
  /** Ends every item without sending the held ones; mode 3 labels start again at 00000001. */
  reset(): void;
}

/**
 * Groups the retail packs of consecutive frames into items, one per GTIN, and sends each item
 * once (GS1 retail scanning modes 1, 2 and 3): the 2D symbol of a frame and the linear symbol
 * of a later frame are one item. A Restricted Circulation Number is an item of its own unless a
 * frame shows it beside a 2D pack.
 */
export function createRetailWindow(options: RetailWindowOptions): RetailWindow;
