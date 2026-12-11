// SPDX-License-Identifier: MIT
import assert from "node:assert/strict";

/**
 * Check the installed runtime's grant independently from this bundle's own MIT source. From 0.13.0
 * the engine is `MIT AND Apache-2.0`: its LICENSE keeps the MIT text, and the package also carries
 * LICENSE-APACHE-2.0 and the GS1 NOTICE, passed as `extras` ({ apache, notice }, file texts or undefined).
 */
export function assertRuntimeLicense(metadata, installedText, bundledText, extras = {}) {
  assert.equal(metadata.name, "@qrcode-ai-com/qrcode-barcode-scanner", "Unexpected engine package");
  assert.ok(["MIT", "MIT AND Apache-2.0", "AGPL-3.0-or-later"].includes(metadata.license), "Unsupported engine license: inspect the exact package before updating this bundle");
  const mitGrant = metadata.license !== "AGPL-3.0-or-later";
  const agrees = (text) => {
    if (typeof text !== "string") return false;
    const mit = /^\s*MIT License\s*\n/.test(text) && text.includes("Permission is hereby granted, free of charge")
      && text.includes("The above copyright notice and this permission notice shall be included");
    const agpl = /^\s*GNU AFFERO GENERAL PUBLIC LICENSE\s*\n\s*Version 3, 19 November 2007/.test(text);
    return mitGrant ? mit && !text.includes("GNU AFFERO GENERAL PUBLIC LICENSE")
      : agpl && !text.includes("Permission is hereby granted, free of charge");
  };
  assert.ok(agrees(installedText), `The installed engine license does not match ${metadata.license}`);
  assert.ok(agrees(bundledText), `The bundled engine notice does not match ${metadata.license}; rebuild and qualify the bundle before use`);
  if (metadata.license === "MIT AND Apache-2.0") {
    const { apache, notice } = extras;
    assert.ok(typeof apache === "string" && /^\s*Apache License\s*\n\s*Version 2\.0, January 2004/.test(apache),
      "The installed engine does not carry the Apache-2.0 text its license names");
    assert.ok(typeof notice === "string" && notice.includes("GS1") && notice.includes("Apache License, Version 2.0"),
      "The installed engine does not carry the GS1 NOTICE its Apache-2.0 part requires");
  }
}
