# Barkod okuyucu ve QR kod okuyucu

Bu düğüm bir görüntüdeki bütün QR kodlarını ve barkodları okur, görüntüde beklediğiniz metnin olup olmadığını söyler. Okuma kendi bilgisayarınızda yapılır. Düğüm, okuduğu bir adresi asla açmaz.

## Bir koli etiketini kontrol edin

![Güneş altında yukarıdan görünen turuncu bir koli: beyaz etiketinde lacivert bir QR kod ve geniş bir barkod var](QRCodeAIScanCodes/tr.webp)

1. [Kolinin örnek görselini](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/tr/parcel.jpg) GitHub’da açın, **Download raw file** ile kaydedin ve **Görüntü Yükle** düğümünde seçin.
2. **Görüntü Yükle** düğümünü bu düğüme bağlayın. **profil** ayarını `fast` olarak bırakın ve **beklenen metin** (`expected_text`) alanına `STOCK-4827` yazın.
3. **Çalıştır** düğmesine tıklayın. Düğüm şu iki satırı gösterir:

```text
image 1: 2 found: qr_code 'https://qrcode-ai.com/tr-TR', code128 'STOCK-4827'
expected 'STOCK-4827': found
```

Bu satırlar her dilde aynıdır: iki kod okundu ve beklenen metin bulundu. Son rakamı 8 yapıp yeniden çalıştırın. Barkod yine okunur, ama son satır `not found` (bulunamadı) ile biter.

## Girdiler ve çıktılar

Parantez içindeki ad, API’de kullanılan addır.

- **görüntü** (`image`)<br>Bir görüntü veya bir görüntü grubu.
- **profil** (`profile`)<br>`fast` çoğu görüntüye, `full` sanatsal QR kodlarına uygundur. `frame` puan vermeden okur.
- **süre sınırı (ms)** (`budget_ms`)<br>Görüntü başına en uzun süre. 0 sınırsız demektir.
- **beklenen metin** (`expected_text`)<br>İsteğe bağlı. Her görüntüde bulunması gereken metnin tam hâli.
- **okunan metinler** (`texts`)<br>Her satırda bir metin, gruptaki sırayla.
- **JSON raporu** (`report_json`)<br>Her görüntünün tam raporu.
- **eşleşme** (`matches`)<br>Her görüntüde beklenen metin varsa `true`. Beklenen metin boşsa görüntü başına bir kod yeter.
- **kod sayısı** (`count`)<br>Bütün görüntülerin toplamı.

## Düzenlemeden sonra bir QR kodu kontrol edin

1. QR kod içeren bir görüntü yükleyin ve **beklenen metin** alanını boş bırakın.
2. Çalıştırın, sonra düğümün gösterdiği adresi **beklenen metin** alanına kopyalayın.
3. Düzenlenmiş görüntüyü bağlayıp yeniden çalıştırın. Sanatsal QR kodları için `full` profilini seçin.

## Sonuç beklediğiniz gibi değilse

- **`no code found`**: hiçbir kod okunamadı. Görüntüyü özgün boyutunda deneyin ve kodun çevresindeki açık renkli boşluğu koruyun.
- **`not found`**: hiçbir kod beklenen metni bire bir taşımıyor. Büyük harfler ve adresin sonundaki eğik çizgi dahil her karakteri karşılaştırın.
- **`missing from image 2`**: bir grupta her görüntüde beklenen metin bulunmalıdır. Düğüm, metnin eksik olduğu görüntülerin numarasını yazar.

## Kılavuzlar ve diğer araçlar

Bildiğiniz bir metinle denemek için [QR kod oluşturabilir](https://qrcode-ai.com/tr-TR/qr-kod-olu%C5%9Fturma) ya da [barkod oluşturma sayfasını](https://qrcode-ai.com/tr-TR/barkod-olu%C5%9Fturma) kullanabilirsiniz. Dışa aktardığınız bir görüntüyü kontrol etmek için [online QR kod okuyucuyu](https://qrcode-ai.com/tr-TR/qr-kod-okuyucu) veya [online barkod okuyucuyu](https://qrcode-ai.com/tr-TR/barkod-okuyucu) açın. Telefonda [QR kod okuyucu uygulaması](https://qrcode-ai.com/tr-TR/qr-kod-okuyucu/app) ve [barkod okuyucu uygulaması](https://qrcode-ai.com/tr-TR/barkod-okuyucu/app) internet olmadan da çalışır.

Bu düğüm için kurulumu, bir örneği ve sık sorulan soruları içeren iki kılavuz var: biri [ComfyUI’da QR kod okuma](https://qrcode-ai.com/tr-TR/qr-kod-okuyucu/integrations/comfyui), diğeri [ComfyUI’da barkod okuma](https://qrcode-ai.com/tr-TR/barkod-okuyucu/integrations/comfyui) üzerine. Düğümü [QR Code AI](https://qrcode-ai.com/tr-TR) geliştirdi.
