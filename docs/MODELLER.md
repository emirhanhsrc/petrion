# Desteklenen modeller

Model, Bluetooth adından tanınır. Her modelin yalnızca listedeki özellikleri sorgulanır.
FreeBuds 6i dışındakiler **denenmedi**: bilgiler OpenFreebuds'tan alınmıştır.

| Model | Durum | Gürültü seviyesi | Özel ekolayzır | Not |
|---|---|---|---|---|
| FreeBuds 6i | **Denendi** | 4 | Var |  |
| FreeBuds 3 | Denenmedi | Yok | Yok | Yalnız pil, bilgi, dil |
| FreeBuds 4i | Denenmedi | Yok | Yok | |
| FreeBuds 5i | Denenmedi | 4 | Yok | |
| FreeBuds 7 | Denenmedi | 4 | Var | |
| FreeBuds Pro | Denenmedi | 4 | Yok | |
| FreeBuds Pro 2 | Denenmedi | 3 | Yok | |
| FreeBuds Pro 3 / 4 / 5 | Denenmedi | 4 | Var | |
| FreeBuds SE | Denenmedi | Yok | Yok | Pil, bilgi, çift dokunma |
| FreeBuds SE 2 | Denenmedi | Yok | Yok | |
| FreeBuds SE 4 ANC | Denenmedi | 4 | Yok | |
| FreeBuds Studio | Denenmedi | 4 | Yok | Tek pil |
| FreeClip | Denenmedi | Yok | Yok | Açık kulak |
| FreeClip 2 | Denenmedi | Yok | Yok | Açık kulak |
| FreeLace Pro | Denenmedi | 3 | Yok | Tek pil |
| FreeLace Pro 2 | Denenmedi | 4 | Var | Tek pil |
| HONOR Earbuds 2 / 2 SE / 2 Lite | Denenmedi | Yok | Yok | |
| HONOR Earbuds S2 | Denenmedi | 3 | Yok | |

## Bir modeli denediysen

Profiller `src-tauri/src/protocol/models.rs` dosyasındadır: Bluetooth adı, RFCOMM kanalı, okunacak
komutlar ve arayüzün göstereceği özellikler. Çalıştığını doğruladığın modelde `tested: true` yap ve
testi (`names_resolve_to_the_exact_model`) güncelle.

Ham yanıtları görmek için (uygulama kapalıyken): `cd src-tauri && cargo run --example probe`
(bu araç şu an yalnız FreeBuds 6i'yi arar).
