# K617 Studio

**Redragon K617 Fizz** mekanik klavye için açık kaynak Windows RGB kontrol stüdyosu (**Advanced RGB Control**).

K617 Studio; Rust, Tauri v2, Svelte 5, TypeScript ve Three.js ile geliştirilmiştir. Klavye ile doğrudan USB HID (`258A:0049`) üzerinden geçici (volatile) Effect 21 kareleri ile konuşur; durdurulduğunda veya kapatıldığında klavyenin kendi aydınlatmasını geri yükler ve firmware'e asla yazmaz.

> **Yasal Uyarı:** K617 Studio, uyumlu Redragon K617 Fizz klavyeler için bağımsız ve resmî olmayan bir RGB kontrol uygulamasıdır. Redragon ile hiçbir bağlantısı, onayı veya sponsorluğu yoktur.

---

## Ekran Görüntüleri

| Genel Bakış (Mat Siyah) | Genel Bakış (Mat Beyaz) |
| :---: | :---: |
| ![Overview Black](docs/screenshots/overview-black.png) | ![Overview White](docs/screenshots/overview-white.png) |

| Müzik Stüdyosu | Tuş Bazlı Editör |
| :---: | :---: |
| ![Music Studio](docs/screenshots/music-studio.png) | ![Per-Key Studio](docs/screenshots/perkey-studio.png) |

---

## Özellikler

- **Etkileşimli 3B Klavye:** Blender ile üretilen K617 Fizz 60% GLB modeli, Three.js PBR mat ABS malzemeler, Siyah/Gri/Beyaz/Özel gövde temaları, kamera açıları ve 4 grafik modu (`Eco` 2B, `Balanced`, `Ultra`, `Cinematic`).
- **Tuş Bazlı RGB Stüdyosu:** 61 tuş için bağımsız renk ve parlaklık, Fırça/Silgi/Damlalık/Gradyan araçları, özel bölgeler, Geri Al/Yinele, JSON içe/dışa aktarma ve **Sıralı Tuş Testi**.
- **Müzik Senkronizasyonu (30 Efekt):** Windows WASAPI loopback ses yakalama, 1024/2048/4096 FFT, 7 frekans bandı, vuruş/BPM tahmini, 6 tür ön ayarı, Temel/Gelişmiş DSP sekmeleri ve 30 müzik tepkili efekt.
- **Animasyon Kütüphanesi (50+ Efekt):** Arama, kategori filtreleri, favoriler ve son kullanılanlar ile prosedürel animasyonlar.
- **Tuşa Basınca & Sistem Tepkili Efektler:** 17 tuşa basınca tepki efekti (yalnızca anlık tarama kodları işlenir, tuş kaydı tutulmaz) ve 5 sistem tepkili efekt (CPU, RAM, GPU, Pil, Caps Lock).
- **Çok Katmanlı Editör & Zaman Çizelgesi:** `Normal`, `Add`, `Max`, `Multiply`, `Screen` karıştırma modları, tuş maskeleri ve anahtar kare (keyframe) zaman çizelgesi editörü.
- **İsteğe Bağlı Ekran Senkronizasyonu:** Çoklu monitör seçimi, bölge seçimi, siyah çubuk algılama ve doygunluk kontrolü (görüntü kaydedilmez veya yüklenmez).
- **Profiller & Tanılama:** 26 yerleşik profil, canlı FPS/HID gecikme ölçümleri, %25 R/G/B kanal testleri, yerel tanılama JSON dışa aktarımı ve sistem tepsisinden **Aydınlatmayı Durdur ve Geri Yükle**.

---

## İndirme ve Kurulum

1. [GitHub Releases](https://github.com/Ayush-00-hui/K617-studio/releases) sayfasından taşınabilir **`K617.exe`** dosyasını veya **`K617-Setup.exe`** / **`K617-Setup.msi`** kurulumunu indirin.
2. İmzalanmamış yerel/topluluk derlemesi olduğu için Windows SmartScreen uyarısı çıkabilir (*Ek bilgi → Yine de çalıştır*).
3. K617 Studio'yu kullanırken resmî Redragon yazılımını kapatın.

---

## Uyumluluk

| Klavye | USB VID / PID | Düzen | Durum |
| :--- | :--- | :--- | :--- |
| **Redragon K617 Fizz** | `258A` / `0049` | 61 tuş US ANSI (`ansi`) | USB kimliği doğrulandı; güncel `K617.exe` donanım onayı bekleniyor |
| Redragon K617 (TR ISO) | `258A` / `0049` | 62 tuş Türkçe Q (`tr_iso`) | Üst akış Prizma'dan devralınan düzen tanımı |

---

## Kaynak ve Lisans

Bu proje **GPL-3.0-or-later** ile lisanslanmıştır ([LICENSE](LICENSE), [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)).  
**Mert Demirdöven** tarafından geliştirilen üst akış **Prizma** (`https://github.com/Guidin9/prizma`) projesi temel alınmıştır; özgün telif hakkı ve lisans bildirimleri korunmuştur.
