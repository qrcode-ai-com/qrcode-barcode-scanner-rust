// SPDX-License-Identifier: MIT
// The panel: the selection state, the profile, an optional expected text, the scan button and
// the codes found, each with its format, its kind and its exact text. Built from Canva's App UI
// Kit so it follows the editor's light and dark themes.
//
// For the tests in test/canva-csp.mjs the panel keeps a small DOM contract, the same as the other
// scanner pages of this repository: #result carries data-state and data-scan, #summary the
// sentence, .detection[data-symbology] .text each decoded text, and #report-json (hidden until
// asked for) the report of the first image with data-scan and data-profile.
import {
  Alert, Badge, Button, FormField, Rows, SegmentedControl, Text, TextInput, Title,
} from '@canva/app-ui-kit';
import { useState, useSyncExternalStore } from 'react';
import { useIntl } from 'react-intl';
import sampleLabel from '../examples/packing-label/preview.webp';
import { MAX_IMAGES } from './controller.js';
import { ENGINE } from './engine.js';
import { KIND_MESSAGES, messages } from './messages.js';
import { DEFAULT_PROFILE, describeDetections } from './results.js';

function errorText(intl, error) {
  switch (error?.kind) {
    case 'no-selection': return intl.formatMessage(messages.errorNoSelection);
    case 'selection': return intl.formatMessage(messages.errorSelection);
    case 'network': return intl.formatMessage(messages.errorNetwork);
    case 'http': return intl.formatMessage(messages.errorHttp, { status: String(error.detail) });
    case 'too-large': return intl.formatMessage(messages.errorTooLarge);
    case 'unsupported':
      return intl.formatMessage(messages.errorUnsupported, { format: String(error.detail).toUpperCase() });
    case 'engine': return intl.formatMessage(messages.errorEngine);
    default: return intl.formatMessage(messages.errorScan);
  }
}

function summaryText(intl, state) {
  const count = state.items.reduce((sum, item) => sum + (item.report?.detections.length ?? 0), 0);
  switch (state.phase) {
    case 'loading': return intl.formatMessage(messages.loading);
    case 'scanning': {
      const profile = intl.formatMessage(messages[`profile${state.profile[0].toUpperCase()}${state.profile.slice(1)}`]);
      return intl.formatMessage(messages.scanning, { count: state.sample ? 1 : Math.min(state.selected, MAX_IMAGES), profile });
    }
    case 'result': return intl.formatMessage(messages.found, { count });
    case 'inconclusive': return intl.formatMessage(messages.inconclusive);
    case 'error': return errorText(intl, state.error);
    default: return '';
  }
}

function Detection({ row }) {
  const intl = useIntl();
  return (
    <li className="detection" data-symbology={row.symbology}>
      <Rows spacing="1u">
        <Text variant="bold" size="small">
          {`${row.format} · ${intl.formatMessage(KIND_MESSAGES[row.kind])}`}
        </Text>
        <span className="text" style={{ overflowWrap: 'anywhere', userSelect: 'text' }}>
          <Text size="medium">{row.shown}</Text>
        </span>
        {row.matches !== null && (
          <div style={{ display: 'flex' }}>
            {row.matches
              ? <Badge tone="positive" text={intl.formatMessage(messages.matches)} />
              : <Badge tone="critical" text={intl.formatMessage(messages.differs)} />}
          </div>
        )}
        {row.hidden > 0 && (
          <Text size="small" tone="secondary">{intl.formatMessage(messages.hidden, { count: row.hidden })}</Text>
        )}
        {row.lossy && <Text size="small" tone="secondary">{intl.formatMessage(messages.lossy)}</Text>}
      </Rows>
    </li>
  );
}

function ImageResult({ item, number, expected, sample }) {
  const intl = useIntl();
  if (!item.report) {
    return <Alert tone="critical">{errorText(intl, item.error)}</Alert>;
  }
  const rows = describeDetections(item.report, expected);
  return (
    <Rows spacing="1u">
      <Text size="small" tone="secondary">
        {intl.formatMessage(sample ? messages.sampleHeading : messages.imageHeading, {
          number, format: item.format.toUpperCase(), size: Math.ceil(item.bytes / 1024),
        })}
      </Text>
      <ul className="detections" style={{ listStyle: 'none', margin: 0, padding: 0, display: 'grid', gap: '8px' }}>
        {rows.map((row) => <Detection key={row.index} row={row} />)}
      </ul>
    </Rows>
  );
}

function Summary({ state }) {
  const intl = useIntl();
  if (state.phase === 'empty') {
    return (
      <Rows spacing="1u">
        <Title size="small" alignment="center">{intl.formatMessage(messages.empty)}</Title>
        <Text size="small" alignment="center">
          {intl.formatMessage(state.profile === 'full' ? messages.emptyFull : messages.emptyRetry)}
        </Text>
      </Rows>
    );
  }
  const text = summaryText(intl, state);
  if (state.phase === 'error' || state.phase === 'inconclusive') {
    return <Alert tone={state.phase === 'error' ? 'critical' : 'warn'}>{text}</Alert>;
  }
  return <Text>{text}</Text>;
}

export function App({ scanner }) {
  const intl = useIntl();
  const state = useSyncExternalStore(scanner.subscribe, scanner.getState);
  const [profile, setProfile] = useState(DEFAULT_PROFILE);
  const [expected, setExpected] = useState('');
  const [showReport, setShowReport] = useState(false);
  const busy = state.phase === 'loading' || state.phase === 'scanning';
  const first = state.items[0]?.report ?? null;
  const options = ['full', 'fast', 'frame'].map((value) => ({
    value,
    label: intl.formatMessage(messages[`profile${value[0].toUpperCase()}${value.slice(1)}`]),
  }));

  return (
    // Canva supplies the 16px leading inset. The panel owns the other three edges.
    <div id="scanner-panel" style={{
      paddingBlock: '16px', paddingInlineEnd: '16px', display: 'grid',
      gridTemplateColumns: 'minmax(0, 1fr)', gap: '24px',
    }}>
      {/* The kit's Button does not forward aria-controls or aria-expanded. */}
      <style>{`
        #report-toggle {
          min-height: 40px;
          padding: 8px 16px;
          border: 0;
          border-radius: var(--ui-kit-radius-element-standard, 8px);
          background: transparent;
          color: inherit;
          cursor: pointer;
        }
        #report-toggle:hover { background: var(--ui-kit-color-action-tertiary-bg-hovered); }
        #report-toggle:focus-visible { outline: 2px solid var(--ui-kit-color-ui-border-focused, currentColor); }
      `}</style>
      <div id="sample">
        <Rows spacing="1u">
          <Title size="small">{intl.formatMessage(messages.title)}</Title>
          {state.selected === 0 && (
            <img src={sampleLabel} width={960} height={640} alt={intl.formatMessage(messages.sampleAlt)}
              style={{ display: 'block', width: '100%', height: 'auto', borderRadius: '8px' }} />
          )}
          {state.selected === 0 && (
            <Button variant="primary" stretch disabled={busy} loading={state.sample && busy}
              onClick={() => scanner.scan(profile, sampleLabel)}>
              {intl.formatMessage(messages.scanSample)}
            </Button>
          )}
        </Rows>
      </div>
      <div id="selection" data-count={state.selected}>
        <Rows spacing="1u">
          <Text variant="bold" size="small">
            {state.selected === 0
              ? intl.formatMessage(messages.selectedNone)
              : intl.formatMessage(messages.selectedSome, { count: state.selected })}
          </Text>
          {state.selected > MAX_IMAGES && (
            <Text size="small" tone="secondary">{intl.formatMessage(messages.selectedMany, { max: MAX_IMAGES })}</Text>
          )}
          <Text size="small" tone="secondary">{intl.formatMessage(messages.original)}</Text>
        </Rows>
      </div>
      <div>
        <FormField
          label={intl.formatMessage(messages.profile)}
          description={intl.formatMessage(messages.profileHelp)}
          value={profile}
          control={(props) => (
            <div id="profile" data-value={profile}>
              <SegmentedControl {...props} options={options} value={profile} onChange={setProfile} />
            </div>
          )}
        />
      </div>
      <div>
        <FormField
          label={intl.formatMessage(messages.expected)}
          labelMarker="optional"
          description={intl.formatMessage(messages.expectedHelp)}
          value={expected}
          control={(props) => <TextInput {...props} value={expected} onChange={setExpected} />}
        />
      </div>
      {state.selected > 0 && (
        <Button variant="primary" stretch loading={state.phase === 'scanning'} disabled={busy}
          onClick={() => scanner.scan(profile)}>
          {intl.formatMessage(messages.scan)}
        </Button>
      )}
      <div id="result" data-state={state.phase} data-scan={state.scan} aria-live="polite"
        hidden={state.phase === 'ready'}>
        <div style={{ display: 'grid', gap: '8px', gridTemplateColumns: 'minmax(0, 1fr)' }}>
          {state.phase !== 'ready' && <div id="summary"><Summary state={state} /></div>}
          {state.phase !== 'error' && state.items.map((item, index) => (
            state.phase === 'empty' && item.report ? null :
            // eslint-disable-next-line react/no-array-index-key
            <ImageResult key={index} item={item} number={index + 1} expected={expected} sample={state.sample} />
          ))}
          {state.phase === 'result' && (
            <Text size="small" tone="secondary">{intl.formatMessage(messages.untrusted)}</Text>
          )}
          {first && (
            <button type="button" id="report-toggle" aria-expanded={showReport}
              aria-controls="report-json" onClick={() => setShowReport((open) => !open)}>
              <Text tagName="span" variant="bold">
                {intl.formatMessage(showReport ? messages.hideReport : messages.showReport)}
              </Text>
            </button>
          )}
          <pre
            id="report-json"
            data-scan={first ? state.scan : 0}
            data-profile={first ? state.profile : ''}
            hidden={!showReport || !first}
            style={{ margin: 0, minWidth: 0, fontSize: '12px', whiteSpace: 'pre-wrap', overflowWrap: 'anywhere', userSelect: 'text' }}
          >
            {first ? JSON.stringify(first, null, 2) : ''}
          </pre>
        </div>
      </div>
      <footer>
        <Text size="xsmall" tone="tertiary">
          <span id="about" data-package={ENGINE.package} data-version={ENGINE.version}
            data-wasm-sha256={ENGINE.wasm_sha256} data-engine-version={state.engineVersion ?? ''}>
            {intl.formatMessage(messages.about, { version: ENGINE.version })}
          </span>
        </Text>
      </footer>
    </div>
  );
}
