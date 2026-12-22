# Streamlit Community Cloud listing · QR Code & Barcode Scanner

The app is not online yet. It needs a Streamlit account, which accepts Streamlit's terms.

## Two decisions first

1. **Samples only, or uploads too.** Streamlit's
   [terms of use](https://streamlit.io/terms-of-use) allow an app that processes personal data
   only for personal and non-commercial purposes, and forbid financial, health and other sensitive
   personal data. Codes on contact cards, tickets and boarding passes hold such data.
   Recommended: **samples only**. The page then sends visitors with their own image to the online
   scanners. The **Secrets** field below makes that choice; leave it empty to accept uploads.
2. **Which GitHub account connects.** Streamlit asks for access to the repository and for the
   right to manage its public keys. Read the scopes on GitHub's screen. If they can write to
   `qrcode-ai-com`, deploy from a fork under an account that holds no release rights instead: the
   app needs nothing from the main repository. Never grant private repositories.

## Values

| Field | Value |
| --- | --- |
| Repository | `qrcode-ai-com/qrcode-barcode-scanner-rust`, or the fork |
| Branch | `main` |
| Main file path | `examples/streamlit/streamlit_app.py` |
| App URL | `qrcode-barcode-scanner` |
| Python version | `3.12` |
| Secrets, for samples only | `QRSCAN_SAMPLE_ONLY = "1"` |
| Sharing | public |

Title of the app, if a form asks: `QR code and barcode scanner`. Description:

```text
Read every QR code and barcode in an image with the open-source QR Code & Barcode Scanner. Pick a sample: each code is listed with its format and exact text, and outlined on the image. The full JSON report can be downloaded.
```

Picture: [`media/app-sample-scan.png`](media/app-sample-scan.png).

## Click by click

1. Open <https://share.streamlit.io/>, choose **Continue to sign-in**, and sign in with an emailed
   code, Google or GitHub. Read the terms, fill in the account form, then **Continue**.
2. **Workspaces**, then **Connect GitHub account**. Read the scopes, then **Authorize streamlit**.
3. **Create app**, then **Yup, I have an app**. Fill in the first four values of the table.
4. **Advanced settings**: Python 3.12, paste the secret, **Save**, then **Deploy**.

The Python version cannot change later without deleting the app.

## Check it, signed out

Open <https://qrcode-barcode-scanner.streamlit.app> in a private window. If it sleeps, press
**Yes, get this app back up!**

- The first screen shows `https://qrc-ai.com/76xMa` and `STOCK-4827`, and no yellow warning.
- **Wi-Fi QR code** shows `WIFI:T:WPA;S:QRCodeAI Guest;P:sunrise2027;;` and **Product barcode** shows
  `9506000134352`.
- The note under the result names version `0.14.0`.
- With the secret set, there is no **Upload an image**.
- The pictures and the nine assistant badges load.

Then add this badge under the title of [README.md](README.md), with the address the app received:

```markdown
[![Open in Streamlit](https://static.streamlit.io/badges/streamlit_badge_black_white.svg)](https://qrcode-barcode-scanner.streamlit.app)
```

## Later

Community Cloud follows the branch: after a new engine version is merged in `requirements.txt`, the
app updates. A fork must be synchronized first. An app with no visitor for 12 hours sleeps until
someone wakes it. To remove it: the **⋮** menu beside the app, then **Delete**. Then revoke Streamlit
in GitHub's settings.

The terms and the deployment pages were read on 21 November 2026. Read the terms again on the day.
