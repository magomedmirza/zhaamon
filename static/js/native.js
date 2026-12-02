/* ═══════════════════════════════════════════════════════════════════════════
   native.js — jembatan ke aplikasi Android (bridge.js)

   Di browser biasa semua fungsi menjadi no-op yang aman, kecuali print()
   yang jatuh ke window.print().
   ═══════════════════════════════════════════════════════════════════════════ */

/* global ZhaaMon — didefinisikan bridge.js di APK Android */

export function ZM() {
  return window.ZhaaMon || {
    isAndroid: false,
    version: () => null,
    print: () => window.print(),
    share: () => {},
    saveText: () => {},
    toast: () => {},
    setTheme: () => {},
  };
}
