// SPDX-License-Identifier: MIT
// The panel: the image to scan, the profile, an optional expected text, one scan button, and the
// result under it. Built from Canva's App UI Kit so it follows the editor's light and dark themes.
//
// One spacing scale, in the kit's units of 8px: 3u between sections, 2u between the parts of a
// section (the codes, the images' cards, the notes), 1u or less inside a part. Spacing comes from
// Rows and padding from Box, as Canva's spacing guidelines ask.
//
// For the tests in test/canva-csp.mjs the panel keeps a small DOM contract, the same as the other
// scanner pages of this repository: #result carries data-state and data-scan, #summary the
// sentence, .detection[data-symbology] .text each decoded text, and #report-json (hidden until
// asked for) the report of the first image with data-scan and data-profile.
import {
  Accordion, AccordionItem, Alert, Badge, Box, Button, Column, Columns, FormField, ProgressBar, Rows,
  SegmentedControl, Text, TextInput, Title, tokens,
} from '@canva/app-ui-kit';
import { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { useIntl } from 'react-intl';
import sampleLabel from '../examples/packing-label/preview.webp';
import { BUDGET_MS, MAX_IMAGES } from './controller.js';
import { ENGINE } from './engine.js';
import { MAX_BYTES } from './image.js';
import { KIND_MESSAGES, messages } from './messages.js';
import {
  DEFAULT_PROFILE, describeDetections, fileSize, hasLink, progressValue, ranOutOfTime, reportText,
} from './results.js';

// Read by screen readers only. It is always in the page, so each change is announced.
const SPOKEN = {
  position: 'absolute', width: '1px', height: '1px', overflow: 'hidden', clipPath: 'inset(50%)', whiteSpace: 'nowrap',
};

/** A file size in the reader's language: 32 MB in English, 32 Mo in French. It never wraps. */
function sizeText(intl, bytes) {
  const { unit, value } = fileSize(bytes);
  return intl.formatNumber(value, { style: 'unit', unit }).replace(/\s/g, '\u00A0');
}

function fileText(intl, item, message) {
  return intl.formatMessage(message, { format: item.format.toUpperCase(), size: sizeText(intl, item.bytes) });
}

function errorText(intl, error) {
  switch (error?.kind) {
    case 'no-selection': return intl.formatMessage(messages.errorNoSelection);
    case 'selection': return intl.formatMessage(messages.errorSelection);
    case 'network': return intl.formatMessage(messages.errorNetwork);
    case 'http': return intl.formatMessage(messages.errorHttp);
    case 'too-large': return intl.formatMessage(messages.errorTooLarge, { size: sizeText(intl, MAX_BYTES) });
    case 'unsupported':
      return error.detail === 'unknown' ? intl.formatMessage(messages.errorUnknown)
        : intl.formatMessage(messages.errorUnsupported, { format: String(error.detail).toUpperCase() });
    case 'engine': return intl.formatMessage(messages.errorEngine);
    default: return intl.formatMessage(messages.errorScan);
  }
}

/** The one sentence that says where the scan stands. */
function summaryText(intl, state) {
  switch (state.phase) {
    case 'scanning':
      return intl.formatMessage(messages.scanning, {
        number: intl.formatNumber(state.progress.image), total: state.progress.total,
      });
    case 'canceled': return intl.formatMessage(messages.canceled);
    case 'result':
      return intl.formatMessage(messages.found, {
        count: state.items.reduce((sum, item) => sum + (item.report?.detections.length ?? 0), 0),
      });
    case 'empty': return intl.formatMessage(messages.empty);
    case 'inconclusive':
      if (state.items.length > 1) return intl.formatMessage(messages.empty);
      return intl.formatMessage(state.profile === 'full' ? messages.inconclusive : messages.inconclusiveFast);
    case 'error':
      return state.items.length > 1 ? intl.formatMessage(messages.noneScanned) : errorText(intl, state.error);
    default: return '';
  }
}

function Note({ children }) {
  return <Text size="small" tone="secondary">{children}</Text>;
}

/** One code: its format and kind, its exact text, and whether it is the expected one. */
function Detection({ row }) {
  const intl = useIntl();
  const heading = (
    <Text variant="bold" size="small">
      {intl.formatMessage(messages.detection, { format: row.format, kind: intl.formatMessage(KIND_MESSAGES[row.kind]) })}
    </Text>
  );
  return (
    <li className="detection" data-symbology={row.symbology}>
      <Box padding="2u" border="ui" borderRadius="large">
        <Rows spacing="1u">
          {row.matches === null ? heading : (
            <Columns spacing="1u" alignY="center">
              <Column>{heading}</Column>
              <Column width="content">
                {row.matches
                  ? <Badge tone="positive" text={intl.formatMessage(messages.matches)} />
                  : <Badge tone="critical" text={intl.formatMessage(messages.differs)} />}
              </Column>
            </Columns>
          )}
          {/* The text has its own direction and wraps anywhere, so a long link never scrolls. */}
          <div className="text" dir="auto" style={{ wordBreak: 'break-word', overflowWrap: 'anywhere', userSelect: 'text' }}>
            <Text>{row.shown}</Text>
          </div>
          {row.hidden > 0 && <Note>{intl.formatMessage(messages.hidden, { count: row.hidden })}</Note>}
          {row.lossy && <Note>{intl.formatMessage(messages.lossy)}</Note>}
        </Rows>
      </Box>
    </li>
  );
}

/** The lines close under the heading of an image: its file, and what its codes leave to say. */
function ImageNotes({ item, label }) {
  const intl = useIntl();
  let note = null;
  if (!item.report) note = item.dismissed && messages.notScanned;
  else if (ranOutOfTime(item.report)) note = item.dismissed && messages.incompleteShort;
  else if (item.report.detections.length === 0) note = messages.emptyImage;
  return (
    <>
      {item.report && <Note>{fileText(intl, item, label)}</Note>}
      {note && <Note>{intl.formatMessage(note)}</Note>}
    </>
  );
}

/** The codes of one image, under the message about the way it was read until it is closed. */
function ImageCodes({ item, expected, onDismiss }) {
  const intl = useIntl();
  if (!item.report) {
    return item.dismissed ? null : <Alert tone="critical" onDismiss={onDismiss}>{errorText(intl, item.error)}</Alert>;
  }
  const rows = describeDetections(item.report, expected);
  return (
    <>
      {ranOutOfTime(item.report) && !item.dismissed
        && <Alert tone="warn" onDismiss={onDismiss}>{intl.formatMessage(messages.incomplete)}</Alert>}
      {rows.length > 0 && (
        <ul className="detections" style={{
          listStyle: 'none', margin: 0, padding: 0, display: 'grid', gridTemplateColumns: 'minmax(0, 1fr)', gap: tokens.space200,
        }}>
          {rows.map((row) => <Detection key={row.index} row={row} />)}
        </ul>
      )}
    </>
  );
}

/** The codes found: a heading, then the cards of one image or a group for each of several. */
function Codes({ state, expected, onDismiss }) {
  const intl = useIntl();
  const several = state.items.length > 1;
  const [first] = state.items;
  return (
    <>
      <Rows spacing="0.5u">
        <div id="summary"><Title tagName="h2" size="small">{summaryText(intl, state)}</Title></div>
        {several ? (
          <Note>
            {intl.formatMessage(messages.imagesScanned, {
              scanned: intl.formatNumber(state.items.filter((item) => item.report).length), total: state.selected,
            })}
          </Note>
        ) : <ImageNotes item={first} label={state.sample ? messages.sampleHeading : messages.selectedHeading} />}
      </Rows>
      {several ? (
        <Rows spacing="3u">
          {state.items.map((item, index) => (
            // eslint-disable-next-line react/no-array-index-key
            <Rows key={index} spacing="2u">
              <Rows spacing="0.5u">
                <Title tagName="h3" size="xsmall">{intl.formatMessage(messages.imageHeading, { number: intl.formatNumber(index + 1) })}</Title>
                <ImageNotes item={item} label={messages.imageFile} />
              </Rows>
              <ImageCodes item={item} expected={expected} onDismiss={() => onDismiss(index)} />
            </Rows>
          ))}
        </Rows>
      ) : <ImageCodes item={first} expected={expected} onDismiss={() => onDismiss(0)} />}
      {state.items.some((item) => hasLink(item.report)) && <Note>{intl.formatMessage(messages.untrusted)}</Note>}
    </>
  );
}

function Scanning({ state, onCancel }) {
  const intl = useIntl();
  return (
    <>
      <Rows spacing="1u">
        <div id="summary"><Text>{summaryText(intl, state)}</Text></div>
        <ProgressBar value={progressValue(state.progress)} ariaLabel={intl.formatMessage(messages.progress)} />
        <Note>{intl.formatMessage(messages.scanningHelp, { seconds: BUDGET_MS / 1000 })}</Note>
      </Rows>
      <Button variant="secondary" stretch onClick={onCancel}>{intl.formatMessage(messages.cancel)}</Button>
    </>
  );
}

/** What stands under the scan button, for each state of the scan. */
function Result({ state, expected, onCancel, onDismiss }) {
  const intl = useIntl();
  const { phase } = state;
  if (phase === 'scanning') return <Scanning state={state} onCancel={onCancel} />;
  if (phase === 'canceled') return <div id="summary"><Text>{summaryText(intl, state)}</Text></div>;
  if (phase === 'empty') {
    return (
      <div id="summary">
        <Rows spacing="1u">
          <Title tagName="h2" size="small" alignment="center">{summaryText(intl, state)}</Title>
          <Text size="small" alignment="center">
            {intl.formatMessage(state.profile === 'full' ? messages.emptyFull : messages.emptyRetry)}
          </Text>
        </Rows>
      </div>
    );
  }
  if (phase !== 'result' && state.items.length < 2) {
    return (
      <div id="summary">
        <Alert tone={phase === 'error' ? 'critical' : 'warn'} onDismiss={() => onDismiss()}>{summaryText(intl, state)}</Alert>
      </div>
    );
  }
  return <Codes state={state} expected={expected} onDismiss={onDismiss} />;
}

/** The engine's own report of each image that was read, closed until asked for. */
function Reports({ state }) {
  const intl = useIntl();
  const several = state.items.length > 1;
  const read = state.items.map((item, index) => ({ item, index })).filter(({ item }) => item.report);
  return (
    <Accordion key={state.scan}>
      {read.map(({ item, index }, at) => (
        <AccordionItem key={index} title={several ? intl.formatMessage(messages.reportImage, { number: intl.formatNumber(index + 1) })
          : intl.formatMessage(messages.report)}>
          <pre
            id={at === 0 ? 'report-json' : undefined}
            data-scan={state.scan}
            data-profile={state.profile}
            style={{
              margin: 0, minWidth: 0, fontSize: '12px', whiteSpace: 'pre-wrap', wordBreak: 'break-word',
              overflowWrap: 'anywhere', userSelect: 'text',
            }}
          >
            {reportText(item.report)}
          </pre>
        </AccordionItem>
      ))}
    </Accordion>
  );
}

export function App({ scanner }) {
  const intl = useIntl();
  const state = useSyncExternalStore(scanner.subscribe, scanner.getState);
  const [profile, setProfile] = useState(DEFAULT_PROFILE);
  const [expected, setExpected] = useState('');
  const action = useRef(null);
  const result = useRef(null);
  const own = state.selected > 0;
  const shown = !['loading', 'ready'].includes(state.phase);
  const options = ['full', 'fast', 'frame'].map((value) => ({
    value,
    label: intl.formatMessage(messages[`profile${value[0].toUpperCase()}${value.slice(1)}`]),
  }));
  const backToButton = () => action.current?.querySelector('button')?.focus();

  // The result stands under the button and can be out of sight in a short panel: bring it into
  // view when a scan starts and when it ends. When the scan ends, its Cancel button goes away. If
  // the keyboard was on it, continue from the result; never take the focus from the design.
  useEffect(() => {
    if (state.scan === 0 || !shown) return;
    result.current?.scrollIntoView({ block: 'nearest' });
    if (document.hasFocus() && document.activeElement === document.body) {
      result.current?.focus({ preventScroll: true });
    }
  }, [state.scan, state.phase, shown]);

  return (
    // Canva supplies the 16px leading inset. The panel owns the other three edges.
    <Box id="scanner-panel" paddingTop="2u" paddingEnd="2u" paddingBottom="2u">
      <Rows spacing="3u">
        <section id="selection" data-count={state.selected}>
          <Rows spacing="1u">
            <Title tagName="h1" size="small">{intl.formatMessage(messages.title)}</Title>
            {own ? (
              <Text variant="bold" size="small">{intl.formatMessage(messages.selectedSome, { count: state.selected })}</Text>
            ) : (
              <>
                <Text size="small">{intl.formatMessage(messages.selectedNone)}</Text>
                {/* The 8:5 frame trims the cardboard around the label, so the scan button stays in view. */}
                <img id="sample" src={sampleLabel} width={960} height={640} alt={intl.formatMessage(messages.sampleAlt)}
                  style={{
                    display: 'block', width: '100%', height: 'auto', aspectRatio: '8 / 5', objectFit: 'cover',
                    borderRadius: tokens.radiusElementStandard,
                  }} />
              </>
            )}
            {state.selected > MAX_IMAGES && <Note>{intl.formatMessage(messages.selectedMany, { max: MAX_IMAGES })}</Note>}
            {/* Canva does not count a selected vector graphic as an image, so the panel says it beforehand. */}
            <Note>{intl.formatMessage(own ? messages.formats : messages.formatsNone, { size: sizeText(intl, MAX_BYTES) })}</Note>
            {own && <Note>{intl.formatMessage(messages.original)}</Note>}
          </Rows>
        </section>
        <FormField
          label={intl.formatMessage(messages.profile)}
          description={intl.formatMessage(messages.profileHelp)}
          value={profile}
          control={(props) => (
            // The kit's SegmentedControl has no name of its own for screen readers.
            <div id="profile" data-value={profile} role="group" aria-label={intl.formatMessage(messages.profile)}>
              <SegmentedControl {...props} options={options} value={profile} onChange={setProfile} />
            </div>
          )}
        />
        <div id="expected">
          <FormField
            label={intl.formatMessage(messages.expected)}
            labelMarker="optional"
            description={intl.formatMessage(messages.expectedHelp)}
            value={expected}
            control={(props) => <TextInput {...props} value={expected} onChange={setExpected} />}
          />
        </div>
        <div id="action" ref={action}>
          <Button variant="primary" stretch disabled={state.phase === 'scanning'}
            onClick={() => scanner.scan(profile, own ? undefined : sampleLabel)}>
            {own ? intl.formatMessage(messages.scan, { count: state.selected }) : intl.formatMessage(messages.scanSample)}
          </Button>
        </div>
        <section id="result" ref={result} data-state={state.phase} data-scan={state.scan} hidden={!shown}
          tabIndex={-1} aria-label={intl.formatMessage(messages.resultLabel)}
          style={{ outline: 'none', scrollMarginBlock: tokens.space200 }}>
          {shown && (
            <Rows spacing="2u">
              <Result state={state} expected={expected} onCancel={() => { scanner.cancel(); backToButton(); }}
                onDismiss={(index) => {
                  scanner.dismiss(index);
                  if (index === undefined) backToButton();
                  else result.current?.focus({ preventScroll: true });
                }} />
              {state.items.some((item) => item.report) && <Reports state={state} />}
            </Rows>
          )}
        </section>
        <footer>
          <Text size="small" tone="tertiary">
            <span id="about" data-package={ENGINE.package} data-version={ENGINE.version}
              data-wasm-sha256={ENGINE.wasm_sha256} data-engine-version={state.engineVersion ?? ''}>
              {intl.formatMessage(messages.about, { version: ENGINE.version })}
            </span>
          </Text>
        </footer>
      </Rows>
      {/* Canva's Alert says the error of a single image itself: this line would say it a second time. */}
      <div id="spoken" role="status" style={SPOKEN}>
        {state.phase === 'error' && state.items.length < 2 ? '' : summaryText(intl, state)}
      </div>
    </Box>
  );
}
