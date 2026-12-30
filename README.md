# Ayna 0.1.0-alpha.1 • Windows 10/11

Türkçe, tek seferlik uygulama ve tercih aktarımı. Rust ve Tauri 2 kullanır. Arayüz HTML, CSS ve JavaScript ile yazıldı. Bulut hesabı veya kalıcı arka plan hizmeti yoktur. Bu bir geliştirme sürümüdür. Rust derlemesi ve cihazlar arası deneme henüz doğrulanmadı. Önce iki test hesabında deneyin.

## Önizleme ve derleme

ui/index.html dosyasını tarayıcıda açınca yalnızca örnek veriler kullanılır. Demo hiçbir dosyayı, uygulamayı veya Windows ayarını değiştirmez.

Windows x64 üzerinde güncel Rust stable MSVC ve Cargo, Visual Studio C++ masaüstü derleme araçları, Windows SDK ve Edge WebView2 Runtime gerekir. Kurulum yönergesi https://v2.tauri.app/start/prerequisites/
Her iki bilgisayarda App Installer / WinGet çalışmalı. Terminalde winget list ile kontrol edin. Paket ve kaynak koşullarını inceleyin. İnternet ve kaynak erişimi gerekir.

Proje dizininde PowerShell açın.

~~~powershell
cargo test
cargo build --release
.\target\release\ayna.exe
~~~

Oluşan target\release\ayna.exe dosyasını iki bilgisayara kopyalayın. Normal kullanıcı olarak çalıştırın. Bazı kurucular yönetici onayı isteyebilir. Node.js yalnızca isteğe bağlı arayüz testi için gerekir (node test.cjs). GitHub Actions kullanıyorsanız, proje dosyaları depo kökünde olunca .github/workflows/windows.yml aynı testleri ve derlemeyi çalıştırarak EXE çıktısını saklar.

## Kullanım

1. Kaynakta Gönder bölümünü açın. WinGet paketleri seçilebilir. Kimliği kontrol edin. Tümü düğmesi filtreler arasında geçer. Görünenleri seç yalnızca o anki filtredeki seçilebilir kayıtları etkiler. Windows tercihleri ayrı bir satırdır. Uygulama ayarları anahtarından bağımsızdır.
2. Yerel ağ için hedefte Al → Yerel ağ → Kod oluştur yolunu izleyin. Özel IPv4 ağınızda TCP 42176 bağlantısına izin verilmelidir. Kodu yalnızca güvenilir kaynak cihazla paylaşın. Kaynakta Yerel ağ → Yükle ile IP/kod satırını eksiksiz girin. Kod tek kullanım için 180 saniye geçerlidir. VPN veya birden çok ağ bağdaştırıcısı yanlış IP seçimine neden olabilir.
3. USB için kaynakta USB / Dosya → Yükle ile .ayna dosyasını kaydedin. Anahtarı ayrı ve güvenli bir kanaldan iletin. Hedefte Al → USB / Dosya → Dosya aç üzerinden anahtarı girip dosyayı seçin. Anahtar kaybolursa paketi yeniden oluşturun. Dosya ve anahtar tekrar kullanılabilir. İşiniz bitince koruyun veya silin.
4. Hedefte uygulamaları kapatın. Kimlikleri ve değerleri kontrol edin. Yalnızca güvendiğiniz paketleri onaylayın. Onay tüm liste içindir. Değişiklik gerekiyorsa Vazgeç ile reddedip kaynaktan yeni liste gönderin. Onay, WinGet kaynak ve paket sözleşmelerinin kabulünü içerir. İlgili koşulları önceden winget show --id VideoLAN.VLC --exact --source winget gibi bir komutla her paket için inceleyin.
5. Hedefte sonuçları satır satır izleyin. Kaynaktaki teslim bildirimi kurulum sonucu içermez. Tercihler için oturumu veya uygulamayı yeniden açmak gerekebilir.

## Kapsam

- WinGet export eşleşmeleri ile Windows kayıt defteri, Başlat menüsü ve geçerli kullanıcının AppX kayıtları taranır. Ek kayıtlar bilgi amaçlıdır. Mükerrer adlar olabilir. Taşınabilir uygulamalar, özel kurucular ve bazı Store paketleri eksik kalabilir. WinGet kaynağında eşleşmeyenler otomatik kurulmaz. Paket kimlikleri güvenli bir karakter alt kümesiyle sınırlıdır.
- USB dosyası çevrimdışı kurucu içermez. WinGet hedefe uygun mevcut sürümü indirir. Kurulu sürümün yükseltilmesi istenmez. Kurulu paketler için ayarlar yine uygulanabilir. Sessiz kurulumu desteklemeyenler ve lisanslı uygulamalar ayrıca işlem gerektirebilir.
- VS Code, VS Code Insiders, Cursor, VSCodium ve Windsurf için varsayılan kullanıcı settings.json dosyasındaki desteklenen yazı tipi, tema adı, girinti, satır numarası ve görünüm tercihleri aktarılır. Eklentiler ve özel temaların kendisi taşınmaz. Windows Terminal ve Preview için standart paket konumundaki sekme, tema ve kopyalama tercihleri desteklenir. Windows için açık/koyu görünüm, saydamlık, gizli dosya ve uzantı görünümü gibi değerler aktarılabilir. Tam izin listesi src/settings.rs içindedir. Yalnızca açıkça kaydedilmiş ve doğrulanmış değerler alınır. Destekli bir uygulamada değer bulunmayabilir.
- Oturumlar, kişisel belgeler, parola depoları, tarayıcı profilleri, lisanslar, komutlar, sürücüler ve tüm AppData dizini aktarılmaz. İçerik ChaCha20-Poly1305 ile şifrelenir. Kodu bilen kişi paket oluşturabilir. Ağ teslim yanıtı cihaz kimliğini doğrulamaz. Paket üst sınırı 2 MB ve 500 satırdır.
- Ayar birleştirmesi hedefteki diğer JSON alanlarını korumayı amaçlar. Yorumlar ve biçimlendirme kaybolur. Önceki yerel dosyanın tamamı ve mevcut desteklenen Windows değerleri %LOCALAPPDATA%\Ayna\Yedekler altında şifresiz saklanır. Bu yedekler özel veriler barındırabilir. Paylaşmayın. Geri dönmek için uygulamayı kapatıp ilgili yedeği özgün settings.json konumuna kopyalayın. Windows yedeği .reg değildir. src/settings.rs içindeki HKCU yollarında eski değerleri elle geri yükleyin. Önceden olmayan değerler yedekte yer almaz. Otomatik geri alma yoktur. Kısmi hata daha önce biten işlemleri geri çevirmez.

## İlk cihaz testi

İki temiz test hesabında önce yalnız bir paket seçin. Ağ aktarımını hedefte reddedip değişiklik olmadığını kontrol edin. Yeni kod ile onaylayın ve winget list ile doğrulayın. USB için yanlış anahtarı, değiştirilmiş dosyayı ve doğru anahtarı ayrı ayrı deneyin. Son olarak farklı yazı tipi değerleri olan iki düzenleyicide yedeği ve hedef tercihlerini kontrol edin.

## Sürüm yönetimi

Ana dal main. Yeni geliştirmeler için ayrı dal açın. Her değişiklikte testleri ve Windows derlemesini Actions bölümünden izleyin. Derleme çıktısındaki Cargo.lock dosyasını inceleyip ilk başarılı derlemeden sonra depoya ekleyin.

Yeni bir sürüm için Cargo.toml ve tauri.conf.json içindeki sürüm numaralarını birlikte güncelleyin. CHANGELOG.md dosyasına değişiklikleri yazın. main dalında Actions → Windows → Run workflow altında yayımlama kutusunu seçin. Alternatif olarak aynı sürümün başına v ekleyip Git etiketi gönderin. İki yöntemi aynı sürüm için birlikte kullanmayın.

Örneğin v0.1.0-alpha.1 ön sürümdür. Sonraki deneme v0.1.0-alpha.2 olabilir. v0.1.0 kararlı sürüm olarak yayımlanır. Test veya derleme başarısız olursa sürüm oluşturulmaz. EXE imzasızdır. İndirdiğiniz dosyanın özetini Get-FileHash ile SHA256SUMS.txt dosyasına karşı kontrol edin.
