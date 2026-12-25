# 二维码扫描器和条形码扫描器

这个节点读取图像中的所有二维码和条形码，并告诉你图像是否包含预期的文本。扫描在你自己的电脑上完成，节点绝不会打开读取到的网址。

## 检查包裹标签

![从上方俯视绿色桌面上的灰绿色包裹：白色标签上有深红色二维码和一条长长的条形码](QRCodeAIScanCodes/zh.webp)

1. 在 GitHub 上打开[包裹示例图片](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/zh-cn/parcel.jpg)，用 **Download raw file** 保存，然后在**加载图像**节点中选择它。
2. 把**加载图像**连接到这个节点。**扫描配置**保持 `fast`，在**预期文本**（`expected_text`）中填写 `STOCK-4827`。
3. 点击**运行**。节点会显示下面两行：

```text
image 1: 2 found: qr_code 'https://qrcode-ai.com/zh-CN', code128 'STOCK-4827'
expected 'STOCK-4827': found
```

这两行在所有语言中都一样，意思是读取到两个码，并且找到了预期文本。把最后一位数字改成 8，再运行一次：条形码仍能读取，但最后一行会以 `not found`（未找到）结尾。

## 输入和输出

括号中是 API 使用的名称。

- **图像**（`image`）<br>一张图像或一个批次。
- **扫描配置**（`profile`）<br>`fast` 适合大多数图像，`full` 适合艺术二维码，`frame` 只读取不评分。
- **时限（毫秒）**（`budget_ms`）<br>每张图像最多用多长时间。0 表示不限时。
- **预期文本**（`expected_text`）<br>可选。每张图像都应包含的准确文本。
- **读取的文本**（`texts`）<br>每行一条文本，按批次顺序排列。
- **JSON 报告**（`report_json`）<br>每张图像的完整报告。
- **是否匹配**（`matches`）<br>每张图像都包含预期文本时为 `true`。未填写预期文本时，每张图像有一个码即可。
- **码的数量**（`count`）<br>所有图像的总数。

## 修改图像后检查二维码

1. 加载一张带二维码的图像，**预期文本**留空。
2. 运行，然后把节点上显示的网址复制到**预期文本**。
3. 连接修改后的图像，再运行一次。艺术二维码请选择 `full`。

## 结果和预期不同时

- **`no code found`**：没有读取到任何码。请使用原始尺寸的图像，并保留码周围的浅色边距。
- **`not found`**：没有任何码的内容与预期文本完全相同。请逐个字符比对，包括大写字母和网址末尾的斜杠。
- **`missing from image 2`**：在一个批次中，每张图像都必须包含预期文本。节点会列出缺少该文本的图像编号。

## 指南和其他工具

想用已知的内容测试，可以[制作二维码](https://qrcode-ai.com/zh-CN/%E4%BA%8C%E7%BB%B4%E7%A0%81%E7%94%9F%E6%88%90%E5%99%A8)，或使用[条形码生成器](https://qrcode-ai.com/zh-CN/tiao-xing-ma-sheng-cheng-qi)。想检查导出的图像，请打开[在线二维码扫描器](https://qrcode-ai.com/zh-CN/er-wei-ma-sao-miao-qi)或[在线条形码扫描器](https://qrcode-ai.com/zh-CN/tiao-xing-ma-sao-miao-qi)。在手机上，[二维码扫描器 App](https://qrcode-ai.com/zh-CN/er-wei-ma-sao-miao-qi/app) 和[条形码扫描器 App](https://qrcode-ai.com/zh-CN/tiao-xing-ma-sao-miao-qi/app) 离线也能用。

想进一步了解这个节点，请看两篇指南：[ComfyUI 二维码扫描器节点](https://qrcode-ai.com/zh-CN/er-wei-ma-sao-miao-qi/integrations/comfyui)和[ComfyUI 条形码扫描器节点](https://qrcode-ai.com/zh-CN/tiao-xing-ma-sao-miao-qi/integrations/comfyui)，内容包括安装、示例和常见问题。这个节点由 [QR Code AI](https://qrcode-ai.com/zh-CN) 制作。
