# Kullanım kılavuzu

## Pencereler

- **Menü çubuğu:** en düşük kulaklık pili görünür. Sol tık mini pencereyi açar, sağ tık menüyü.
- **Ana pencere:** yedi bölüm, `⌘1`–`⌘7` ile geçilir (Windows ve Linux'ta `Ctrl`).
- Pencereyi kapatmak uygulamayı kapatmaz. Tamamen çıkmak için menüden **Çıkış**.

<img src="images/mini-pencere.png" alt="Mini pencere" width="312">

## Genel

Kulaklık durumu, pil, takılı olup olmadığı ve sık kullanılan anahtarlar.
Takılma durumu, bir kulaklığı takıp çıkarana kadar “Bilinmiyor” görünür.

Kulaklık bağlı değilken şarj kutusu kapalı görünür; bağlantı kurulunca kutu açılır.

![Genel sayfası, kulaklık bağlı değil](images/genel-bagli-degil.png)

![Genel sayfası, kulaklık bağlı](images/genel.png)

## Gürültü

![Gürültü](images/gurultu.png)

`⌥⌘N` (Windows/Linux: `Ctrl+Alt+N`) her yerden sırayla mod değiştirir.

## Ekolayzır

![Ekolayzır](images/ekolayzir.png)

Bir kaydırıcıyı oynatınca yeni bir ayar başlar. **Kulaklığa uygula** kulaklığa yazar (en fazla üç özel ayar),
**Bu Mac'e kaydet** yalnızca bilgisayarda saklar.

## Hareketler

![Hareketler](images/hareketler.png)

Seçenekler kulaklığın bildirdikleriyle sınırlıdır. FreeBuds 6i'de gürültü modu yalnızca **basılı tutmayla**
değiştirilebilir.

### Bilgisayarı kulaklıktan yönetmek

Sayfanın altındaki **Mac'te de yap** bölümü:

- **Basılı tutunca kestirme:** Kestirmeler uygulamasındaki bir kısayolu çalıştırır. Yalnız bir tarafta
  istiyorsan diğer kulaklığın basılı tutmasını “Yok” yap.
- **Kaydırınca ekran parlaklığı:** “Yukarı / aşağı kaydırma” **Yok** ise kulaklık hiçbir bildirim göndermez.
- **Mod değiştirme:** sağda basılı tut → “Kontrol modu” sesi; kaydırma parlaklığı ya da seçtiğin kestirmeleri
  çalıştırır. Tekrar basılı tut → “Ses modu”.

### Hazır eylemler

macOS'ta kestirme seçilen her listede, kendi kestirmelerinin üstünde 53 hazır eylem çıkar: bilgisayar kontrolü,
günlük kullanım, tarayıcı, geliştirici araçları, medya ve birden çok işi bir arada yapan otomasyonlar.
Kestirmeler uygulamasında bir şey kurmak gerekmez.

- Tuşa basan eylemler (kilitleme, ekran görüntüsü, sekme işlemleri gibi) **Sistem Ayarları → Gizlilik ve Güvenlik →
  Erişilebilirlik** altında Perion'a izin ister. Başka uygulamayı yönetenler ilk seferde Otomasyon izni sorar.
- Sekme eylemleri yalnız öndeki uygulama bir tarayıcıysa çalışır.
- `git` ve `npm` eylemleri öndeki Finder penceresinin klasöründe, Terminal'de çalışır.
- **Seçili metni Google Çeviri'de aç**, seçili metni Google'a gönderir.
- **Odaklan** ve **Sunum** bildirimleri kendisi kapatamaz (macOS izin vermiyor); Odak ayarlarını açar.
- Çöp kutusunu boşaltma, uygulamaları kapatma ve dosya düzenleme bilerek yoktur: yanlış bir dokunuşla çalışmasınlar.

### Uygulamaya göre eylem

**Otomasyon → Uygulamaya göre** bölümünde bir harekete, öndeki uygulamaya göre farklı iş verilir. Örneğin basılı tutunca
Chrome öndeyse “Yeni tarayıcı sekmesi”, VS Code öndeyse “Terminali aç”, diğerlerinde “Sessize al / aç”. Kuralı olmayan
uygulamalarda hareketin normal seçimi çalışır.

Windows'ta hazır eylemlerin 22'sinin karşılığı vardır ve kurallar işlem adına göre eşleşir (`chrome`, `Code`).
Linux'ta öndeki uygulama okunmadığı için kurallar çalışmaz.

Sınırlar:

- Kaydırma kulaklığın sesini her zaman değiştirir; bunu kapatan bir komut bilinmiyor. Kontrol modunda Perion aynı miktarda
  bilgisayarın sesini ters yöne alır. Telafinin iki yöne de çalışması için bilgisayarın sesi %70 civarında olmalı.
- Kaydırmanın hangi kulaklıktan geldiği bildirilmez.
- Çift ve üç dokunmayı kulaklık kendi içinde işler; bunlara kestirme atanamaz.
- Dokunma sesleri değiştirilemez.

## Otomasyon

![Otomasyon](images/otomasyon.png)

- **Şarkıya göre ses:** Spotify ya da Müzik'te çalan şarkı veya sanatçı için ses profili ve seviye kaydedilir.
  İlk açışta macOS izin sorar.
- **Takıp çıkarınca kestirme.**

## Bağlantılar

![Bağlantılar](images/baglantilar.png)

Çift bağlantıyı açıp kapatır, hatırlanan cihazları listeler, tercih edilen cihazı belirler.

## Cihaz

![Cihaz](images/cihaz.png)

Cihaz bilgileri, pil geçmişi, konuşma dili, uygulama dili, kulaklık rengi (yalnız görsel), girişte açma
ve bildirimler.

## Sorun giderme

| Belirti | Çözüm |
|---|---|
| “Eşleştirilmiş Huawei kulaklık yok” | Sistem Bluetooth ayarlarından eşleştir. |
| “Kontrol kanalı yanıt vermiyor” | Aynı anda tek uygulama bağlanabilir; Huawei uygulaması ya da başka bir kopya açıksa kapat. |
| Kaydırınca parlaklık değişmiyor | Kaydırma hareketi açık mı bak; “Algılanan kaydırma” sayısı artmalı. |
| Bluetooth izni reddedildi | Sistem Ayarları → Gizlilik ve Güvenlik → Bluetooth. |
| Kestirme çalışmıyor | Seçimin yanındaki **Dene** ile kestirmeyi tek başına çalıştır. |

## Ayar dosyaları

macOS'ta `~/Library/Application Support/local.freebudscontrol.app/` (`prefs.json`, `automation.json`).
Klasör adı, eski ayarlar kaybolmasın diye korunmuştur.
