# Lector de códigos QR y códigos de barras

Este nodo lee todos los códigos QR y códigos de barras de una imagen, y dice si contiene el texto que esperas. La lectura se hace en tu propio equipo. El nodo nunca abre una dirección leída.

## Comprobar la etiqueta de un paquete

![Un paquete naranja visto desde arriba a pleno sol: su etiqueta blanca lleva un código QR marrón y un código de barras ancho](QRCodeAIScanCodes/es.webp)

1. Abre la [imagen de ejemplo del paquete](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/es/parcel.jpg) en GitHub, guárdala con **Download raw file** y elígela en **Cargar imagen**.
2. Conecta **Cargar imagen** a este nodo. Deja **perfil** en `fast` y escribe `STOCK-4827` en **texto esperado** (`expected_text`).
3. Haz clic en **Ejecutar**. El nodo muestra estas dos líneas:

```text
image 1: 2 found: qr_code 'https://qrcode-ai.com/es-ES', code128 'STOCK-4827'
expected 'STOCK-4827': found
```

Las líneas son iguales en todos los idiomas: dos códigos leídos y el texto esperado encontrado. Cambia la última cifra por un 8 y ejecuta otra vez. El código de barras se sigue leyendo, pero la última línea termina en `not found` (no encontrado).

## Entradas y salidas

Entre paréntesis está el nombre que usa la API.

- **imagen** (`image`)<br>Una imagen o un lote de imágenes.
- **perfil** (`profile`)<br>`fast` va bien para la mayoría de las imágenes y `full` para los códigos QR artísticos. `frame` lee sin puntuar.
- **límite de tiempo (ms)** (`budget_ms`)<br>El tiempo máximo por imagen. 0 es sin límite.
- **texto esperado** (`expected_text`)<br>Opcional. El texto exacto que debe contener cada imagen.
- **textos leídos** (`texts`)<br>Un texto por línea, en el orden del lote.
- **informe JSON** (`report_json`)<br>El informe completo de cada imagen.
- **coincide** (`matches`)<br>`true` si cada imagen contiene el texto esperado. Sin texto esperado, basta un código por imagen.
- **número de códigos** (`count`)<br>El total de todas las imágenes.

## Comprobar un código QR después de un retoque

1. Carga una imagen con un código QR y deja vacío **texto esperado**.
2. Ejecuta y copia en **texto esperado** la dirección que muestra el nodo.
3. Conecta la imagen retocada y ejecuta otra vez. Para los códigos QR artísticos, elige el perfil `full`.

## Si el resultado te sorprende

- **`no code found`**: no se ha leído ningún código. Prueba con la imagen en su tamaño original y conserva el margen claro alrededor del código.
- **`not found`**: ningún código contiene exactamente el texto esperado. Compara cada carácter, también las mayúsculas y la barra al final de una dirección.
- **`missing from image 2`**: en un lote, todas las imágenes deben contener el texto esperado. El nodo da el número de aquellas en las que falta.

## Guías y otras herramientas

Para probar con un texto que ya conoces, puedes [crear un código QR](https://qrcode-ai.com/es-ES/generador-qr) o usar el [generador de códigos de barras](https://qrcode-ai.com/es-ES/generar-c%C3%B3digos-barras). Para comprobar una imagen exportada, abre el [lector QR en línea](https://qrcode-ai.com/es-ES/lector-qr) o el [lector de códigos de barras en línea](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras). En el móvil, la [aplicación para escanear códigos QR](https://qrcode-ai.com/es-ES/lector-qr/app) y la [aplicación para códigos de barras](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras/app) funcionan sin conexión.

Hay dos guías de este nodo, con la instalación, un ejemplo y las preguntas más habituales: una para [leer códigos QR en ComfyUI](https://qrcode-ai.com/es-ES/lector-qr/integrations/comfyui) y otra para [leer códigos de barras en ComfyUI](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras/integrations/comfyui). El nodo lo desarrolla [QR Code AI](https://qrcode-ai.com/es-ES).
