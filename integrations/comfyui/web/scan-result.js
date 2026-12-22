// Shows the result of a scan on the node itself, in a read-only box under its settings.
//
// ComfyUI keeps the text a node returns for display, but draws it only for its own preview nodes:
// without this file the graph shows nothing after a run. The text goes in as a form value, never
// as HTML, because a decoded text can hold anything. The box is not saved with the workflow and
// sends nothing to the server.
import { app } from "../../scripts/app.js";

const NODE = "QRCodeAIScanCodes";

app.registerExtension({
  name: "qrcode-ai.scan-result",
  nodeCreated(node) {
    if ((node.comfyClass ?? node.constructor?.comfyClass) !== NODE) return;
    const box = document.createElement("textarea");
    box.className = "comfy-multiline-input";
    box.readOnly = true;
    box.placeholder = "Run the workflow. The decoded texts appear here.";
    box.setAttribute("aria-label", "Scan result");
    const widget = node.addDOMWidget("result", "scan-result", box, {
      serialize: false,
      getValue: () => box.value,
      setValue: (value) => { box.value = value ?? ""; },
      getMinHeight: () => 84,
    });
    widget.serialize = false;
    const onExecuted = node.onExecuted;
    node.onExecuted = function (output, ...rest) {
      onExecuted?.call(this, output, ...rest);
      box.value = (output?.text ?? []).join("\n");
    };
  },
});
