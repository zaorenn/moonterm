<p align="center"><img src="assets/moonterm_icon.png" width="104" alt=""></p>
<h1 align="center">MoonTerm</h1>

<p align="center">A terminal for Windows, written in Rust and drawn on the graphics card. Part of FoolMoon.<br>
<a href="#türkçe">Türkçe</a></p>

## What it does

- **Draws only what changed.** Rows that stay the same are kept, so long output stays smooth.
- **Tabs, splits and layouts** that can be saved and opened again.
- **Search, tasks and a command palette**, with keys you can change.
- **Themes, fonts and colours**, in one plain settings file: see [the settings](docs/configuration.md) and [the keys](docs/keybindings.md).
- **tmux**, if you want your sessions kept.

## With the other FoolMoon apps

MoonTerm wears the look chosen in FoolMoon the moment it changes, offers the code you copied lately in its palette, and sends selected
lines to MoonNotes.
It is installed and updated from [FoolMoon](https://github.com/zaorenn/foolmoon-launcher) → Apps, and works the same without FoolMoon.

## Build

```powershell
cargo run --release -p moonterm
```

The repository keeps parts of the original for macOS and Linux; MoonTerm is made and tried on Windows.

## Licence

MIT, see [LICENSE](LICENSE). MoonTerm is made from [Termy](https://github.com/lassejlv/termy) by Lasse Vestergaard, MIT; the copyright of that
work stays with its author. [NOTICE](NOTICE) says what was taken and what was left out.

---

## Türkçe

Windows için, Rust ile yazılmış, ekran kartıyla çizilen bir terminal. FoolMoon'un parçası.

- **Yalnızca değişeni çizer**; uzun çıktılar akıcı kalır.
- **Sekmeler, bölmeler** ve kaydedilip yeniden açılan düzenler.
- **Arama, görevler ve komut paleti**; tuşlar değiştirilebilir.
- **Temalar, yazı tipleri, renkler** tek bir ayar dosyasında.
- FoolMoon'da seçtiğin görünümü anında giyer, son kopyaladığın kodları paletinde sunar, seçtiğin satırları MoonNotes'a gönderir.

**Kurulum:** FoolMoon → Uygulamalar. **Lisans:** MIT; Lasse Vestergaard'ın [Termy](https://github.com/lassejlv/termy) projesi üzerine kuruludur.
