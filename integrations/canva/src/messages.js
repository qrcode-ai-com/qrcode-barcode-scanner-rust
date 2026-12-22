// SPDX-License-Identifier: MIT
// Every string the panel shows, in US English, with a note for Canva's translators. The build
// extracts them into dist/messages_en.json, the file Canva's Developer Portal takes for
// translation. Format names (QR Code, Code 128 and so on) are proper names and stay as they are.
// A number of things is always a plural with # in it, so each language can use all its forms, and
// the note explains every placeholder: test/unit.test.mjs checks both.
import { defineMessages } from 'react-intl';

export const messages = defineMessages({
  title: {
    id: 'scanner.title',
    defaultMessage: 'Scan an image',
    description: 'Heading at the top of the app panel.',
  },
  selectedNone: {
    id: 'scanner.selected.none',
    defaultMessage: 'Select an image in your design, or try this sample.',
    description: 'Instruction above a sample image, when the user has not selected any image in the design.',
  },
  selectedSome: {
    id: 'scanner.selected.some',
    defaultMessage: '{count, plural, one {# image selected} other {# images selected}}',
    description: 'Status showing how many images are selected in the design. {count} is their number.',
  },
  selectedMany: {
    id: 'scanner.selected.many',
    defaultMessage: '{max, plural, one {Only the first # image is scanned.} other {Only the first # images are scanned.}}',
    description: 'Note shown when more images are selected than the app reads in one scan. {max} is how many it reads, now 5.',
  },
  formats: {
    id: 'scanner.formats',
    defaultMessage: 'PNG, JPEG, WEBP, or GIF, up to {size}.',
    description: 'Note under the image to scan: the file formats and the largest file size the app reads. {size} is a file size with its unit, already written for the language, such as 32 MB.',
  },
  formatsNone: {
    id: 'scanner.formats.none',
    defaultMessage: 'PNG, JPEG, WEBP, or GIF, up to {size}. Vector graphics (SVG) can’t be scanned.',
    description: 'Note under the sample, while no image is selected: the file formats and the largest file size the app reads, and why selecting a vector graphic changes nothing. {size} is a file size with its unit, already written for the language, such as 32 MB.',
  },
  original: {
    id: 'scanner.original',
    defaultMessage: 'Scans the original image, without your crops, filters, or overlays.',
    description: 'Note under the selection explaining what part of the design is read.',
  },
  sampleAlt: {
    id: 'scanner.sample.alt',
    defaultMessage: 'Studio Dispatch packing label for field notebooks, with a QR code and a stock barcode.',
    description: 'Accessible description of the sample shown when no image is selected.',
  },
  profile: {
    id: 'scanner.profile',
    defaultMessage: 'Scan profile',
    description: 'Label of the control that chooses how thoroughly the image is read.',
  },
  profileHelp: {
    id: 'scanner.profile.help',
    defaultMessage: 'Full finds the most codes. Fast and Frame are quicker.',
    description: 'Help text under the profile control. Full, Fast and Frame are the names of its three options.',
  },
  profileFast: { id: 'scanner.profile.fast', defaultMessage: 'Fast', description: 'Name of the fast scanning profile.' },
  profileFrame: { id: 'scanner.profile.frame', defaultMessage: 'Frame', description: 'Name of the quickest scanning profile, which decodes without scoring.' },
  profileFull: { id: 'scanner.profile.full', defaultMessage: 'Full', description: 'Name of the most thorough scanning profile.' },
  expected: {
    id: 'scanner.expected',
    defaultMessage: 'Expected text',
    description: 'Label of an optional text field where the user types the text a code should hold.',
  },
  expectedHelp: {
    id: 'scanner.expected.help',
    defaultMessage: 'Each code is compared with this exact text.',
    description: 'Help text under the expected text field.',
  },
  scan: {
    id: 'scanner.scan',
    defaultMessage: '{count, plural, one {Scan selected image} other {Scan selected images}}',
    description: 'Main button that reads the images selected in the design. {count} is their number, which the button does not show.',
  },
  scanSample: {
    id: 'scanner.sample.scan',
    defaultMessage: 'Scan sample label',
    description: 'Main button when no image is selected: it reads the sample label shown in the panel.',
  },
  resultLabel: {
    id: 'scanner.result.label',
    defaultMessage: 'Scan result',
    description: 'Name of the result section for screen readers.',
  },
  scanning: {
    id: 'scanner.scanning',
    defaultMessage: '{total, plural, one {Scanning the image…} other {Scanning image {number} of #…}}',
    description: 'Status while a scan runs, such as: Scanning image 2 of 5… {number} is the position of the current image, {total} the number of images, shown as #.',
  },
  scanningHelp: {
    id: 'scanner.scanning.help',
    defaultMessage: '{seconds, plural, one {A large image can take up to # second.} other {A large image can take up to # seconds.}}',
    description: 'Note under the status of a running scan: how long it can last for each image. {seconds} is a number of seconds, now 20.',
  },
  progress: {
    id: 'scanner.progress',
    defaultMessage: 'Scan progress',
    description: 'Name of the progress bar for screen readers.',
  },
  cancel: {
    id: 'scanner.cancel',
    defaultMessage: 'Cancel scan',
    description: 'Button that stops the running scan.',
  },
  canceled: {
    id: 'scanner.canceled',
    defaultMessage: 'You canceled the scan. Start again when you’re ready.',
    description: 'Status after the user stopped a scan. Nothing from it is kept.',
  },
  found: {
    id: 'scanner.found',
    defaultMessage: '{count, plural, one {# code found} other {# codes found}}',
    description: 'Heading of the results after a scan that found codes. {count} is the number of QR codes and barcodes found.',
  },
  imagesScanned: {
    id: 'scanner.images.scanned',
    defaultMessage: '{total, plural, one {{scanned} of # image scanned} other {{scanned} of # images scanned}}',
    description: 'Line under the heading of the results when several images were selected, such as: 2 of 3 images scanned. {scanned} is how many were read, {total} how many were selected, shown as #.',
  },
  sampleHeading: {
    id: 'scanner.sample.heading',
    defaultMessage: 'Sample label · {format}, {size}',
    description: 'Line under the heading of the results for the sample label. {format} is a file format such as PNG, {size} a file size with its unit, already written for the language, such as 31 kB.',
  },
  selectedHeading: {
    id: 'scanner.selected.heading',
    defaultMessage: 'Selected image · {format}, {size}',
    description: 'Line under the heading of the results for the one selected image. {format} is a file format such as PNG, {size} a file size with its unit, already written for the language, such as 2.4 MB.',
  },
  imageHeading: {
    id: 'scanner.image.heading',
    defaultMessage: 'Image {number}',
    description: 'Heading above the results of one image when several were scanned. {number} is the position of the image, 1 for the first: it is not a count.',
  },
  imageFile: {
    id: 'scanner.image.file',
    defaultMessage: '{format}, {size}',
    description: 'Line under the heading of one image. {format} is a file format such as PNG, {size} a file size with its unit, already written for the language, such as 2.4 MB.',
  },
  detection: {
    id: 'scanner.detection',
    defaultMessage: '{format} · {kind}',
    description: 'Heading of one code found. {format} is a code format such as QR Code, {kind} the kind of its content such as Link.',
  },
  empty: {
    id: 'scanner.empty',
    defaultMessage: 'No QR code or barcode found',
    description: 'Heading when a scan finishes without detecting any codes.',
  },
  emptyRetry: {
    id: 'scanner.empty.retry',
    defaultMessage: 'Try the Full profile or select a clearer image.',
    description: 'Advice after an empty result with the Fast or Frame profile. Full is a profile name.',
  },
  emptyFull: {
    id: 'scanner.empty.full',
    defaultMessage: 'Select a clearer image that shows the entire code.',
    description: 'Advice if the most thorough scan already found no codes.',
  },
  emptyImage: {
    id: 'scanner.empty.image',
    defaultMessage: 'No code found in this image.',
    description: 'Line under the heading of one image without a code, when several images were scanned.',
  },
  inconclusive: {
    id: 'scanner.inconclusive',
    defaultMessage: 'The scan ran out of time. Try the Fast profile or a smaller image.',
    description: 'Message when the scan stopped at its time limit before it found a code. Fast is a profile name.',
  },
  inconclusiveFast: {
    id: 'scanner.inconclusive.fast',
    defaultMessage: 'The scan ran out of time. Try a smaller image.',
    description: 'Message when a quick scan stopped at its time limit before it found a code.',
  },
  incomplete: {
    id: 'scanner.incomplete',
    defaultMessage: 'The scan ran out of time, so some codes may be missing. Try a smaller image.',
    description: 'Message above the codes of an image whose scan stopped at its time limit.',
  },
  incompleteShort: {
    id: 'scanner.incomplete.short',
    defaultMessage: 'Some codes may be missing.',
    description: 'Line that stays after the user closed the message about an unfinished scan.',
  },
  kindUrl: { id: 'scanner.kind.url', defaultMessage: 'Link', description: 'Kind of content: a web address.' },
  kindWifi: { id: 'scanner.kind.wifi', defaultMessage: 'Wi-Fi network', description: 'Kind of content: Wi-Fi login details.' },
  kindEmail: { id: 'scanner.kind.email', defaultMessage: 'Email', description: 'Kind of content: an email address or message.' },
  kindSms: { id: 'scanner.kind.sms', defaultMessage: 'Text message', description: 'Kind of content: an SMS.' },
  kindTel: { id: 'scanner.kind.tel', defaultMessage: 'Phone number', description: 'Kind of content: a phone number.' },
  kindGeo: { id: 'scanner.kind.geo', defaultMessage: 'Location', description: 'Kind of content: map coordinates.' },
  kindGs1: { id: 'scanner.kind.gs1', defaultMessage: 'GS1 data', description: 'Kind of content: product data such as a product number. GS1 is a proper name.' },
  kindGs1DigitalLink: { id: 'scanner.kind.gs1_digital_link', defaultMessage: 'GS1 Digital Link', description: 'Kind of content: a GS1 Digital Link address. Proper name.' },
  kindMeCard: { id: 'scanner.kind.me_card', defaultMessage: 'Contact (MECARD)', description: 'Kind of content: a contact card in MECARD format.' },
  kindCrypto: { id: 'scanner.kind.crypto', defaultMessage: 'Payment address', description: 'Kind of content: a cryptocurrency payment address.' },
  kindVCard: { id: 'scanner.kind.v_card', defaultMessage: 'Contact (vCard)', description: 'Kind of content: a contact card in vCard format.' },
  kindVEvent: { id: 'scanner.kind.v_event', defaultMessage: 'Calendar event', description: 'Kind of content: a calendar event.' },
  kindText: { id: 'scanner.kind.text', defaultMessage: 'Text', description: 'Kind of content: plain text.' },
  hidden: {
    id: 'scanner.hidden',
    defaultMessage: '{count, plural, one {# hidden character is shown between ⟨ and ⟩.} other {# hidden characters are shown between ⟨ and ⟩.}}',
    description: 'Note under a decoded text that holds characters which cannot be seen. {count} is the number of these characters. Keep the signs ⟨ and ⟩.',
  },
  lossy: {
    id: 'scanner.lossy',
    defaultMessage: 'Part of this code isn’t text, so some characters may look wrong.',
    description: 'Note under a decoded text whose content could not all be read as text.',
  },
  matches: { id: 'scanner.matches', defaultMessage: 'Matches', description: 'Badge: the decoded text equals the expected text.' },
  differs: { id: 'scanner.differs', defaultMessage: 'Differs', description: 'Badge: the decoded text is not the expected text.' },
  untrusted: {
    id: 'scanner.untrusted',
    defaultMessage: 'Check links before you use them. This app shows them as text and never opens them.',
    description: 'Note under the results when a code holds a link.',
  },
  report: {
    id: 'scanner.report',
    defaultMessage: 'Full report',
    description: 'Button that shows or hides the technical report of the scan.',
  },
  reportImage: {
    id: 'scanner.report.image',
    defaultMessage: 'Full report, image {number}',
    description: 'Button that shows or hides the technical report of one image when several were scanned. {number} is the position of the image, 1 for the first: it is not a count.',
  },
  noneScanned: {
    id: 'scanner.none_scanned',
    defaultMessage: 'We couldn’t scan these images',
    description: 'Heading when several images were selected and none could be read. Each one has its own message below.',
  },
  notScanned: {
    id: 'scanner.not_scanned',
    defaultMessage: 'This image wasn’t scanned.',
    description: 'Line that stays after the user closed the message about an image that could not be read.',
  },
  errorNoSelection: {
    id: 'scanner.error.no_selection',
    defaultMessage: 'Select an image in your design, then scan it.',
    description: 'Message when a scan starts without an image selected.',
  },
  errorSelection: {
    id: 'scanner.error.selection',
    defaultMessage: 'We couldn’t get this image from your design. Select it again, then try again.',
    description: 'Message when Canva could not give the selected image.',
  },
  errorNetwork: {
    id: 'scanner.error.network',
    defaultMessage: 'The image didn’t finish downloading. Check your connection, then try again.',
    description: 'Message when the image download failed.',
  },
  errorHttp: {
    id: 'scanner.error.http',
    defaultMessage: 'We couldn’t download this image. Select it again, then try again.',
    description: 'Message when Canva’s storage did not return the image file.',
  },
  errorTooLarge: {
    id: 'scanner.error.too_large',
    defaultMessage: 'This image is larger than {size}. Choose a smaller one.',
    description: 'Message for an image file that is too large. {size} is a file size with its unit, already written for the language, such as 32 MB.',
  },
  errorUnsupported: {
    id: 'scanner.error.unsupported',
    defaultMessage: 'This app can’t read {format} images. Choose a PNG, JPEG, WEBP, or GIF image.',
    description: 'Message for an image format the scanner cannot read. {format} is a short format name such as SVG.',
  },
  errorUnknown: {
    id: 'scanner.error.unknown',
    defaultMessage: 'This app can’t read this file. Choose a PNG, JPEG, WEBP, or GIF image.',
    description: 'Message for a file whose format is not known.',
  },
  errorScan: {
    id: 'scanner.error.scan',
    defaultMessage: 'We couldn’t open this image. It may be damaged, so try another one.',
    description: 'Message when the scanner cannot open an image file.',
  },
  errorEngine: {
    id: 'scanner.error.engine',
    defaultMessage: 'The scanner didn’t start. Scan again, or reload the app.',
    description: 'Message when the scanning engine cannot load. Scanning again also starts it again.',
  },
  about: {
    id: 'scanner.about',
    defaultMessage: 'QR Barcode Scanner · {version}. Images are scanned in your browser.',
    description: 'Footer. Keep the app name QR Barcode Scanner unchanged. {version} is a version number.',
  },
});

export const KIND_MESSAGES = {
  url: messages.kindUrl,
  wifi: messages.kindWifi,
  email: messages.kindEmail,
  sms: messages.kindSms,
  tel: messages.kindTel,
  geo: messages.kindGeo,
  gs1: messages.kindGs1,
  gs1_digital_link: messages.kindGs1DigitalLink,
  me_card: messages.kindMeCard,
  crypto: messages.kindCrypto,
  v_card: messages.kindVCard,
  v_event: messages.kindVEvent,
  text: messages.kindText,
};
