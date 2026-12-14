![Perion](docs/images/kapak.png)

# Perion

**Huawei ve Honor kulaklıklar için masaüstü kontrol uygulaması.** Pil, gürültü kontrolü, ekolayzır,
dokunma hareketleri ve kulaklıktan bilgisayarı yönetme, tek pencerede ve menü çubuğunda.

> Perion, Huawei ya da Honor ile bağlantılı değildir; resmi olmayan bir uygulamadır.

![Genel sayfası](docs/images/genel.png)

<sub>Belgelerdeki ekran görüntüleri örnek verilerle alınmıştır. Kulaklık görseli temsilidir.</sub>

## İndir

macOS kurulum dosyası [sürümler sayfasında](https://github.com/emirhanhsrc/petrion/releases/latest).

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
2. [Sürümler sayfasından](https://github.com/emirhanhsrc/petrion/releases/latest) `.dmg` dosyasını indir (ya da
   kaynaktan derle: `npm ci && npx tauri build --bundles app`).
3. **Perion**'u **Applications**'a sürükle.
4. İlk açılışta Bluetooth iznini ver.

Uygulama bir Apple geliştirici sertifikasıyla imzalanmadığı için macOS açmayı engelleyebilir;
**Sistem Ayarları → Gizlilik ve Güvenlik → Yine de Aç** ile izin verilir.

## Desteklenen kulaklıklar

**Yalnızca FreeBuds 6i gerçek cihazda denendi.** Aynı protokolü kullanan 21 model daha eklendi ama
**denenmedi**; uygulama bunlarda “Denenmedi” etiketi gösterir. Liste: [docs/MODELLER.md](docs/MODELLER.md)

## Sistemler

| Sistem | Durum |
|---|---|
| macOS | Kullanılıyor |
| Windows | Henüz derlenmiyor, sürüm yok |
| Linux | Henüz derlenmiyor, sürüm yok |

## Belgeler

- [Kullanım kılavuzu](docs/KULLANIM.md)
- [Desteklenen modeller](docs/MODELLER.md)
- [Mimari](docs/MIMARI.md)
- [Protokol notları](docs/PROTOKOL.md)
- [Geliştirme ve doğrulama durumu](docs/GELISTIRME.md)

## Lisans

[GPL-3.0-or-later](LICENSE). Protokol bilgisi [OpenFreebuds](https://github.com/melianmiko/OpenFreebuds) projesine dayanır.
