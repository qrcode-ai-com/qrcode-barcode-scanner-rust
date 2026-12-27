# Dify 二维码和条形码扫描器

在 Dify 工作流或智能体中识别图片里的二维码和条形码。插件只有一个工具：把用户上传的图片交给它，下一步就能得到每个码的文本。扫描在你的 Dify 插件运行环境中完成，不需要模型，不需要 API 密钥，也不会把图片上传到其他服务。

![从上方看到的市场货摊，以及扫描器在图片中识别出的五个码：香蒜酱标签上的二维码、罗勒卡片上的 Data Matrix、收据上的 Aztec 码和 Code 128，以及青柠贴纸上的 EAN-13](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-light.jpg?v=49a6a7bb0f1f)

## 安装

在 Dify 中打开**插件 › Marketplace**，搜索 **QR Code & Barcode Scanner**，然后点击**安装**。插件页面在 [Dify Marketplace](https://marketplace.dify.ai/plugin/qrcode-ai-com/qrcode-barcode-scanner)。插件不需要任何凭证。

## 用已知结果试一次

1. 新建一个带图片输入的工作流，添加工具**扫描二维码和条形码**。
2. 把图片传给**图片**参数，用[上图的无标注原图](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg)运行工作流。

工具返回：

```text
Found 5 codes. qr_code: https://qrcode-ai.com; data_matrix: CRATE-07; aztec: PAID 14.50; ean13: 2400612002405; code128: 48120612
```

也可以直接使用现成的模板 [Read QR Codes and Barcodes from an Image](https://marketplace.dify.ai/template/qrcode-ai-com/4b5e580b-1590-40a2-b492-7f851421ec07)。

想用自己的内容测试，可以先用[二维码生成器](https://qrcode-ai.com/zh-CN/%E4%BA%8C%E7%BB%B4%E7%A0%81%E7%94%9F%E6%88%90%E5%99%A8)或[条形码生成器](https://qrcode-ai.com/zh-CN/tiao-xing-ma-sheng-cheng-qi)做一个码，再比较工具返回的文本。

## 输入和输出

| 输入 | 说明 |
| --- | --- |
| `image` | 一个 PNG、JPEG、WebP 或 GIF 文件。在智能体中，由模型传入用户上传的图片。 |
| `profile` | 默认 `fast`。`full` 搜索最深入，并给出二维码质量评分，适合艺术二维码。`frame` 只识别，不评分。 |
| `budget_ms` | 时间上限，0 到 60000 毫秒。默认 0，表示不限时。 |

| 输出 | 说明 |
| --- | --- |
| `texts` | 每个码的文本。 |
| `count` | 找到的码的数量。没有码的图片返回 0，这是正常结果。 |
| `complete` | 时间上限提前结束扫描时为 false，此时请提高 `budget_ms`。 |
| `text` 和 `json` | 一行摘要，以及包含格式和位置的完整报告。 |

![阳光下咖啡馆桌上的一杯咖啡和一个可颂，图中没有码](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/objects/coffee-without-code.jpg?v=3f8d2d4cf293)

这张图片里没有码，所以工具返回 `No QR code or barcode found.`，`count` 为 0。

## 没有结果，或者工具报错

- 图中有码但没有识别到：把 `profile` 设为 `full`，或换一张更近、更清晰的照片。
- `[QRS-001]`：文件不是图片，或者已损坏。
- `[QRS-002]`：图片有一边超过 4096 像素，请先缩小。
- `Invalid file URL`，后面是 `Request URL is missing an 'http://' or 'https://' protocol`：你自托管的 Dify 没有给出图片的地址。如果 Dify 运行在 Docker 中，请在 `docker/.env` 中加入一行 `INTERNAL_FILES_URL=http://api:5001`，然后在该文件夹中运行 `docker compose up -d`（已在 Dify 1.21.1 上测试）。[`INTERNAL_FILES_URL`](https://docs.dify.ai/zh/self-host/deploy/configuration/environments#internal_files_url) 是 Dify 各服务之间使用的地址。只在 [`FILES_URL`](https://docs.dify.ai/zh/self-host/deploy/configuration/environments#files_url) 中填写 Dify 的地址也可以，但 Dify 还会用它生成给浏览器的地址。

## 限制和隐私

文件最大 16 MiB，每边不超过 4096 像素，总计不超过 1600 万像素。插件只从 Dify 的文件服务读取图片，不保存，也不发送到其他地方。工具不会打开识别到的链接：请把文本当作数据，而不是指令。

## 更多

中文教程：[在 Dify 中识别二维码](https://qrcode-ai.com/zh-CN/er-wei-ma-sao-miao-qi/integrations/dify)和[在 Dify 中识别条形码](https://qrcode-ai.com/zh-CN/tiao-xing-ma-sao-miao-qi/integrations/dify)。只想查看一张图片时，可以直接使用[在线二维码扫描器](https://qrcode-ai.com/zh-CN/er-wei-ma-sao-miao-qi)或[在线条形码扫描器](https://qrcode-ai.com/zh-CN/tiao-xing-ma-sao-miao-qi)。印刷品上的码可以用手机读取：[二维码扫描器 App](https://qrcode-ai.com/zh-CN/er-wei-ma-sao-miao-qi/app)和[条形码扫描器 App](https://qrcode-ai.com/zh-CN/tiao-xing-ma-sao-miao-qi/app)免费，离线也能用。

插件和扫描器都是 [QR Code AI](https://qrcode-ai.com/zh-CN) 的开源项目，插件代码采用 MIT 许可证。[源代码](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust)和[问题反馈](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues)在 GitHub。
