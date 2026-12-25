# QR코드 스캔과 바코드 스캔

이미지에 있는 QR코드와 바코드를 모두 읽고, 원하는 텍스트가 들어 있는지 알려 주는 노드입니다. 스캔은 내 컴퓨터에서 이루어지며, 노드는 읽은 주소를 절대 열지 않습니다.

## 택배 라벨 확인하기

![초록색 테이블 위에 놓인 연둣빛 택배 상자를 위에서 내려다본 모습. 흰 라벨에 짙은 갈색 QR코드와 긴 바코드가 있다](QRCodeAIScanCodes/ko.webp)

1. GitHub에서 [택배 상자 예시 이미지](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/ko/parcel.jpg)를 열고 **Download raw file**로 저장한 다음 **이미지 로드**에서 선택하세요.
2. **이미지 로드**를 이 노드에 연결하세요. **프로필**은 `fast` 그대로 두고 **예상 텍스트**(`expected_text`)에 `STOCK-4827`을 입력하세요.
3. **실행**을 클릭하세요. 노드에 다음 두 줄이 표시됩니다.

```text
image 1: 2 found: qr_code 'https://qrcode-ai.com/ko-KR', code128 'STOCK-4827'
expected 'STOCK-4827': found
```

이 두 줄은 어느 언어에서나 똑같습니다. 코드 두 개를 읽었고 예상 텍스트를 찾았다는 뜻입니다. 마지막 숫자를 8로 바꾸고 다시 실행해 보세요. 바코드는 그대로 읽히지만 마지막 줄이 `not found`(찾지 못함)로 끝납니다.

## 입력과 출력

괄호 안은 API에서 쓰는 이름입니다.

- **이미지**(`image`)<br>이미지 한 장 또는 이미지 배치.
- **프로필**(`profile`)<br>대부분의 이미지에는 `fast`, 예술적인 QR코드에는 `full`이 알맞습니다. `frame`은 점수 없이 읽기만 합니다.
- **제한 시간(ms)**(`budget_ms`)<br>이미지 한 장에 쓸 수 있는 최대 시간. 0은 제한 없음.
- **예상 텍스트**(`expected_text`)<br>선택 사항. 모든 이미지에 들어 있어야 하는 정확한 텍스트.
- **읽은 텍스트**(`texts`)<br>한 줄에 하나씩, 배치 순서대로.
- **JSON 보고서**(`report_json`)<br>이미지별 전체 보고서.
- **일치 여부**(`matches`)<br>모든 이미지에 예상 텍스트가 있으면 `true`. 예상 텍스트를 비워 두면 이미지마다 코드가 하나만 있어도 됩니다.
- **코드 수**(`count`)<br>모든 이미지의 합계.

## 편집한 뒤 QR코드 확인하기

1. QR코드가 있는 이미지를 불러오고 **예상 텍스트**는 비워 두세요.
2. 실행한 다음 노드에 표시된 주소를 **예상 텍스트**에 복사하세요.
3. 편집한 이미지를 연결하고 다시 실행하세요. 예술적인 QR코드에는 `full` 프로필을 선택하세요.

## 결과가 예상과 다를 때

- **`no code found`**: 코드를 읽지 못했습니다. 원본 크기의 이미지를 쓰고 코드 둘레의 밝은 여백을 남겨 두세요.
- **`not found`**: 예상 텍스트와 정확히 같은 코드가 없습니다. 대문자와 주소 끝의 슬래시까지 한 글자씩 비교해 보세요.
- **`missing from image 2`**: 배치에서는 모든 이미지에 예상 텍스트가 있어야 합니다. 노드가 텍스트가 없는 이미지의 번호를 알려 줍니다.

## 가이드와 다른 도구

내용을 아는 코드로 시험하려면 [QR코드 만들기](https://qrcode-ai.com/ko-KR/QR%EC%BD%94%EB%93%9C-%EB%A7%8C%EB%93%A4%EA%B8%B0)나 [바코드 생성기](https://qrcode-ai.com/ko-KR/%EB%B0%94%EC%BD%94%EB%93%9C-%EC%83%9D%EC%84%B1%EA%B8%B0)를 이용하세요. 내보낸 이미지는 [온라인 QR코드 스캐너](https://qrcode-ai.com/ko-KR/qr%EC%BD%94%EB%93%9C-%EC%8A%A4%EC%BA%90%EB%84%88)나 [온라인 바코드 스캐너](https://qrcode-ai.com/ko-KR/%EB%B0%94%EC%BD%94%EB%93%9C-%EC%8A%A4%EC%BA%90%EB%84%88)에서도 확인할 수 있습니다. 휴대폰에서는 [QR코드 스캐너 앱](https://qrcode-ai.com/ko-KR/qr%EC%BD%94%EB%93%9C-%EC%8A%A4%EC%BA%90%EB%84%88/app)과 [바코드 스캐너 앱](https://qrcode-ai.com/ko-KR/%EB%B0%94%EC%BD%94%EB%93%9C-%EC%8A%A4%EC%BA%90%EB%84%88/app)이 인터넷 없이도 작동합니다.

이 노드를 더 자세히 알아보려면 [ComfyUI QR코드 스캐너 노드 가이드](https://qrcode-ai.com/ko-KR/qr%EC%BD%94%EB%93%9C-%EC%8A%A4%EC%BA%90%EB%84%88/integrations/comfyui)와 [ComfyUI 바코드 스캐너 노드 가이드](https://qrcode-ai.com/ko-KR/%EB%B0%94%EC%BD%94%EB%93%9C-%EC%8A%A4%EC%BA%90%EB%84%88/integrations/comfyui)를 참고하세요. 설치 방법, 예제, 자주 묻는 질문이 담겨 있습니다. 이 노드는 [QR Code AI](https://qrcode-ai.com/ko-KR)에서 만듭니다.
