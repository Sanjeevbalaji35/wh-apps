# Wachsen Hoch apps

Install Wachsen Hoch (WH) on your computer or Android phone, without an app store.
The apps open https://app.wachsenhoch.in in their own window, so they always run the latest WH.

| Device | Download |
|---|---|
| Windows | [WH-Windows-Setup.exe](https://github.com/Sanjeevbalaji35/wh-apps/releases/latest/download/WH-Windows-Setup.exe) |
| Mac | [WH-Mac.dmg](https://github.com/Sanjeevbalaji35/wh-apps/releases/latest/download/WH-Mac.dmg) |
| Linux | [WH-Linux.AppImage](https://github.com/Sanjeevbalaji35/wh-apps/releases/latest/download/WH-Linux.AppImage) or [WH-Linux.deb](https://github.com/Sanjeevbalaji35/wh-apps/releases/latest/download/WH-Linux.deb) |
| Android | [WH-Android.apk](https://github.com/Sanjeevbalaji35/wh-apps/releases/latest/download/WH-Android.apk) |
| iPhone / iPad | Open https://app.wachsenhoch.in in Safari → Share → **Add to Home Screen** (Apple allows no other way outside the App Store) |

## First install

The apps are not signed yet, so the system asks once:

- **Windows:** "Windows protected your PC" → **More info** → **Run anyway**.
- **Mac:** open the .dmg, drag WH to Applications, open it; if macOS refuses, go to **System Settings → Privacy & Security** → **Open Anyway**.
- **Linux:** AppImage: right-click → Properties → allow running as a program (or `chmod +x WH-Linux.AppImage`). Debian/Ubuntu: `sudo apt install ./WH-Linux.deb`.
- **Android:** allow your browser to "install unknown apps" when asked, then install.

## Making a release

Actions → **Build and release the apps** → **Run workflow**, with the next version (e.g. `1.0.1`).
It builds Windows, Mac and Linux (and Android once its signing key is set) and attaches them to the release.
WH's own changes reach the apps without a new release; a release is only needed when the app shell changes (icon, name, window).

### Android signing key (once)

Android apps must be signed, always with the same key. Make it once (Cloud Shell has `keytool`):

```bash
keytool -genkeypair -v -keystore wh-android.keystore -alias wh -keyalg RSA -keysize 2048 -validity 10000
base64 -w0 wh-android.keystore > wh-android.keystore.b64
keytool -list -v -keystore wh-android.keystore -alias wh | grep SHA256
```

Keep `wh-android.keystore` and its password safe (losing it means users must reinstall the app).
Add repository secrets (Settings → Secrets and variables → Actions): `ANDROID_KEYSTORE_BASE64` (the .b64 file's content),
`ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS` (`wh`), `ANDROID_KEY_PASSWORD`.
The SHA256 fingerprint goes in WH's `/.well-known/assetlinks.json`, so Android opens WH full screen without a browser bar.

## What's inside

- `desktop/`: a [Tauri](https://tauri.app) app (Windows, Mac, Linux), about 3 to 10 MB. Links to other sites open in your browser.
- `android/`: a Trusted Web Activity (Google's way to ship a website as an Android app), with notifications.
