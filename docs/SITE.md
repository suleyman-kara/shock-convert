# Tanıtım sitesi

Kaynak `site/` (React + Vite + TypeScript). `main`'e her birleşmede `site` iş akışı derleyip
GitHub Pages'e (`gh-pages` dalının kökü) yayınlar. Kurulum dosyaları aynı dalda `download/vX.Y.Z/`
altındadır (`publish-download` iş akışı); site indirme düğmesini çalışma anında
`download/latest.json` dosyasından okur, yani yeni sürüm için sitenin yeniden derlenmesi gerekmez.

```
cd site
npm ci
npm run dev      # http://localhost:5173
npm run build    # site/dist
```

Site İngilizce. Ana sayfa ve etkileşimli örnekler `site/src/App.tsx`, özellikler ve sık sorulan sorular `site/src/i18n.ts` içinde. Görüntü ve PDF örnekleri tarayıcıda dosya işlemez. PDF birleştirme 1.0.0 ve sonraki sürümlerde kullanılabilir.

## Görsel kimlik

Logo kaynağı `assets/icon.svg`. Site klasöründe `npm ci` ardından `npm run icons` çalıştırın. Komut 512 piksel PNG, 16–256 piksel arası on boyut içeren Windows ICO ve sitenin simgelerini üretir. Üretilen dosyaları kaynakla birlikte sürüm kontrolüne ekleyin. Uygulama pencereleri aynı SVG’yi derleme sırasında içerir.

Kobalt mavisi `#2648F5` ana işlemlerde, lacivert `#101833` metinlerde, nane yeşili `#6CFFE0` koyu zeminlerde kullanılır. Site Manrope yazı tipini yerel olarak sunar. Windows pencereleri Segoe UI kullanır.

Sürüm bilgisi okunamazsa uygulama 1.0.0 kurulum paketini gösterir. Yayın sonrasında `App.tsx` içindeki yedek sürümü ve indirme bağlantılarını kontrol edin.

## Alan adı

Site https://shockconvert.suleymankara.com adresinde yayında. Bağlarken izlenen adımlar:

1. **DNS:** alan adınızın DNS panelinde bir `CNAME` kaydı ekleyin:
   `shockconvert` → `suleyman-kara.github.io` (sonunda repo adı **olmadan**).
2. **GitHub:** repo **Settings → Pages → Custom domain** alanına `shockconvert.suleymankara.com`
   yazıp kaydedin. GitHub `gh-pages` dalına bir `CNAME` dosyası ekler; iş akışlarımız bu dosyayı korur.
3. DNS doğrulanınca **Enforce HTTPS** kutusunu işaretleyin (sertifika birkaç dakika ile birkaç saat
   içinde hazır olur).
4. Önerilir: GitHub hesabınızın **Settings → Pages → Verified domains** bölümünden
   `suleymankara.com` alan adını doğrulayın. Böylece başka biri bu alan adına ait bir alt alan adını
   kendi deposuna bağlayamaz.

