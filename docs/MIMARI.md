# Mimari

Tauri 2 + React 18 (JavaScript) + Rust.

```mermaid
flowchart LR
  UI["React arayüzü (src/)"] <-->|komutlar ve 'state' olayı| APP["app.rs: pencere, tepsi, bildirim"]
  APP --> DEV["device: bağlantı durumu"]
  APP --> AUTO["automation: kurallar"]
  AUTO --> PLAT["platform: kestirme, ses, medya"]
  DEV --> PROTO["protocol: çerçeve, komut, model"]
  DEV --> TRANS["transport: RFCOMM"]
  TRANS <--> BUDS(("Kulaklık"))
```

| Yol | Sorumluluk |
|---|---|
| `src-tauri/src/transport` | Eşleştirilmiş cihazlar ve tek bir RFCOMM akışı. macOS: IOBluetooth (`native/rfcomm.m`), Windows: Winsock, Linux: BlueZ soketi. |
| `src-tauri/src/protocol` | Huawei SPP çerçeveleri, komutlar, gelen veriyi duruma dönüştürme, model profilleri. |
| `src-tauri/src/device` | Ayrı bir iş parçacığında durum makinesi: bulma, bağlanma, yeniden deneme, yazıp doğrulama. |
| `src-tauri/src/automation.rs` | Şarkı, dokunma ve takma olaylarına bağlı kurallar. |
| `src-tauri/src/platform` | İşletim sistemine özgü işler. |
| `src-tauri/src/i18n.rs` | Menü ve bildirim çevirileri. |
| `src/pages`, `src/components` | Arayüz. |
| `src/locales/strings.json` | Arayüz ve Rust'ın ortak çeviri tablosu. |

## Temel kurallar

- Bir özellik, kulaklık okuma isteğine yanıt verene kadar `None` kalır ve arayüzde görünmez.
- Yazılan her ayar kulaklıktan geri okunur.
- Kontrol kanalını aynı anda tek süreç kullanabilir.
- Desteklenmeyen ayar ya da değer, kulaklığa gönderilmeden reddedilir (`Setting::plan`).

## Çeviri

Anahtar Türkçe metnin kendisidir; değer `[en, de, fr, es]` dizisidir. Yeni bir metin eklerken `t('…')`
kullan ve `node scripts/check-i18n.mjs` ile eksik çeviri kalmadığını doğrula.
