# Replicate model page

The field values, the text and the steps for `https://replicate.com/qrcode-ai-com/qrcode-barcode-scanner`. The model does not exist yet: the page answered 404 on 23 December 2026.

The text of the page is [PAGE.md](PAGE.md). The engine repository holds no Replicate token, and no workflow pushes the model.

## Fields

| Field | Value |
|---|---|
| Owner | `qrcode-ai-com`, an organization |
| Name | `qrcode-barcode-scanner` |
| Visibility | Public |
| Hardware | CPU (SKU `cpu`) |
| Description | `Read every QR code and barcode in an image: format, text, raw bytes and position, as JSON. Open source.` |
| GitHub URL | `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/integrations/replicate` |
| License URL | `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/replicate/LICENSE-NOTES.md` |
| Cover image | `https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-light.jpg` |
| Paper URL, weights URL | empty |

## Steps for the owner in person

1. **Organization.** Sign in at `https://replicate.com`, open the account menu and create the organization `qrcode-ai-com`. The model address needs this exact name.
2. **Billing.** Switch to the organization, open `https://replicate.com/account/billing` and add a card or prepaid credit.

What it costs, read on the [pricing](https://replicate.com/pricing) page on 23 December 2026: CPU time is $0.000100 per second. On a public model each caller pays for their own predictions. The owner pays for the example below, about a hundredth of a cent.

## Steps in a signed-in session

3. **Create the model.** Open `https://replicate.com/create`, choose the owner, name, visibility and hardware of the table, and create it.
4. **Install Cog 0.23.1**, with Docker running. On an Apple Silicon Mac:

   ```sh
   curl --fail --location --output cog https://github.com/replicate/cog/releases/download/v0.23.1/cog_Darwin_arm64
   echo "fb9ec95bbf7ac47960f9323ef2f5f6aa3f13f3dea4653093bec4f31103752d3f  cog" | shasum -a 256 --check
   chmod +x cog && sudo mv cog /usr/local/bin/cog
   ```

   On Linux x86_64 the file is `cog_Linux_x86_64`, SHA-256 `c6bf4f89278609b4fcde28a59808bd2b51b559022a9178b08492c910d9dc115d`.
5. **Log in** with `cog login`. It opens `https://replicate.com/auth/token`; paste the token in the prompt. It stays in Docker's credential store, never in the checkout.
6. **Push**, from a clean checkout of the merged `main`:

   ```sh
   cd integrations/replicate
   cog push r8.im/qrcode-ai-com/qrcode-barcode-scanner --json > "$HOME/replicate-push.json"
   ```

7. **Fill the page** from the same checkout, with the token in `REPLICATE_API_TOKEN`. This sends the description, the links and `PAGE.md` with the commit of the push:

   ```sh
   python3 - "$(git rev-parse HEAD)" > "$HOME/replicate-page.json" <<'EOF'
   import json, pathlib, sys
   source = "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust"
   print(json.dumps({
       "description": "Read every QR code and barcode in an image: format, text, raw bytes and position, as JSON. Open source.",
       "readme": pathlib.Path("PAGE.md").read_text().replace("<commit>", sys.argv[1]),
       "github_url": f"{source}/tree/main/integrations/replicate",
       "license_url": f"{source}/blob/main/integrations/replicate/LICENSE-NOTES.md",
   }))
   EOF
   curl --fail --silent --request PATCH --header "Authorization: Bearer $REPLICATE_API_TOKEN" \
     --header "Content-Type: application/json" --data @"$HOME/replicate-page.json" \
     https://api.replicate.com/v1/models/qrcode-ai-com/qrcode-barcode-scanner
   ```

   The API has no field for the cover image: paste its address in the model's **Settings**.
8. **Example.** Run this input on the page's form, then keep the prediction as the model's example:

   ```json
   {
     "image": "https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg",
     "profile": "full",
     "budget_ms": 0
   }
   ```

   Its report must hold the five codes of the table in `PAGE.md`, with the exact texts, and `versions.scanner` `0.14.2`.

## Check that it is public

Signed out:

```sh
curl --silent --output /dev/null --write-out '%{http_code}\n' https://replicate.com/qrcode-ai-com/qrcode-barcode-scanner
```

It prints `200`. In a private window the page shows the text of `PAGE.md`, its links, and the example with the five values.

With the token, the version, its inputs and Cog's version:

```sh
curl --fail --silent --header "Authorization: Bearer $REPLICATE_API_TOKEN" \
  https://api.replicate.com/v1/models/qrcode-ai-com/qrcode-barcode-scanner | python3 -c '
import json, sys
model = json.load(sys.stdin)
version = model["latest_version"]
fields = version["openapi_schema"]["components"]["schemas"]["Input"]["properties"]
assert model["visibility"] == "public" and set(fields) == {"image", "profile", "budget_ms"}
print(version["id"], version["cog_version"], version["created_at"])'
```

The version id must be the one in `replicate-push.json`, and Cog's version `0.23.1`.

For the acceptance receipt, run the [sample picture of a parcel](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg), whose label holds a QR code and a Code 128 barcode, with the profiles `fast`, `frame` and `full`, save each `output` as `fast.json`, `frame.json` and `full.json`, then:

```sh
python3 scripts/destination-acceptance.py reports --kind server \
  --produced-by "Replicate prediction, version <version id>" \
  --fast fast.json --frame frame.json --full full.json \
  --destination "Replicate model qrcode-ai-com/qrcode-barcode-scanner" --version 0.14.2 \
  --url https://replicate.com/qrcode-ai-com/qrcode-barcode-scanner \
  --identifier "r8.im/qrcode-ai-com/qrcode-barcode-scanner:<version id>" \
  --receipt acceptance-replicate-live.json
python3 scripts/destination-acceptance.py removed --not-applicable --receipt acceptance-replicate-live.json
python3 scripts/destination-acceptance.py check acceptance-replicate-live.json
```

After that, the README of this folder gets the page's address in place of the sentence that says the model is not on Replicate yet.
