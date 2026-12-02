/**
 * ZhaaMon — jembatan antara UI web dan aplikasi Android (WebView).
 *
 * Di browser biasa file ini hanya menyediakan implementasi fallback (Web Share
 * API, window.print(), unduhan lewat <a download>). Di dalam APK, objek
 * `window.Android` disuntikkan oleh MainActivity (JavascriptInterface) sehingga
 * fungsi yang sama dialihkan ke API Android yang sesungguhnya.
 *
 * Kontrak dengan sisi Android:
 *   Android.printPage()                 cetak halaman saat ini
 *   Android.share(text, title)          lembar berbagi Android
 *   Android.saveFile(name, mime, b64)   simpan file (CSV)
 *   Android.toast(msg)                  pesan singkat
 *   Android.version()                   versionName aplikasi
 *   Android.setTheme(light)             warna bilah sistem (status/nav)
 *   Android.setLocale(locale)           save native language choice
 */
(function () {
  'use strict';

  var native = window.Android;
  var isAndroid = !!(native && typeof native.printPage === 'function');

  /** Blob → base64 (Android butuh string, bukan Blob). */
  function blobToBase64(blob) {
    return new Promise(function (resolve, reject) {
      var reader = new FileReader();
      reader.onerror = function () { reject(reader.error); };
      reader.onload = function () {
        var url = String(reader.result);
        resolve(url.slice(url.indexOf(',') + 1)); // buang "data:...;base64,"
      };
      reader.readAsDataURL(blob);
    });
  }

  function downloadWeb(name, blob) {
    var a = document.createElement('a');
    a.href = URL.createObjectURL(blob);
    a.download = name;
    a.click();
    setTimeout(function () { URL.revokeObjectURL(a.href); }, 1000);
  }

  var ZhaaMon = {
    /** true bila berjalan di dalam APK (WebView + bridge tersedia). */
    isAndroid: isAndroid,

    /** Versi aplikasi Android, atau null di browser. */
    version: function () {
      return isAndroid ? native.version() : null;
    },

    /** Cetak halaman saat ini (voucher / laporan). */
    print: function () {
      if (isAndroid) native.printPage();
      else window.print();
    },

    /** Bagikan teks (kredensial voucher) ke aplikasi lain. */
    share: function (text, title) {
      if (isAndroid) {
        native.share(text, title || 'ZhaaMon');
      } else if (navigator.share) {
        navigator.share({ text: text, title: title || 'ZhaaMon' }).catch(function () {});
      } else {
        // Fallback terakhir: WhatsApp Web
        window.open('https://wa.me/?text=' + encodeURIComponent(text), '_blank');
      }
    },

    /** Simpan blob sebagai file (CSV) dan beri tahu pengguna bila gagal. */
    saveBlob: function (name, blob) {
      if (!isAndroid) {
        downloadWeb(name, blob);
        return Promise.resolve();
      }
      return blobToBase64(blob).then(function (b64) {
        native.saveFile(name, blob.type || 'application/octet-stream', b64);
      });
    },

    /** Unduh teks sebagai file (pembungkus saveBlob untuk CSV laporan). */
    saveText: function (name, text, mime) {
      return ZhaaMon.saveBlob(name, new Blob([text], { type: mime || 'text/csv;charset=utf-8' }));
    },

    toast: function (msg) {
      if (isAndroid) native.toast(String(msg));
    },

    /** Selaraskan warna bilah sistem Android dengan tema web. */
    setTheme: function (light) {
      if (isAndroid && typeof native.setTheme === 'function') native.setTheme(!!light);
    },

    setLocale: function (locale) {
      if (isAndroid && typeof native.setLocale === 'function') native.setLocale(String(locale));
    }
  };

  window.ZhaaMon = ZhaaMon;
})();
