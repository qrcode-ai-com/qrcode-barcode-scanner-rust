# QR Code 掃描器與條碼掃描器

這個節點會讀取圖片中的所有 QR Code 與條碼，並告訴您圖片是否包含預期的文字。掃描在您自己的電腦上完成，節點絕不會開啟讀取到的網址。

## 檢查包裹標籤

![從上方俯視綠色桌面上的灰綠色包裹：白色標籤上有深綠色 QR Code 和一條長長的條碼](QRCodeAIScanCodes/zh-TW.webp)

1. 在 GitHub 上開啟[包裹範例圖片](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/zh-tw/parcel.jpg)，用 **Download raw file** 儲存，然後在**載入圖片**節點中選擇它。
2. 將**載入圖片**連接到這個節點。**掃描設定檔**保持 `fast`，並在**預期文字**（`expected_text`）中填寫 `STOCK-4827`。
3. 按一下**執行**。節點會顯示下面兩行：

```text
image 1: 2 found: qr_code 'https://qrcode-ai.com/zh-TW', code128 'STOCK-4827'
expected 'STOCK-4827': found
```

這兩行在所有語言中都一樣，意思是讀取到兩個碼，並且找到了預期文字。把最後一位數字改成 8，再執行一次：條碼仍然讀得到，但最後一行會以 `not found`（找不到）結尾。

## 輸入與輸出

括號中是 API 使用的名稱。

- **圖片**（`image`）<br>一張圖片或一個批次。
- **掃描設定檔**（`profile`）<br>`fast` 適合大多數圖片，`full` 適合藝術 QR Code，`frame` 只讀取不評分。
- **時限（毫秒）**（`budget_ms`）<br>每張圖片最多可用的時間。0 表示不限時。
- **預期文字**（`expected_text`）<br>選填。每張圖片都應包含的確切文字。
- **讀取的文字**（`texts`）<br>每行一筆文字，依批次順序排列。
- **JSON 報告**（`report_json`）<br>每張圖片的完整報告。
- **是否相符**（`matches`）<br>每張圖片都包含預期文字時為 `true`。未填寫預期文字時，每張圖片有一個碼即可。
- **碼的數量**（`count`）<br>所有圖片的總數。

## 修圖後檢查 QR Code

1. 載入一張含有 QR Code 的圖片，**預期文字**留空。
2. 執行，然後將節點上顯示的網址複製到**預期文字**。
3. 連接修改後的圖片，再執行一次。藝術 QR Code 請選擇 `full`。

## 結果和預期不同時

- **`no code found`**：沒有讀取到任何碼。請使用原始尺寸的圖片，並保留碼周圍的淺色邊界。
- **`not found`**：沒有任何碼的內容與預期文字完全相同。請逐字比對，包括大寫字母與網址結尾的斜線。
- **`missing from image 2`**：在一個批次中，每張圖片都必須包含預期文字。節點會列出缺少該文字的圖片編號。

## 指南與其他工具

想用已知的內容測試，可以[製作 QR Code](https://qrcode-ai.com/zh-TW/QR-Code%E7%94%A2%E7%94%9F%E5%99%A8)，或使用[條碼產生器](https://qrcode-ai.com/zh-TW/%E6%A2%9D%E7%A2%BC%E7%94%A2%E7%94%9F%E5%99%A8)。想檢查匯出的圖片，請開啟[線上 QR Code 掃描器](https://qrcode-ai.com/zh-TW/qr-code-%E6%8E%83%E6%8F%8F%E5%99%A8)或[線上條碼掃描器](https://qrcode-ai.com/zh-TW/%E6%A2%9D%E7%A2%BC%E6%8E%83%E6%8F%8F%E5%99%A8)。在手機上，[QR Code 掃描器 App](https://qrcode-ai.com/zh-TW/qr-code-%E6%8E%83%E6%8F%8F%E5%99%A8/app) 與[條碼掃描器 App](https://qrcode-ai.com/zh-TW/%E6%A2%9D%E7%A2%BC%E6%8E%83%E6%8F%8F%E5%99%A8/app) 離線也能使用。

想進一步了解這個節點，請看兩篇指南：[ComfyUI QR Code 掃描器節點](https://qrcode-ai.com/zh-TW/qr-code-%E6%8E%83%E6%8F%8F%E5%99%A8/integrations/comfyui)和[ComfyUI 條碼掃描器節點](https://qrcode-ai.com/zh-TW/%E6%A2%9D%E7%A2%BC%E6%8E%83%E6%8F%8F%E5%99%A8/integrations/comfyui)，內容包括安裝、範例與常見問題。這個節點由 [QR Code AI](https://qrcode-ai.com/zh-TW) 製作。
