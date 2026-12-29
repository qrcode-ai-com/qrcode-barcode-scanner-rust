# n8n template library · the packed order check, with built-in nodes

**[Check packed orders](https://n8n.io/workflows/26220-check-packed-orders-from-qr-and-barcodes-with-a-self-hosted-scanner-and-email/)** is in the n8n template library since 29 December 2026. This page holds the file that n8n approved, the texts that go with it, and how both were checked. The workflow uses only n8n's own nodes. It calls the scanner's [HTTP service](../../../../distribution/http/README.md), which runs next to n8n.

| File | sha256 |
|---|---|
| [packed-order-check.json](packed-order-check.json) | `c06df2a569ff3b3a174fae76a65d967bf40ee41bc1cf7f6629d800870d846019` |

![The canvas of the workflow in n8n](../../../../docs/assets/n8n/packed-order-check.png)

## Change it

1. Sign in to the [Creator portal](https://creators.n8n.io/login), open the card of the template and choose **Implement changes**. A different workflow needs a new entry: an update keeps the title of the earlier one.
2. Upload `packed-order-check.json`, with its new sha256 in the table above.
3. The portal [writes the title and the description itself](https://docs.n8n.io/contribute/create-templates), in fields for the overview, how it works, the setup, the requirements, the changes to make and further information. Read them against the texts below, and correct them. The links of **Read more** go in the last field: they are not on the canvas. There is no field for a picture or for the reviewer.
4. Submit, then wait for the email. A new creator can have [one template in review at a time](https://docs.n8n.io/contribute/create-templates).

Only the texts changed? **Edit description**, in the menu of the card, saves them at once, without a new review.

## Title

Check packed orders from QR and barcodes with a self-hosted scanner and email

## Description

### Who this is for

Warehouses, online shops and print teams that pack by hand and want to catch a wrong item before the parcel is closed. The packer needs a phone. Nobody needs a scanner gun.

### What it does

The packer opens a form, types the order number and photographs the labels in the parcel. The workflow reads every QR code and barcode, compares them with the order and answers on the same page.

- **Right.** The page is green. The packer closes the parcel.
- **Missing label, wrong number of labels, or wrong code.** The page is red and names the item. When another order has the wrong code, it says what the item is. The team gets one email with the photos and the exact difference.
- **Photo to take again.** The page is amber. A blurred photo, a photo without a code and a file that is not an image never count as a passed check.
- **Scanner problem.** If the scanner is stopped, busy or too slow, the order is reported as not checked.

A code can be correct and still unknown, such as a web address printed on every box. The email holds a link to a second form where a person says "ignore it" or "count it as this item". The next check knows it. A code of the order list can never be ignored by mistake.

Every check is written to a data table. At 17:00 the team gets a summary: orders checked, orders still open, orders that nobody checked, and what went wrong.

### Set it up

You need a self-hosted n8n and a mailbox that n8n can send from.

1. **Start the scanner** on the Docker network of your n8n, under the name `label-scanner`. Publish no port: it has no password, and only n8n needs to reach it.

```sh
docker run -d --restart unless-stopped --name label-scanner --network YOUR_N8N_NETWORK \
  --read-only --cap-drop ALL --security-opt no-new-privileges \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner-http@sha256:43138f35672c016399a22dcdba1b6ce80a9a7019984658bcf1810b29c3dbbff1
```

   This image is version 0.1.9. `docker network ls` shows the name of your network. With Docker Compose, add the image as a service named `label-scanner` in the file that runs n8n. A scan has 4 seconds. If the page says that a scan took too long, your machine is slow: add `-e QRSCAN_HTTP_BUDGET_SCALE=4` to give it 16.
2. **Create the tables.** Execute **Start the setup**. It creates three data tables and the example order 1042.
3. **Enter your addresses**, the team and the sender, in **Set the scanner and emails** and **Set the summary emails**. Connect an SMTP credential to **Email the problem to the team** and **Email the daily summary**.
4. **Publish**, open the production URL of **Receive photos from the packer** on the phone, sign in to n8n and allow access.
5. **Try it.** Send order 1042 with this [sample picture of a parcel](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/39d9229cccc81993891447d762fe3dbad0ac03f8/docs/assets/n8n/parcel.jpg). Its barcode is right. Its QR code holds a web address, which is reported as a wrong code. Follow the link in the email, choose **Ignore it on every parcel**, and send the picture again: the order is right.

Then load your own orders with the form of **Receive a CSV file of orders**: one row per code, with the columns `order_number`, `item`, `code` and `quantity`. A line with an error leaves its whole order out, and the page says why.

### Make it yours

- Fill `label_check_orders` from your shop or your ERP in place of the file.
- Add `?order_number=1042` to the address of the form to fill in the order. A QR code on the packing slip can hold that address.
- Give phones without an n8n account a Basic Auth credential, in the **Authentication** setting of the form.
- Replace the two email nodes by Slack, Microsoft Teams or Telegram.
- Print teams can use the job number as the order and the codes of the artwork as its lines.

### What it does not do

- It checks labels, not the goods behind them.
- A label that nobody photographs is reported as missing. The same label in two photos counts twice.
- The photos are numbered by file name, because n8n does not keep the order in which they were chosen. The page names the file of each photo, and the email shows the picture under its number.
- A photo can hold up to 16 different codes. When the scanner is not sure how many copies of one code a photo shows, the page asks the packer to count them by hand.
- It reads JPEG, PNG, WebP and GIF. Photos larger than 3000 pixels are made smaller first.
- The text of a code is only compared and shown. The workflow opens no decoded address and runs no decoded text.
- n8n keeps the photos with its executions for as long as your n8n is set to keep them.

### Read more

- QR code scanner: [online](https://qrcode-ai.com/en-US/qr-code-scanner), [in n8n](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/n8n), [app](https://qrcode-ai.com/en-US/qr-code-scanner/app)
- Barcode scanner: [online](https://qrcode-ai.com/en-US/barcode-scanner), [in n8n](https://qrcode-ai.com/en-US/barcode-scanner/integrations/n8n), [app](https://qrcode-ai.com/en-US/barcode-scanner/app)
- Make the codes to print: [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator), [QR code for a link](https://qrcode-ai.com/en-US/qr-code-generator/link), [barcode generator](https://qrcode-ai.com/en-US/barcode-generator), [Code 128 generator](https://qrcode-ai.com/en-US/barcode-generator/code-128)

The scanner is [open source](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust), published by [QR Code AI](https://qrcode-ai.com/en-US).

## Note sent to the reviewer

This replaces two earlier submissions: one used a community node, and one was too basic. It uses only built-in nodes and one credential, SMTP. It needs one resource outside n8n, a scanner in a public Docker image, and the first setup step is the command that starts it. The three data tables and an example order are created by the first row of the canvas. The last setup step tries a wrong code, the correction and a right order with one public test image. The canvas has one yellow note, eight white sections, and three white notes with pictures of a real run: what the packer sees, how a file of orders is loaded, and the emails that the team gets. Every node stands on one grid, each of the five ways to start has its own row, and the four steps of a check are numbered from left to right. Tested on n8n 3.7.6 and 2.50.20: no note, node, name or line covers a text, and no line crosses another.

## How it was checked

The [n8n template job](../../../../.github/workflows/integration-n8n-template.yml) follows the setup above in n8n 3.7.6 and 2.50.20 with the scanner image named above, in a browser the size of a phone. It compares the page, the email, the log and the branches of each check with exact values: a wrong code, the label of another order, two codes in one photo, a blank image, a file that is not an image, a missing label, a wrong number of labels, an unknown order, a 24 megapixel photo, a scan that takes too long, a stopped scanner and a stopped mail server. It teaches three codes, tries three lessons that must be refused, and reads the daily summary with and without checks. The node's test suite runs the workflow's own code on real reports and on hostile text.

It also measures the canvas as each version draws it: no note, node, name or line covers a text, and no line crosses another. The workflow was not tried with a physical phone, with n8n Cloud, or with Slack, Microsoft Teams or Telegram in place of email.

## What n8n asks for

The workflow follows n8n's pages on [submissions](https://docs.n8n.io/contribute/create-templates/submission-guidelines), [sticky notes](https://docs.n8n.io/contribute/create-templates/sticky-note-guidelines) and [ideas](https://docs.n8n.io/contribute/create-templates/workflow-template-ideas), read on 22 December 2026, and the video that its reviewers send, [Visual guidelines](https://www.youtube.com/watch?v=RScKsGfrhs4), watched on 26 December 2026: a wide yellow note with numbered steps and boxes to tick, white sections with a title and one or two sentences, and little text.
