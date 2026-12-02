package zhaamon.zhaa.web.id

import android.annotation.SuppressLint
import android.app.Activity
import android.app.AlertDialog
import android.content.ContentValues
import android.content.res.Configuration
import android.content.Intent
import android.graphics.Color
import android.os.Build
import android.os.Bundle
import android.os.Environment
import android.os.Handler
import android.os.Looper
import android.print.PrintAttributes
import android.print.PrintManager
import android.provider.MediaStore
import android.util.Base64
import android.view.Gravity
import android.view.View
import android.view.WindowInsets
import android.view.WindowInsetsController
import android.view.WindowManager
import android.webkit.JavascriptInterface
import android.webkit.WebResourceRequest
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.TextView
import android.widget.Toast
import java.io.File
import java.net.HttpURLConnection
import java.net.URL
import java.util.Locale

/**
 * Membuka UI ZhaaMon di dalam aplikasi (WebView), bukan di browser eksternal.
 *
 * Server Rust (`libzhaamon_server.so`) tetap dijalankan lewat ProcessBuilder —
 * cara ini sudah terbukti bekerja tanpa root maupun Termux. WebView memuat
 * http://127.0.0.1:PORT, dan jembatan `Android.*` disediakan untuk fungsi yang
 * tidak didukung WebView (cetak, simpan CSV, bagikan).
 */
class MainActivity : Activity() {

    private val port = 8788
    private val baseUrl: String get() = "http://127.0.0.1:$port"

    private var serverProcess: Process? = null
    private lateinit var webView: WebView
    private lateinit var overlay: LinearLayout
    private lateinit var status: TextView
    private lateinit var progress: ProgressBar
    private lateinit var root: FrameLayout

    private val ui = Handler(Looper.getMainLooper())

    private val startingStatus = Pair("Memulai server...", "Starting server...")
    private var statusPair: Pair<String, String> = startingStatus

    // Native language choice is independent from the locale stored by the web UI.
    private fun nativeLocale(): String {
        val saved = getSharedPreferences("zhaamon", MODE_PRIVATE).getString("locale", null)
        if (saved == "id" || saved == "en") return saved
        return if (Locale.getDefault().language == "id") "id" else "en"
    }

    private fun tr(id: String, en: String): String = if (nativeLocale() == "id") id else en

    private fun showStatus(id: String, en: String) {
        statusPair = Pair(id, en)
        status.text = tr(id, en)
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        siapkanEdgeToEdge()
        val systemLight = (resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK) != Configuration.UI_MODE_NIGHT_YES
        val light = getSharedPreferences("zhaamon", MODE_PRIVATE).getBoolean("light", systemLight)
        setContentView(buildLayout(light))
        pasangInset(root)
        terapkanTema(light)
        setupWebView()
        startServer()
    }

    // ── Inset sistem (status bar, notch, navigation bar, keyboard) ──────────
    /**
     * targetSdk 35 memaksa edge-to-edge: WebView digambar sampai ke bawah
     * status bar dan notch. WebView tidak menerjemahkan inset sistem ke
     * `env(safe-area-inset-*)` di CSS, jadi inset dipasang sebagai padding
     * pada root view. Isi aplikasi dengan begitu selalu berada di area aman.
     */
    private fun siapkanEdgeToEdge() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            window.setDecorFitsSystemWindows(false)
        } else {
            @Suppress("DEPRECATION")
            window.decorView.systemUiVisibility = (
                View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                    or View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                    or View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                )
        }
        window.statusBarColor = Color.TRANSPARENT
        window.navigationBarColor = Color.TRANSPARENT
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            window.isNavigationBarContrastEnforced = false
        }
        window.setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE)
    }

    private fun pasangInset(view: View) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            view.setOnApplyWindowInsetsListener { v, insets ->
                val bars = insets.getInsets(
                    WindowInsets.Type.systemBars()
                        or WindowInsets.Type.displayCutout()
                        or WindowInsets.Type.ime()
                )
                v.setPadding(bars.left, bars.top, bars.right, bars.bottom)
                WindowInsets.CONSUMED
            }
        } else {
            @Suppress("DEPRECATION")
            view.setOnApplyWindowInsetsListener { v, insets ->
                v.setPadding(
                    insets.systemWindowInsetLeft,
                    insets.systemWindowInsetTop,
                    insets.systemWindowInsetRight,
                    insets.systemWindowInsetBottom
                )
                @Suppress("DEPRECATION")
                insets.consumeSystemWindowInsets()
            }
        }
        view.requestApplyInsets()
    }

    /** Samakan warna area sistem dengan tema web (dipanggil dari bridge). */
    private fun terapkanTema(terang: Boolean) {
        val bg = getColor(if (terang) R.color.zhaamon_paper else R.color.zhaamon_bg)
        webView.setBackgroundColor(bg)
        if (::root.isInitialized) root.setBackgroundColor(bg)
        window.statusBarColor = Color.TRANSPARENT
        window.navigationBarColor = Color.TRANSPARENT

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            val controller = window.insetsController ?: return
            val mask = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS or
                WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS
            controller.setSystemBarsAppearance(if (terang) mask else 0, mask)
        } else {
            @Suppress("DEPRECATION")
            var flags = window.decorView.systemUiVisibility
            @Suppress("DEPRECATION")
            val terangFlag = View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR or
                (if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O)
                    View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR else 0)
            @Suppress("DEPRECATION")
            flags = if (terang) flags or terangFlag else flags and terangFlag.inv()
            @Suppress("DEPRECATION")
            window.decorView.systemUiVisibility = flags
        }
    }

    // ── Tata letak ────────────────────────────────────────────────────────────
    private fun buildLayout(light: Boolean): View {
        val textColor = getColor(if (light) R.color.zhaamon_bg else R.color.zhaamon_paper)
        val muted = getColor(if (light) R.color.zhaamon_muted_light else R.color.zhaamon_muted_dark)
        webView = WebView(this)

        val logo = ImageView(this).apply {
            // Pakai ikon launcher aplikasi sebagai logo splash.
            setImageResource(resources.getIdentifier("ic_launcher", "mipmap", packageName))
        }

        val title = TextView(this).apply {
            text = "ZhaaMon"
            gravity = Gravity.CENTER
            textSize = 28f
            setTextColor(textColor)
            setPadding(0, 16, 0, 4)
            setTypeface(null, android.graphics.Typeface.BOLD)
        }
        val tagline = TextView(this).apply {
            text = tr("Manajemen hotspot MikroTik", "MikroTik hotspot management")
            gravity = Gravity.CENTER
            textSize = 13f
            setTextColor(muted)
            setPadding(0, 0, 0, 24)
        }

        status = TextView(this).apply {
            text = tr(startingStatus.first, startingStatus.second)
            gravity = Gravity.CENTER
            textSize = 12f
            setTextColor(muted)
            setPadding(48, 8, 48, 24)
        }
        progress = ProgressBar(this).apply {
            isIndeterminate = true
            indeterminateTintList = android.content.res.ColorStateList.valueOf(if (light) textColor else getColor(R.color.zhaamon_primary))
        }

        overlay = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER
            setBackgroundColor(getColor(if (light) R.color.zhaamon_paper else R.color.zhaamon_bg))
            val lpLogo = LinearLayout.LayoutParams(160, 160).apply { gravity = Gravity.CENTER; bottomMargin = 8 }
            addView(logo, lpLogo)
            addView(title)
            addView(tagline)
            addView(progress, LinearLayout.LayoutParams(72, 72))
            addView(status)
        }

        val penuh = FrameLayout.LayoutParams(
            FrameLayout.LayoutParams.MATCH_PARENT,
            FrameLayout.LayoutParams.MATCH_PARENT
        )
        val root = FrameLayout(this).also { this.root = it }
        root.addView(webView, penuh)
        root.addView(overlay, penuh)
        return root
    }

    // ── WebView ───────────────────────────────────────────────────────────────
    @SuppressLint("SetJavaScriptEnabled")
    private fun setupWebView() {
        webView.settings.apply {
            javaScriptEnabled = true
            domStorageEnabled = true
            allowFileAccess = false
            allowContentAccess = false
            setSupportZoom(false)
            cacheMode = WebSettings.LOAD_DEFAULT
        }
        webView.addJavascriptInterface(Bridge(), "Android")
        webView.webViewClient = object : WebViewClient() {
            override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
                val host = request.url.host ?: return true
                // Hanya origin loopback yang boleh dimuat di dalam aplikasi.
                if (host == "127.0.0.1" || host == "localhost") return false
                startActivity(Intent(Intent.ACTION_VIEW, request.url))
                return true
            }

            override fun onPageFinished(view: WebView, url: String) {
                overlay.visibility = View.GONE
            }
        }
    }

    private fun loadUi() {
        showStatus("Menyiapkan tampilan...", "Preparing interface...")
        webView.loadUrl(baseUrl)
    }

    // ── Server lokal ──────────────────────────────────────────────────────────
    private fun startServer() {
        Thread {
            try {
                val lib = File(applicationInfo.nativeLibraryDir, "libzhaamon_server.so")
                if (!lib.exists()) {
                    ui.post {
                        showStatus(
                            "Binary server tidak ditemukan:\n$lib",
                            "Server binary not found:\n$lib"
                        )
                    }
                    return@Thread
                }
                serverProcess?.destroy()

                val logFile = File(filesDir, "server.log")
                val process = ProcessBuilder(lib.absolutePath, "--port", port.toString())
                    .redirectErrorStream(true)
                    .redirectOutput(ProcessBuilder.Redirect.appendTo(logFile))
                    .apply {
                        // Folder data server (routers.json, dll) di storage privat app.
                        environment()["ZHAAMON_DATA_DIR"] = filesDir.absolutePath
                    }
                    .start()
                serverProcess = process

                val sehat = waitUntilHealthy()
                ui.post {
                    if (sehat && process.isAlive) loadUi()
                    else showStatus(
                        "Server gagal menyala.\nCek log:\n${logFile.absolutePath}",
                        "Server failed to start.\nCheck log:\n${logFile.absolutePath}"
                    )
                }
            } catch (e: Exception) {
                ui.post { showStatus("Error: ${e.message}", "Error: ${e.message}") }
            }
        }.start()
    }

    /** Poll /api/health sampai ±15 detik. */
    private fun waitUntilHealthy(): Boolean {
        repeat(30) {
            try {
                val conn = (URL("$baseUrl/api/health").openConnection() as HttpURLConnection).apply {
                    connectTimeout = 500
                    readTimeout = 500
                }
                conn.inputStream.use { return true }
            } catch (_: Exception) {
                Thread.sleep(500)
            }
        }
        return false
    }

    override fun onResume() {
        super.onResume()
        // Kalau proses server mati (dimatikan OS), nyalakan lagi lalu muat ulang.
        if (::webView.isInitialized && serverProcess?.isAlive == false) {
            overlay.visibility = View.VISIBLE
            showStatus("Menyalakan ulang server...", "Restarting server...")
            startServer()
        }
    }

    @Suppress("DEPRECATION", "OVERRIDE_DEPRECATION")
    override fun onBackPressed() {
        if (::webView.isInitialized && webView.canGoBack()) {
            webView.goBack()
            return
        }
        AlertDialog.Builder(this)
            .setTitle(tr("Keluar dari ZhaaMon?", "Exit ZhaaMon?"))
            .setMessage(tr("Server lokal akan dihentikan.", "The local server will be stopped."))
            .setPositiveButton(tr("Keluar", "Exit")) { _, _ -> finish() }
            .setNegativeButton(tr("Batal", "Cancel"), null)
            .show()
    }

    override fun onDestroy() {
        serverProcess?.destroy()
        if (::webView.isInitialized) {
            webView.removeJavascriptInterface("Android")
            webView.destroy()
        }
        super.onDestroy()
    }

    // ── Jembatan ke UI web (lihat static/bridge.js) ───────────────────────────
    private inner class Bridge {

        @JavascriptInterface
        fun version(): String = try {
            packageManager.getPackageInfo(packageName, 0).versionName ?: ""
        } catch (_: Exception) {
            ""
        }

        @JavascriptInterface
        fun printPage() {
            ui.post { cetak() }
        }

        @JavascriptInterface
        fun share(teks: String, judul: String) {
            ui.post { bagikan(teks, judul) }
        }

        @JavascriptInterface
        fun saveFile(nama: String, mime: String, base64: String) {
            ui.post { simpan(nama, mime, base64) }
        }

        @JavascriptInterface
        fun toast(pesan: String) {
            ui.post { Toast.makeText(this@MainActivity, pesan, Toast.LENGTH_SHORT).show() }
        }

        @JavascriptInterface
        fun setTheme(light: Boolean) {
            getSharedPreferences("zhaamon", MODE_PRIVATE).edit().putBoolean("light", light).apply()
            ui.post { terapkanTema(light) }
        }

        @JavascriptInterface
        fun setLocale(locale: String) {
            if (locale != "id" && locale != "en") return
            getSharedPreferences("zhaamon", MODE_PRIVATE).edit()
                .putString("locale", locale).apply()
            ui.post {
                if (::overlay.isInitialized && overlay.visibility == View.VISIBLE) {
                    showStatus(statusPair.first, statusPair.second)
                }
            }
        }
    }

    /** WebView tidak mendukung window.print() — pakai PrintManager. */
    private fun cetak() {
        val manager = getSystemService(PRINT_SERVICE) as PrintManager
        val adapter = webView.createPrintDocumentAdapter("ZhaaMon")
        manager.print("ZhaaMon", adapter, PrintAttributes.Builder().build())
    }

    private fun bagikan(teks: String, judul: String) {
        val intent = Intent(Intent.ACTION_SEND).apply {
            type = "text/plain"
            putExtra(Intent.EXTRA_SUBJECT, judul)
            putExtra(Intent.EXTRA_TEXT, teks)
        }
        startActivity(Intent.createChooser(intent, judul))
    }

    /** Simpan CSV: MediaStore (Android 10+) atau folder app (di bawahnya). */
    private fun simpan(nama: String, mime: String, base64: String) {
        val namaAman = nama.replace(Regex("[^A-Za-z0-9._-]"), "_")
        try {
            val bytes = Base64.decode(base64, Base64.DEFAULT)
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                val values = ContentValues().apply {
                    put(MediaStore.Downloads.DISPLAY_NAME, namaAman)
                    put(MediaStore.Downloads.MIME_TYPE, mime)
                    put(MediaStore.Downloads.IS_PENDING, 1)
                }
                val uri = contentResolver.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, values)
                    ?: throw IllegalStateException(
                        tr("MediaStore menolak permintaan", "MediaStore rejected the request")
                    )
                contentResolver.openOutputStream(uri)?.use { it.write(bytes) }
                values.clear()
                values.put(MediaStore.Downloads.IS_PENDING, 0)
                contentResolver.update(uri, values, null, null)
                Toast.makeText(
                    this,
                    tr("Tersimpan di folder Download: ", "Saved in Downloads: ") + namaAman,
                    Toast.LENGTH_LONG
                ).show()
            } else {
                val dir = getExternalFilesDir(Environment.DIRECTORY_DOWNLOADS) ?: filesDir
                val berkas = File(dir, namaAman)
                berkas.writeBytes(bytes)
                Toast.makeText(
                    this,
                    tr("Tersimpan: ", "Saved: ") + berkas.absolutePath,
                    Toast.LENGTH_LONG
                ).show()
            }
        } catch (e: Exception) {
            Toast.makeText(
                this,
                tr("Gagal menyimpan: ", "Failed to save: ") + e.message,
                Toast.LENGTH_LONG
            ).show()
        }
    }
}
