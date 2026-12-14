![Perion](docs/images/kapak.png)

# Perion

**Huawei ve Honor kulaklıklar için masaüstü kontrol uygulaması.** Pil, gürültü kontrolü, ekolayzır,
dokunma hareketleri ve kulaklıktan bilgisayarı yönetme, tek pencerede ve menü çubuğunda.

> Perion, Huawei ya da Honor ile bağlantılı değildir; resmi olmayan bir uygulamadır.

![Genel sayfası](docs/images/genel.png)

<sub>Belgelerdeki ekran görüntüleri örnek verilerle alınmıştır. Kulaklık görseli temsilidir.</sub>

## Neler yapar?

| | |
|---|---|
| **Pil** | Sol, sağ ve kutu ayrı ayrı; geçmiş grafiği, tahmini kalan süre, düşük pil bildirimi |
| **Gürültü kontrolü** | Engelleme, farkındalık, kapalı; dört engelleme seviyesi |
| **Ekolayzır** | Kulaklıktaki ön ayarlar ve 10 bantlı özel ayar (en fazla üç) |
| **Hareketler** | Çift / üç dokunma, basılı tutma, kaydırma |
| **Bilgisayarı yönet** | Basılı tutunca kestirme, kaydırınca ekran parlaklığı, sesli mod değiştirme |
| **Otomasyon** | Şarkıya göre ses profili ve seviyesi; takıp çıkarınca kestirme |
| **Cihaz** | Takılı mı, seri numaraları, yazılım sürümü, çift bağlantı, konuşma dili |
| **Diller** | Türkçe, English, Deutsch, Français, Español |

Yalnızca kulaklığın yanıt verdiği özellikler gösterilir; uydurma ya da tahmini cihaz verisi yoktur.

## Kurulum (macOS)

macOS 12 ya da üstü gerekir.

1. Kulaklığı önce **Sistem Ayarları → Bluetooth**'tan eşleştir.
2. Uygulamayı derle: `npm ci && npx tauri build --bundles app`
3. `src-tauri/target/release/bundle/macos/Perion.app` dosyasını **Applications**'a sürükle.
4. İlk açılışta Bluetooth iznini ver.

Uygulama yalnızca kendi bilgisayarın için imzalanır. Başka bir Mac'e kopyalarsan macOS açmayı engelleyebilir;
**Sistem Ayarları → Gizlilik ve Güvenlik → Yine de Aç** ile izin verilir.

## Desteklenen kulaklıklar

**Yalnızca FreeBuds 6i gerçek cihazda denendi.** Aynı protokolü kullanan 21 model daha eklendi ama
**denenmedi**; uygulama bunlarda “Denenmedi” etiketi gösterir. Liste: [docs/MODELLER.md](docs/MODELLER.md)

## Sistemler

| Sistem | Durum |
|---|---|
| macOS | Kullanılıyor |
| Windows | Kod tür denetiminden geçiyor, **hiç çalıştırılmadı** |
| Linux | Bluetooth ve sistem kodu tür denetiminden geçiyor, **hiç çalıştırılmadı** |

## Belgeler

- [Kullanım kılavuzu](docs/KULLANIM.md)
- [Desteklenen modeller](docs/MODELLER.md)
- [Mimari](docs/MIMARI.md)
- [Protokol notları](docs/PROTOKOL.md)
- [Geliştirme ve doğrulama durumu](docs/GELISTIRME.md)

## Lisans

[GPL-3.0-or-later](LICENSE). Protokol bilgisi [OpenFreebuds](https://github.com/melianmiko/OpenFreebuds) projesine dayanır.
