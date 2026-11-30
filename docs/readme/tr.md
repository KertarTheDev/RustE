# RustE

[English](../../README.md) · [Diğer diller](../../README.md#languages)

RustE, araç kullanabilen yapay zekâ ajanları için Rust ile yazılmış bir çalışma ortamıdır. Yerel çalışmayı önceliklendirir. Bir ajanı komut satırından başlatabilir veya SDK ile kendi Rust uygulamana ekleyip araçlarını ve depolama yöntemini kendin belirleyebilirsin.

## RustE ile neler yapabilirsin?

- Çalışma dizinini, sistem talimatlarını, modelin adresini ve izin verilen araçları bir profilde belirle. Geçerli izinleri terminalde inceleyip onayla. Ardından aynı profili etkileşimli olarak veya terminal gerektirmeyen otomasyonlarda kullanabilirsin.
- Ajanın proje dosyalarını listelemesine, okumasına ve aramasına izin ver. Yazmayı etkinleştirirsen desteklenen değişiklikleri çalışma alanı günlüğüyle geri alabilirsin.
- Dosya sistemi erişimi yalıtılmış yerel MCP araçları ekle. Doğrudan ağ bağlantısı açık onay gerektirir. Bağlantı bilgileri özel bir rapora kaydedilir. Başlatma, ayarları inceleme ve onaylama çevrimdışı çalışır.

## Linux’ta hızlı başlangıç

Linux x86-64 arşivini ve `SHA256SUMS` dosyasını [GitHub sürümlerinden](https://github.com/KertarTheDev/RustE/releases) indir. v0.1.0 çalıştırılabilir dosyası için glibc 2.39 veya daha yenisi ve `openat2` ile procfs desteği olan bir çekirdek gerekir. Yerleşik araçlar Bubblewrap ya da slirp4netns olmadan çalışır.

~~~sh
sha256sum --strict --ignore-missing --check SHA256SUMS &&
  tar -xzf ruste-v0.1.0-linux-x86_64.tar.gz &&
  ./ruste-v0.1.0-linux-x86_64/ruste init my-agent &&
  cd my-agent
~~~

`ruste.toml` dosyasında OpenAI uyumlu sunucunun adresini `model.base_url` alanına, modelin adını `model.model` alanına yaz. Sunucu kendi bilgisayarında çalışıyorsa `http://127.0.0.1:8080/v1` gibi bir adres kullanabilirsin. Sunucu bir API anahtarı istiyorsa `RUSTE_API_KEY` ortam değişkenini ayarla. Ajanın talimatlarını `SYSTEM.md` dosyasına yaz.

~~~sh
../ruste-v0.1.0-linux-x86_64/ruste doctor
../ruste-v0.1.0-linux-x86_64/ruste permissions
../ruste-v0.1.0-linux-x86_64/ruste run
~~~

RustE istediğinde profili inceleyip onayla ve ilk görevi yaz. [İngilizce kullanım kılavuzu](../user.md) terminal olmadan çalıştırmayı, değişiklikleri geri almayı ve MCP eklentilerinin gereksinimlerini anlatır.

## Rust uygulamana ekle

Çevrimdışı SDK’da kütüphaneler, sürümleri sabitlenmiş bağımlılıklar ve bağımsız bir örnek uygulama bulunur. SDK’yı açtıktan sonra Rust 1.89 veya daha yeni bir sürümle aşağıdaki yankı örneğini çalıştırabilirsin. Model sunucusu gerekmez.

~~~sh
cargo run --locked --offline -p local-agent-core --example echo -- hello
~~~

[Entegrasyon kılavuzu](../embedding.md) · [Yapılandırma](../configuration.md) · [Sürüm yayımlama](../release.md)

## Proje ve destek

RustE, MIT lisansıyla dağıtılır. Pi kökenli bileşenlerin telif bildirimleri ve kaynak bağlantıları korunur. Üçüncü taraf bağımlılıklar kendi lisanslarına tabidir.

[Değişiklik günlüğü](../../CHANGELOG.md) · [Katkıda bulun](../../CONTRIBUTING.md) · [Davranış kuralları](../../CODE_OF_CONDUCT.md) · [Güvenlik açığı bildir](../../SECURITY.md) · [Lisans](../../LICENSE) · [Kaynaklar ve katkılar](../attribution.md)
