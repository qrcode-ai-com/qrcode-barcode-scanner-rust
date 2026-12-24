// Shows the result of a scan on the node itself, in a read-only box under its settings.
//
// ComfyUI keeps the text a node returns for display, but draws it only for its own preview nodes:
// without this file the graph shows nothing after a run. The text goes in as a form value, never
// as HTML, because a decoded text can hold anything. The box is not saved with the workflow and
// sends nothing to the server.
//
// ComfyUI translates the names and tooltips of the node from locales/, but not the texts of a
// script: the hint and the name of the box are here, in the same languages. The lines of a result
// are the same in every language.
import { app } from "../../scripts/app.js";

const NODE = "QRCodeAIScanCodes";

// For each language of ComfyUI: the hint in the empty box, then the name a screen reader gives it.
const TEXTS = {
  "en": ["Run the workflow. The decoded texts appear here.", "Scan result"],
  "zh": ["运行工作流后，读取到的文本会显示在这里。", "扫描结果"],
  "zh-TW": ["執行工作流程後，讀取到的文字會顯示在這裡。", "掃描結果"],
  "fr": ["Exécutez le workflow. Les textes lus s’affichent ici.", "Résultat du scan"],
  "ko": ["워크플로를 실행하면 읽은 텍스트가 여기에 표시됩니다.", "스캔 결과"],
  "ru": ["Запустите рабочий процесс. Прочитанные тексты появятся здесь.", "Результат сканирования"],
  "es": ["Ejecuta el flujo de trabajo. Los textos leídos aparecen aquí.", "Resultado del escaneo"],
  "ja": ["ワークフローを実行すると、読み取ったテキストがここに表示されます。", "スキャン結果"],
  "ar": ["شغّل سير العمل، وستظهر النصوص المقروءة هنا.", "نتيجة المسح"],
  "de": ["Führen Sie den Workflow aus. Die gelesenen Texte erscheinen hier.", "Scan-Ergebnis"],
  "he": ["הריצו את תהליך העבודה, והטקסטים שנקראו יופיעו כאן.", "תוצאת הסריקה"],
  "it": ["Esegui il workflow. I testi letti compaiono qui.", "Risultato della scansione"],
  "fa": ["workflow را اجرا کنید تا متن‌های خوانده‌شده اینجا نشان داده شوند.", "نتیجهٔ اسکن"],
  "pt-BR": ["Execute o fluxo de trabalho. Os textos lidos aparecem aqui.", "Resultado da leitura"],
  "tr": ["İş akışını çalıştırın. Okunan metinler burada görünür.", "Tarama sonucu"]
};
const RIGHT_TO_LEFT = ["ar", "he", "fa"];

function language() {
  const locale = app.extensionManager?.setting?.get("Comfy.Locale");
  return Object.hasOwn(TEXTS, locale ?? "") ? locale : "en";
}

app.registerExtension({
  name: "qrcode-ai.scan-result",
  nodeCreated(node) {
    if ((node.comfyClass ?? node.constructor?.comfyClass) !== NODE) return;
    const box = document.createElement("textarea");
    box.className = "comfy-multiline-input";
    box.readOnly = true;
    const locale = language();
    const [hint, label] = TEXTS[locale];
    box.placeholder = hint;
    box.setAttribute("aria-label", label);
    const show = (value) => {
      box.value = value ?? "";
      box.dir = !box.value && RIGHT_TO_LEFT.includes(locale) ? "rtl" : "ltr";
    };
    show("");
    const widget = node.addDOMWidget("result", "scan-result", box, {
      serialize: false,
      getValue: () => box.value,
      setValue: show,
      getMinHeight: () => 84,
    });
    widget.serialize = false;
    const onExecuted = node.onExecuted;
    node.onExecuted = function (output, ...rest) {
      onExecuted?.call(this, output, ...rest);
      show((output?.text ?? []).join("\n"));
    };
  },
});
