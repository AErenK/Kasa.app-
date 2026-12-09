# Kasa Finans Pro

**Kasa Finans Pro**, tamamen **saf Rust (`eframe` / `egui`)** ile geliştirilmiş, HTML/JS veya veritabanı sunucusu gerektirmeyen, hızlı ve yerel bir kişisel bütçe, varlık ve finansal analiz masaüstü uygulamasıdır.

## Öne Çıkan Özellikler

- **Genel Bakış (Dashboard) & Finansal Sağlık**
  - Toplam Gelir, Toplam Gider, Net Akış ve Tasarruf Oranı için 4 KPI kartı.
  - `egui::Painter` ile sıfırdan çizilen, fareyle üzerine gelindiğinde detay gösteren **Kategori Pasta (Donut) Grafiği**, **Aylık Gelir/Gider Çubuk Grafiği** ve **Kümülatif Net Birikim Çizgi Grafiği**.
  - Tasarruf oranı ve bütçe uyumuna göre dinamik **0–100 Finansal Sağlık Puanı** ve akıllı harcama içgörüleri.
- **Gelişmiş İşlem Yönetimi**
  - Hesap, kategori, işlem türü ve anahtar kelimeye göre anlık filtreleme + 4 sıralama modu.
  - Filtrelenmiş işlemlerin anlık Gelir / Gider / Net özeti.
  - Açılır pencereden **Düzenleme**, tek tıkla bugünkü tarihle **Çoğaltma** ve **Silme**.
- **Çoklu Hesap & Birikim Hedefleri**
  - Nakit, Banka Hesabı ve Kredi Kartı bakiyelerini ayrı takip etme ve hesaplar arası transfer.
  - İlerleme çubuklu birikim hedefleri (kumbara) ve kısmi katkı ekleme.
- **Borç & Alacak Takibi**
  - Kişi veya kurum bazlı borç/alacak kayıtları, vade takibi ve kısmi ödeme işleme.
- **Bütçe Limitleri & Ödeme Takvimi**
  - Kategori bazlı aylık harcama limitleri ve aşım uyarıları.
  - Maaş, kira, fatura gibi tekrarlayan işlemler için gün sırasına göre ödeme takvimi ve tek tıkla **"Bu Aya Uygula"** desteği.
- **Kapsamlı Ayarlar, Yedekleme & CSV**
  - Koyu (*Midnight*) ve Açık (*Porcelain*) tema, 4 vurgu rengi, para birimi seçimi (`TRY`, `USD`, `EUR`, `GBP`), arayüz ölçekleme (`0.9x`–`1.25x`) ve tasarruf hedefi ayarı.
  - Tarih damgalı yedek alma ve banka ekstresi CSV içe/dışa aktarma.

## Proje Yapısı

```text
kasa-gui/
├── Cargo.toml            # Proje ve eframe bağımlılığı
├── build_macos_app.sh    # Doğrudan çift tıklanabilir Kasa.app paketleyici
├── .gitignore
└── src/
    ├── main.rs           # Uygulama döngüsü, 6 sekme, formlar ve klavye kısayolları
    ├── model.rs          # Hesap, işlem, hedef, borç, bütçe, tekrarlayan kural ve ayar modelleri
    ├── storage.rs        # Kalıcı veri (KASA_V3), yedekleme ve CSV içe/dışa aktarma
    ├── charts.rs         # Özel çizim Donut, Çubuk, Çizgi grafikleri ve KPI kartları
    └── theme.rs          # Koyu/Açık tema, vurgu renkleri, rozetler ve Retina ölçekleme
```

## Kurulum ve Çalıştırma

Sisteminizde Rust (`rustup` / `cargo`) kurulu olmalıdır.

```zsh
cd kasa-gui
cargo run
```

İlk açılışta sağ üstteki **Örnek Veri Yükle** butonuna basarak tüm grafikleri, hesapları ve hedefleri örnek verilerle inceleyebilirsiniz.

## macOS Uygulaması (`.app`) Olarak Paketleme

Uygulamayı bağımsız bir macOS `.app` paketine dönüştürüp doğrudan çalıştırmak için:

```zsh
chmod +x build_macos_app.sh
./build_macos_app.sh
open Kasa.app
```

> Verileriniz varsayılan olarak `~/Documents/KasaFinans/kasa_data.db` dosyasında saklanır (proje klasöründe mevcut bir `kasa_data.db` varsa öncelikli olarak o kullanılır).

## Klavye Kısayolları

| Kısayol | İşlev |
| :--- | :--- |
| `Cmd + 1` .. `Cmd + 6` (Windows/Linux'ta `Ctrl`) | Sekmeler arasında hızlı geçiş |
| `Esc` | Açık işlem düzenleme penceresini kapatma |

## Banka Ekstresi CSV İçe Aktarma Biçimi

`Ayarlar` sekmesinden hem Kasa dışa aktarım dosyalarını hem de standart banka ekstresi CSV dosyalarını (`;` veya `,` ayırıcılı) içe aktarabilirsiniz:

```csv
tarih;aciklama;tutar
2026-12-02;Migros Market Alisverisi;-845.50
2026-12-04;Elektrik Faturasi Otomatik Odeme;-620.00
2026-12-06;Freelance Proje Geliri;7500.00
```

Negatif tutarlar otomatik olarak **Gider**, pozitif tutarlar **Gelir** olarak işlenir ve açıklamaya göre kategori tahmini yapılır.
