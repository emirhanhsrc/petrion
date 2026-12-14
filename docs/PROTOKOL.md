# Protokol notları

Huawei'nin seri port (RFCOMM) protokolü. Kaynak: OpenFreebuds ve FreeBuds 6i üzerinde yapılan gözlemler.

## Çerçeve

```
5A | uzunluk (2 bayt, BE) = gövde + 1 | 00 | komut (2 bayt) | (tür, uzunluk, değer)* | CRC16-XMODEM
```

Okuma isteği, istenen parametreleri boş değerle gönderir.

## Komutlar

| Özellik | Oku | Yaz / bildirim |
|---|---|---|
| Pil | `01 08` | bildirim `01 27` |
| Cihaz bilgisi | `01 07` | |
| Gürültü kontrolü | `2B 2A` | yaz `2B 04`, bildirim `2B 03` |
| Takma algılandı | | bildirim `2B 25` |
| Kaydırma | `2B 1F` | yaz `2B 1E`, bildirim `2B 4B` |
| Çift dokunma | `01 20` | yaz `01 1F` |
| Üç dokunma | `01 26` | yaz `01 25` |
| Basılı tutma | `2B 17` | yaz `2B 16` |
| Basılı tutma döngüsü | `2B 19` | yaz `2B 18` |
| Takma ile duraklatma | `2B 11` | yaz `2B 10` |
| Düşük gecikme | `2B 6C` | yaz `2B 6C` |
| Ses kalitesi önceliği | `2B A3` | yaz `2B A2` |
| Ekolayzır | `2B 4A` | yaz `2B 49` |
| Konuşma dili | `0C 02` | yaz `0C 01` |
| Çift bağlantı | `2B 2F` | yaz `2B 2E` |
| Bağlı cihazlar | `2B 31` | tercih `2B 32`, bağla/kes `2B 33`, bildirim `2B 36` |

## Gözlemler (FreeBuds 6i, yazılım 6.0.0.292)

- Kaydırma bildirimi her ses adımında gelir: parametre 2 = `[yön (0 yukarı, 1 aşağı), eski, yeni]`.
  Hangi kulaklık olduğu yoktur.
- “Senfoni” yerleşik listede değildir; `0xC9` kimliğiyle eğrisi gönderilerek seçilir.
- Bağlı cihaz kayıtları azalan sırayla gelebilir; her kayıt ayrı çerçevedir.
- Bağlı cihaz bağla/kes ve tercih yazmaları onaylanmaz.
- Takma bildiriminde ilk bayrak sol kulaklık olarak yorumlanır (**henüz doğrulanmadı**).
