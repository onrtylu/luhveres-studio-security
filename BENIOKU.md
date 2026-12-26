# LUHVERES STUDIO: Anahtarın ve videoların nerede durur?

[English](README.md) · **Türkçe**

LUHVERES STUDIO'nun kurgu motoru kapalı kaynaktır. Ama Gemini API anahtarına ve videolarına dokunan kodu herkes görebilsin diye bu depoya koyduk. Buradaki dosyalar uygulamanın 0.5.0 sürümünün kaynak kodundan **değiştirilmeden** alınmıştır. Kod içindeki açıklamalar Türkçedir.

## Kısaca

- **Gemini anahtarın** Mac'inin kendi şifre kasasında (Anahtar Zinciri) durur. Yalnızca Google'a gider, **bize asla gitmez**.
- **Videoların** Mac'inde kalır. Kurgu planı için Google Gemini'ye yalnızca videonun **düşük çözünürlüklü (360p) bir kopyası** ve konuşma metni, **senin anahtarınla** gider.
- **Bize** (LUHVERES) yalnızca **lisans anahtarın** ve **rastgele bir cihaz numarası** gelir.
- Reklam, analiz ya da kullanım takibi (telemetri) **yok**.

## Tablo: ne, nerede, kim görür

| Ne | Nerede durur / nereye gider | LUHVERES görür mü? | Kod | Kendin nasıl kontrol edersin |
|---|---|---|---|---|
| **Gemini API anahtarın** | Mac'in Anahtar Zinciri'nde (etiket `LUHVERES_STUDIO_Gemini`). Kurgu sırasında yalnızca o işin süreci alır ve Google'ın resmî kütüphanesine verir. Dosyaya ya da günlüğe yazılmaz, ekranda yalnızca maskeli hali görünür. | **Hayır** | [`anahtar.rs`](code/rust/anahtar.rs), [`surucu_excerpt.rs`](code/rust/surucu_excerpt.rs), [`gemini_client_excerpt.py`](code/python/gemini_client_excerpt.py) | "Anahtar Zinciri Erişimi" uygulamasını aç, `LUHVERES` diye ara. |
| **Orijinal videon** | Mac'inde, bıraktığın yerde. Hiçbir yere yüklenmez. | **Hayır** | — | Ağ izleme programında büyük bir yükleme görmezsin (aşağıya bak). |
| **Videonun 360p kopyası + konuşma metni** | Kurgu planı için **senin anahtarınla** Google Gemini'ye gider (set koruması da bu kopyadan kesilmiş kısa parçaları gönderir). Cevap gelince Google'dan silinir; silme başarısız olursa Google kendisi 48 saat içinde siler. | **Hayır** | [`gemini_client_excerpt.py`](code/python/gemini_client_excerpt.py) | Google AI Studio'da kendi kullanım kayıtlarına bakabilirsin. |
| **Ses temizleme, yazıya dökme (Whisper), kesme, video çıktısı** | Tamamen Mac'inde çalışır. | **Hayır** | — | — |
| **Sonuçlar** (Premiere XML, DaVinci `.otio`, Final Cut `.fcpxml`, video, altyazı) | Videonun yanındaki `<video adı>_LUHVERES` klasörü ya da Ayarlar → Çıktı klasörü'nde seçtiğin klasör (0.2.0'dan itibaren). Toolbox araçları kendi adını ekler (ör. `_LUHVERES_yazıya_dökme`). Seçilen klasöre ulaşılamazsa videonun yanı, oraya da yazılamazsa `Filmler/LUHVERES`. Eski sonuçların üzerine yazılmaz. | **Hayır** | [`surucu_excerpt.py`](code/python/surucu_excerpt.py) | Finder'da klasörü aç. |
| **Ara dosyalar ve günlükler** | `~/Library/Application Support/studio.luhveres.arayuz/calisma` (Ayarlar → Önbellek'ten başka bir diske alabilirsin). | **Hayır** | [`ayarlar_excerpt.rs`](code/rust/ayarlar_excerpt.rs) | Finder → Git → Klasöre Git… ile bu yolu aç. |
| **Lisans anahtarı + cihaz numarası** | Uygulama açılırken LUHVERES lisans sunucusuna sorulur. Cihaz numarası ilk açılışta **rastgele** üretilir. Seri numarası, kullanıcı adı, bilgisayar adı ya da donanım bilgisi **değildir**. | **Evet**, yalnızca bu ikisi | [`lisans_excerpt.rs`](code/rust/lisans_excerpt.rs) | Anahtar Zinciri'nde `LUHVERES_STUDIO_Cihaz` kaydına bakabilirsin. |
| **Güncelleme kontrolü** | Açılışta `luhveres.com/latest.json` okunur. Hiçbir veri gönderilmez. | Yalnızca standart istek bilgisi (her web sitesinin gördüğü IP adresi gibi) | [`guncelleme.rs`](code/rust/guncelleme.rs) | — |
| **Program içinden güncelleme** (0.1.1'den itibaren) | Yalnızca "Şimdi güncelle"yi seçerseniz yeni sürüm `indir.luhveres.com`'dan indirilir. Program dosyayı ancak LUHVERES'in imzasını taşıyorsa kurar (anahtarın herkese açık yarısı programın içindedir); imza tutmazsa kurmaz. Anahtarlarınız, lisansınız, ayarlarınız ve modelleriniz yerinde kalır. | Yalnızca standart istek bilgisi | [`guncelleme.rs`](code/rust/guncelleme.rs) (`kur`) | İndirme sayfasında her dosyanın SHA-256 değeri yazar. |
| **DaVinci Resolve renk betiği** (0.1.2'den itibaren) | Yalnızca Sonuç ekranında "DaVinci betiğini kur"a basarsan: tek bir dosya, `LUHVERES.lua`, DaVinci'nin kendi betik klasörüne kopyalanır (`~/Library/Application Support/Blackmagic Design/DaVinci Resolve/Fusion/Scripts/Utility/`). DaVinci'nin başka hiçbir dosyasına dokunulmaz. Betik yalnızca DaVinci'de sen seçince çalışır (Workspace → Scripts); açık zaman çizelgesindeki işaretleri okur ve klip renklerini verir. Dosya açmaz, internete bağlanmaz. | **Hayır** | [`davinci.rs`](code/rust/davinci.rs), [`LUHVERES.lua`](code/davinci/LUHVERES.lua) | Finder'da o klasörü aç; betik düz metindir. |
| **Yapay zekâ modelleri** (Whisper, ses temizleme) | İlk kullanımda Hugging Face'ten indirilir. Yalnızca dosya indirme; senden veri gitmez. Konuşmacıları ayırt eden model ile Hızlı temizlik modeli uygulamanın içinde gelir, indirilmez. | **Hayır** | — | — |
| **"Sorun bildir" e-postası** | Yalnızca sen gönderirsen, kendi e-posta programından gider. İçinde sürüm, arayüz dili, işlemci ve bellek bilgisi var. Anahtar, dosya yolu ve video adı yok. | Yalnızca gönderirsen | [`destek_excerpt.ts`](code/ui/destek_excerpt.ts) | E-posta gönderilmeden önce içeriğini görürsün. |

## Google'ın kuralları hakkında dürüst bir not

Gemini'ye giden içerik **senin Google hesabınla** gider ve Google'ın kurallarına tabidir. Google, **ücretsiz** Gemini API kullanımında gönderilen içeriği kendi ürünlerini geliştirmek için kullanabileceğini söylüyor; ücretli kullanımda kullanmıyor. Bu bizim kontrolümüzde değil. Videoların konusunda hassassan Google'ın güncel kurallarını oku: [ai.google.dev/gemini-api/terms](https://ai.google.dev/gemini-api/terms).

## Bu kod, indirdiğim uygulamanın kodu mu?

Uygulama derlenmiş halde dağıtılıyor. Bu yüzden buradaki kodun indirdiğin dosyayla aynı olduğunu tek başına kanıtlamak mümkün değil; bunu açıkça söylüyoruz. Ama söylediklerimizi kendin kontrol edebilirsin:

1. **Anahtarın nerede?** Anahtar Zinciri Erişimi'ni aç, `LUHVERES` diye ara. Gemini anahtarını, lisansını ve cihaz numarasını orada ayrı kayıtlar olarak görürsün.
2. **Uygulama nereye bağlanıyor?** Ücretsiz bir ağ izleme programı kur, ör. [LuLu](https://objective-see.org/products/lulu.html). Uygulamanın yalnızca şu adreslere bağlandığını görürsün:
   - Google (`generativelanguage.googleapis.com`)
   - LUHVERES (`luhveres.com` ve lisans sunucusu `giwftyfogfyegqlqnhks.supabase.co`)
   - Hugging Face (yalnızca model indirirken)

Bir uyumsuzluk görürsen bize yaz: hello@luhveres.com

## Burada olmayanlar

Kurgu motoru, kurgu kuralları ve yapay zekâ talimatları (prompt'lar) kapalı kaynaktır ve bu depoda yoktur.

---

© 2026 LUHVERES. Yalnızca incelemek için yayımlanmıştır; tüm hakları saklıdır.
