# Installing happyTelex on your Mac

**Most people want the release:** download
[happyTelex.dmg](https://github.com/hy-ngo/happy-telex/releases/latest/download/happyTelex.dmg)
and follow [HUONG-DAN.md](HUONG-DAN.md) (in Vietnamese). It opens after one
"Open Anyway", and the Accessibility permission stays after updates (D64).

This page is for the two other ways, and for making a release (section C).

| | A. Test build from GitHub Actions | B. Build it yourself (signed build) |
|---|---|---|
| What you need | A GitHub account | Xcode Command Line Tools and Rust |
| Warning when you first open it | Yes ("Open Anyway", once per download) | No |
| Accessibility permission after an update | **Must be granted again** | Kept |
| Runs on | Apple silicon and Intel Macs | Your own Mac |

happyTelex needs macOS 12 or later.

**Use the ABC (or US) keyboard.** happyTelex types only when your input
source is ABC or US. Turn off other Vietnamese input methods, including
Apple's own Vietnamese (Telex, Simple Telex, VNI), or switch to ABC while
you use happyTelex. Under any other input source happyTelex pauses, its
menu bar icon dims, and its menu says "Tạm dừng: đang dùng bộ gõ khác".

Nothing you type is stored or sent anywhere. The app saves only two small
files: your learned words and your excluded apps
(`~/Library/Application Support/Happy Telex/`).

---

## A. Download a test build from GitHub Actions

Every change merged into `main` is built automatically.

1. Open the repository on GitHub, click **Actions**, then **Build Mac app**.
2. Click the newest run with a green tick whose branch is `main`.
3. Scroll to **Artifacts** at the bottom and click **Happy-Telex-…** to
   download it. You must be signed in to GitHub. Builds are kept for 30 days.
4. GitHub wraps the file in a second zip. Open the downloaded file. Inside is
   `happyTelex.app.zip`. Open that too, and you get **happyTelex.app**.
   (Safari may already have opened the outer zip for you.)
5. Quit any happyTelex that is running (menu bar icon › Quit).
6. Drag **happyTelex.app** into your **Applications** folder. Replace the old
   one if asked.

### Getting past the Gatekeeper warning

This build is not notarized by Apple, so macOS blocks it the first time.

1. Double-click **happyTelex** in Applications. macOS says it "cannot be
   opened" or "could not verify" the app. Click **Done** (or **OK**). Do not
   click "Move to Bin".
2. Open **System Settings › Privacy & Security**. Scroll down to the
   **Security** section. You will see a line about "happyTelex" being
   blocked. Click **Open Anyway** and enter your password.
3. Double-click happyTelex again and click **Open** in the dialog.

You have to do this once for each new download.

### Granting Accessibility

happyTelex reads the keys you press and types Vietnamese for you. macOS only
allows that with the **Accessibility** permission.

1. **First remove any old entry.** Open **System Settings › Privacy & Security
   › Accessibility**. If **happyTelex** is already in the list, select it and
   click the **−** button below the list. An old entry belongs to the old
   build; leaving it there makes the new build look allowed when it is not.
2. Open happyTelex. Its welcome window explains the permission. Click
   **Open System Settings** (Mở Cài đặt Hệ thống).
3. In the Accessibility list, turn on **happyTelex**. If it is not listed,
   click **+**, choose happyTelex from Applications, then turn it on.
4. The welcome window changes to say access is granted. Typing works straight
   away; no restart needed.

**After every update from GitHub you must do steps 1 to 4 again.** macOS ties
the permission to the exact build, and each CI build looks like a new app to
it. If Vietnamese typing stops working after an update, this is the reason.

---

## B. Build it yourself, signed with your own certificate

This keeps the Accessibility permission across rebuilds, so you grant it once.
It needs no Apple account.

### One-time setup

1. Install the Xcode Command Line Tools (skip if you have Xcode):

   ```bash
   xcode-select --install
   ```

2. Install Rust, if you have not already. Either from Homebrew
   (`brew install rust`) or from [rustup.rs](https://rustup.rs).

3. Create your signing certificate. From the repository folder:

   ```bash
   scripts/make-dev-cert.sh
   ```

   This puts a certificate called **happyTelex** in your login keychain
   and marks it as trusted for code signing. macOS asks for your password for
   that. The trust matters: with an untrusted certificate the app still builds,
   but macOS silently refuses its Accessibility permission (the welcome window
   then stays on "Waiting"). The certificate stays only in your keychain:
   nothing is written to the repository. Run it once. If the certificate
   already exists, the script never replaces it; it only adds the trust if
   that is missing (useful if you created the certificate with an older
   version of the script).

   If you made the older certificate called "Happy Telex Dev", run the script
   anyway: it creates "happyTelex" next to it. The first build signed with the
   new certificate needs the Accessibility reset below once. Then you can
   delete "Happy Telex Dev" in Keychain Access › My Certificates.

### Each build

From the repository folder:

```bash
scripts/build-mac.sh --native --sign "happyTelex"
```

- `--native` builds only for your Mac's processor. You need it if Rust came
  from Homebrew (Homebrew's Rust cannot build for Intel Macs). With rustup and
  both targets added, you can leave it out to build for both.
- The first time, macOS asks whether **codesign** may use the key
  "happyTelex". Enter your login password and click **Always Allow**.
- The app is put in `macos/build/happyTelex.app`.

Then quit the running happyTelex, copy the new app into **Applications**
(replace the old one), and open it.

### Accessibility with the signed build

- **The first time** you switch to the signed build (from a CI build or an
  older build), quit happyTelex and remove the old permission completely with
  this command in Terminal (it only touches happyTelex's entry):

  ```bash
  tccutil reset Accessibility dev.gethappy.happytelex
  ```

  Then open the app and grant the permission again, as in section A. Turning
  the old switch off and on again is not enough: macOS keeps the old build's
  fingerprint in that entry.
- **After that**, rebuilds signed with the same certificate keep the
  permission. macOS recognises the app by its id plus your certificate, not by
  the exact build.
- If you delete the certificate or create a new one, you have to grant the
  permission once more.

Gatekeeper does not block an app you built on your own Mac, so there is no
"Open Anyway" step here.

### Removing the certificate

Open **Keychain Access**, choose **login › My Certificates**, find
**happyTelex**, and delete it. Then reset the permission
(`tccutil reset Accessibility dev.gethappy.happytelex`).

---

## C. Make a public release (maintainers)

### Once: the release certificate

Run this yourself in Terminal, from the repository folder. It needs the GitHub
CLI, signed in (`gh auth login`). You choose a password.

```bash
scripts/make-release-cert.sh
```

It sets the two GitHub secrets that sign releases and writes your backup,
`happyTelex-release.p12`, to your home folder. Keep that file and the password
somewhere safe, such as a password manager. If the certificate is lost, the next release
needs a new certificate and every user must grant Accessibility again.

### Each release

1. For a new version number, change `CFBundleShortVersionString` in
   `scripts/build-mac.sh` through a pull request.
2. To try the .dmg first: GitHub › **Actions** › **Release Mac app** ›
   **Run workflow**, then download it from **Artifacts**.
3. Tag `main` with the same number (here 0.1.0):

   ```bash
   git fetch origin && git tag v0.1.0 origin/main && git push origin v0.1.0
   ```

4. After a few minutes a **draft** appears under **Releases**. Download its
   .dmg and install it, then press **Publish release**. Only now can others see
   it and does the download link point to it.

If you use your own build (section B) on the same Mac, the release is signed
with a different certificate: switching between the two needs the permission
reset described under Troubleshooting.

---

## Troubleshooting

- **Vietnamese typing does not work, or the welcome window stays on
  "Waiting" although happyTelex is turned on.** The permission belongs to a
  different build than the one running. Quit happyTelex, run
  `tccutil reset Accessibility dev.gethappy.happytelex`, open the app and
  grant the permission again.
- **Still "Waiting" with your own signed build.** The certificate is probably
  not trusted. Run `scripts/make-dev-cert.sh` again: it adds the missing trust
  (it asks for your password), then reset the permission as above. To check:
  `security find-identity -v -p codesigning` must list "happyTelex".
- **No happyTelex icon in the menu bar.** The app has no Dock icon; look for
  it in the menu bar. If the menu bar is crowded, the icon may be hidden behind
  the notch: quit some other menu bar apps.
- **Launch at login fails.** It may fail for an app outside
  **Applications**. Move the app there and try again.
