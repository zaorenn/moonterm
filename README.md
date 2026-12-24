<p align="center"><img src="assets/moonterm_icon.png" width="104" alt=""></p>
<h1 align="center">MoonTerm</h1>

<p align="center">A terminal for Windows, written in Rust and drawn on the graphics card. Part of FoolMoon.<br>
<a href="#türkçe">Türkçe</a></p>

## What it does

- **Draws only what changed.** Rows that stay the same are kept, so long output stays smooth.
- **Long output at once.** It brings Microsoft's newer console host and a wide pipe to it; the one inside Windows held long output up.
  How it does against Windows Terminal: [measured here](https://github.com/zaorenn/foolmoon-launcher/tree/main/bench).
- **Tabs, splits and layouts** that can be saved and opened again. The + in the tab strip opens a tab, a window, or a terminal beside or
  under the one you are in; Ctrl+Shift+D and Ctrl+Alt+Shift+D do the same.
- **Screen effects** behind the text, never over it, so words stay as bright as the theme makes them: scan lines, VHS and more, each with its
  strength, and ready sets that change theme and effect together.
- **A picture or logo of yours** behind the text, at the size, place and strength you give it.
- **Search, tasks and a command palette**, with keys you can change.
- **Themes, fonts and colours**: the FoolMoon theme to begin with, many others to pick, all in one plain settings file: see [the settings](docs/configuration.md) and [the keys](docs/keybindings.md).
- **A long command that ends while you look elsewhere** (15 seconds or more) is told in FoolMoon's notch, with how long it took and whether it failed.
- **Its settings are in FoolMoon too**: Settings > Apps changes them from there, at once while it runs and at its next start otherwise.
- **tmux**, if you want your sessions kept.

## With the other FoolMoon apps

MoonTerm wears the look chosen in FoolMoon the moment it changes, offers the code you copied lately in its palette, and sends selected
lines to MoonNotes. When that look is liquid glass, its window is a live pane: it blurs what is behind it, bends it at the edge and
catches the light there.
It is installed and updated from [FoolMoon](https://github.com/zaorenn/foolmoon-launcher) → Apps, and works the same without FoolMoon.

## Build

```powershell
cargo run --release -p moonterm
```

The repository keeps parts of the original for macOS and Linux; MoonTerm is made and tried on Windows.

## Licence

[AGPL-3.0-or-later](LICENSE), with the additional terms in [NOTICE](NOTICE): use it, change it and pass it on, also for money, but give the
source of what you pass on or run for others under the same licence, say in it that it is based on MoonTerm by zaorenn, mark what you changed,
and give it a name and a logo of your own.

MoonTerm is made from [Termy](https://github.com/lassejlv/termy) by Lasse Vestergaard, MIT; the copyright of that
work stays with its author. [NOTICE](NOTICE) says what was taken and what was left out.

---

## Türkçe

Windows için, Rust ile yazılmış, ekran kartıyla çizilen bir terminal. FoolMoon'un parçası.

- **Yalnızca değişeni çizer**; uzun çıktılar akıcı kalır.
- **Uzun çıktı bekletmez:** Microsoft'un yeni konsol aracısı ve ona giden geniş bir yol içinde gelir. Windows Terminal ile karşılaştırması:
  [ölçümler](https://github.com/zaorenn/foolmoon-launcher/tree/main/bench).
- **Sekmeler, bölmeler** ve kaydedilip yeniden açılan düzenler. Sekme çubuğundaki + yeni sekme, yeni pencere ya da yanına, altına bir
  terminal açar (Ctrl+Shift+D, Ctrl+Alt+Shift+D).
- **Ekran efektleri** yazının üstüne değil arkasına çizilir, yazı parlak kalır: tarama çizgileri, VHS ve daha fazlası; hazır takımlar temayı ve
  efekti birlikte değiştirir.
- İstersen **kendi resmin ya da logon** yazının arkasında durur.
- **Arama, görevler ve komut paleti**; tuşlar değiştirilebilir.
- **Temalar, yazı tipleri, renkler**: başta FoolMoon teması, yanında bir sürü tema; hepsi tek bir ayar dosyasında.
- **Ayarları FoolMoon'da da var**: Ayarlar > Uygulamalar'dan değişir; uygulama açıksa hemen, kapalıysa bir sonraki açılışında uygulanır.
- FoolMoon'da seçtiğin görünümü anında giyer (likit camda pencere arkasını canlı gösterir, kenarında büker), son kopyaladığın kodları paletinde sunar, seçtiğin satırları MoonNotes'a gönderir.

**Kurulum:** FoolMoon → Uygulamalar. **Lisans:** AGPL-3.0-or-later ve [NOTICE](NOTICE) dosyasındaki ek şartlar: kullanabilir, değiştirebilir ve dağıtabilirsin; dağıttığının kaynağını
aynı lisansla verir, MoonTerm üzerine kurulu olduğunu yazar, değiştirdiğini belirtir ve kendi adını ve logonu kullanırsın.

Lasse Vestergaard'ın [Termy](https://github.com/lassejlv/termy) projesi üzerine kuruludur.
