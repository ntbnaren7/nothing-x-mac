<h1 align="center">Nothing X for Mac, in the notch</h1>

<p align="center">
  Control your Nothing and CMF earbuds from the MacBook notch.<br>
  A redesign of <a href="https://github.com/yashraut362/nothing-x-mac">Nothing X for Mac and Windows</a> by <a href="https://yashraut.me"><b>Yash Raut</b></a>.
</p>

<p align="center">
  <img src="docs/media/notch-island/island-morph.gif" width="720" alt="The island opening from the notch">
</p>

Yash built the original app, and this fork stands on that work. I redesigned the
Mac UI and offered it back in
[PR #16](https://github.com/yashraut362/nothing-x-mac/pull/16).

## What I changed

- **Notch island:** closed, it shows battery and noise mode. One click shows each
  bud and the case, a second opens every control.
- **Island or menu bar:** asked on first launch, changeable in Quick Settings.
- **Nothing-style look:** icons redrawn to match Nothing's phone app, plus art
  for the CMF Buds Pro 2 and Nothing Ear (a).
- **My devices:** pick which connected earbuds to control.
- **Smart Dial controls** and Ultra Bass for the CMF Buds Pro 2.
- **Bluetooth fixes:** commands always go to the device on screen, less
  background scanning, and nothing left running after you quit.

| Island | Menu bar |
|---|---|
| ![Full island](docs/media/notch-island/full.png) | ![Menu bar panel](docs/media/notch-island/menubar.png) |

How it works, with measurements: [docs/macos-notch-island.md](docs/macos-notch-island.md).

## Install

Pair your earbuds in Bluetooth settings first, then paste one line. **Run the
same line again to update.**

**Mac** (macOS 13+), in Terminal:

```bash
curl -fsSL https://raw.githubusercontent.com/ntbnaren7/nothing-x-mac/main/install.sh | sh
```

**Windows** (10 or 11), in PowerShell:

```powershell
irm https://raw.githubusercontent.com/ntbnaren7/nothing-x-mac/main/install.ps1 | iex
```

The redesign is Mac only for now. Windows gets the original look.

<details>
<summary>Check for updates, or uninstall</summary>

Mac:

```bash
curl -fsSL https://raw.githubusercontent.com/ntbnaren7/nothing-x-mac/main/install.sh | sh -s -- --check
curl -fsSL https://raw.githubusercontent.com/ntbnaren7/nothing-x-mac/main/install.sh | sh -s -- --uninstall
```

Windows:

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/ntbnaren7/nothing-x-mac/main/install.ps1))) -Check
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/ntbnaren7/nothing-x-mac/main/install.ps1))) -Uninstall
```

</details>

Good to know:

- It replaces the original Nothing X app if you have it. They share a name.
- The app isn't notarized by Apple or code-signed for Windows. The scripts check
  each download against the checksum published with the release.
- macOS asks for Bluetooth access again after each update.
- Prefer a normal download? Get it from
  [Releases](https://github.com/ntbnaren7/nothing-x-mac/releases/latest).

I've only tested the Mac app on a MacBook Air M4 with CMF Buds Pro 2. Supported
devices and troubleshooting are in the
[original project](https://github.com/yashraut362/nothing-x-mac).

## Build it yourself

You need [Rust](https://rustup.rs), Node.js and Xcode's command line tools.

```bash
git clone https://github.com/ntbnaren7/nothing-x-mac.git
cd nothing-x-mac
rustup target add aarch64-apple-darwin x86_64-apple-darwin
npm install
npm run install-app   # builds and copies it to /Applications
```

Use `npm start` while developing.

## Build on it

Fork it, restyle it, use the UI in your own project. Just keep the license notice.

- **UI ideas and changes to this redesign:** start from this repo, or join in on
  [PR #16](https://github.com/yashraut362/nothing-x-mac/pull/16).
- **Everything else:** contribute to the
  [original project](https://github.com/yashraut362/nothing-x-mac), so everyone
  gets it.

The island lives in `web/ui/island.js`, `web/ui/spring.js`,
`web/styles.notch.css` and `src-tauri/src/island.rs`.

## Credits

- **[Yash Raut](https://yashraut.me)** made the original app. If it's useful to
  you, [buy Yash a coffee](https://buymeacoffee.com/yashraut362).
- **[ear-web](https://github.com/radiance-project/ear-web)** by the Radiance
  project (AGPL-3.0) is the reference for the earbud protocol and model data.

## License

[MIT](LICENSE), as declared by the original project.

Unofficial, and not affiliated with or endorsed by Nothing Technology Limited.
"Nothing" and "CMF" are their trademarks, and the product images are theirs.
