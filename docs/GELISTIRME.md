# Geliştirme ve doğrulama

## Komutlar

```sh
npm ci
npm run dev                          # geliştirme
npx tauri build --bundles app        # yalnız .app
npm test                             # Rust testleri
node scripts/check-i18n.mjs          # eksik çeviri denetimi
```

`npm run build` DMG de üretmeye çalışır; eski bir “Perion” diski Finder'da açıkken bu adım hata verebilir.

## Gerçek cihaz araçları

Uygulamayı kapatıp `src-tauri` içinde:

- `cargo run --example probe` – yalnızca okur; `komut:tür=hex` biçimiyle ham paket gönderebilir.
- `cargo run --example exercise` – **her ayarı değiştirir**, geri okur ve eski değerine döndürür.

## Diğer sistemler

`.github/workflows/build.yml` üç sistemde test edip paket üretir (henüz hiç çalıştırılmadı).

- **Windows:** parlaklık yalnız dizüstü ekranında; Türkçe mod sesi için Türkçe konuşma paketi.
- **Linux:** `bluez` gerekir; isteğe bağlı `brightnessctl`, `playerctl`, `pactl`, `spd-say` / `espeak-ng`.
- İkisinde de “kestirme”, uygulamanın açtığı klasöre konan program ya da betiktir.

## Doğrulama durumu

**FreeBuds 6i üzerinde doğrulananlar**

- Gürültü modu ve seviyeleri, hareket atamaları, üç anahtar, ekolayzır oluşturma/seçme/silme
  (`exercise`, 35/35; model profilleri eklenmeden önce).
- Pil, cihaz bilgisi, bağlı cihaz listesi, kaydırma bildirimi.
- Kaydırmayla ekran parlaklığı.

**Henüz doğrulanmayanlar**

- Model profillerinden sonra FreeBuds 6i ile bağlantı
- Sağ/sol takılma eşlemesi
- Basılı tutunca kestirme ve sesli mod değiştirme
- Şarkıya göre ses, takıp çıkarınca kestirme
- Hazır eylemler (AppleScript'leri testte derleniyor; kulaklıktan tek tek denenmedi)
- Kontrol modunda kaydırınca ses telafisi kulaklıkla
- Uygulamaya göre kurallar kulaklıkla; Windows eylemleri hiçbir Windows cihazında çalıştırılmadı
- Bağlı cihaz bağla/kes, konuşma dili, `⌥⌘N`
- Diğer 21 model, Windows ve Linux
- Fransızca ve İspanyolca çeviriler ekranda gözden geçirilmedi

## Marka

- Logolar `src/assets/brand/`, yazı tipleri `src/assets/fonts/` içindedir (Montserrat 700/800, Nunito 600/700).
- `perion-yatay.svg` ve `perion-isaret.svg` arayüzde kullanılır. `perion-rozet.svg` ve
  `perion-isaret-siyah.svg` uygulama ikonlarının kaynağı olarak saklanır.
- Renkler: `#000000`, `#111111`, `#2B2B2B`, `#6E6E6E`, `#F2F2F2`, `#FFFFFF`.
- Logo renklendirilmez, döndürülmez, gölgelendirilmez, çevresine kontur eklenmez.
