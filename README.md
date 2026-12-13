<div align="center">

# 🏆 Game of the Year: Every Winner

**An animated timeline of every Game of the Year winner at The Game Awards, 2014–2026**

[![Live Demo](https://img.shields.io/badge/Live_Demo-View_Site-f2c14e?style=for-the-badge&logo=githubpages&logoColor=black)](https://sujanchhetri.github.io/game-of-the-year-timeline/)
&nbsp;
![Rust](https://img.shields.io/badge/Rust-builder-CE422B?style=for-the-badge&logo=rust&logoColor=white)
![HTML5](https://img.shields.io/badge/HTML5-E34F26?style=for-the-badge&logo=html5&logoColor=white)
![CSS3](https://img.shields.io/badge/CSS3-1572B6?style=for-the-badge&logo=css3&logoColor=white)
![Tiny JS](https://img.shields.io/badge/JavaScript-12_lines-15110b?style=for-the-badge)

![Winners](https://img.shields.io/badge/winners-13-f2c14e?style=flat-square)
![Latest](https://img.shields.io/badge/2026_winner-Grand_Theft_Auto_VI-a8781e?style=flat-square)
![License](https://img.shields.io/badge/license-MIT-blue?style=flat-square)
[![Repo views](https://hits.sh/github.com/sujanchhetri/game-of-the-year-timeline.svg?label=repo%20views&color=f2c14e&labelColor=15110b&style=flat-square)](https://hits.sh/github.com/sujanchhetri/game-of-the-year-timeline/)
[![Build check](https://github.com/sujanchhetri/game-of-the-year-timeline/actions/workflows/check.yml/badge.svg)](https://github.com/sujanchhetri/game-of-the-year-timeline/actions/workflows/check.yml)

<br>

<img src="assets/preview-desktop.png" alt="Desktop preview of the Game of the Year timeline" width="100%">

</div>

---

## ✨ About

A trophy-cabinet timeline of every Game of the Year winner at The Game Awards. Each winner sits on a golden spine with its studio, publisher and a note on why it mattered, plus the nominees it beat. A Rust program builds the whole page from one data file.

## 🏅 The winners

| Year | Game of the Year | Studio |
|:---:|---|---|
| 2026 | **Grand Theft Auto VI** | Rockstar Games |
| 2025 | **Clair Obscur: Expedition 33** | Sandfall Interactive |
| 2024 | **Astro Bot** | Team Asobi |
| 2023 | **Baldur's Gate 3** | Larian Studios |
| 2022 | **Elden Ring** | FromSoftware |
| 2021 | **It Takes Two** | Hazelight Studios |
| 2020 | **The Last of Us Part II** | Naughty Dog |
| 2019 | **Sekiro: Shadows Die Twice** | FromSoftware |
| 2018 | **God of War** | Santa Monica Studio |
| 2017 | **The Legend of Zelda: Breath of the Wild** | Nintendo EPD |
| 2016 | **Overwatch** | Blizzard Entertainment |
| 2015 | **The Witcher 3: Wild Hunt** | CD Projekt Red |
| 2014 | **Dragon Age: Inquisition** | BioWare |

## 🚀 Features

- 🏆 **Golden timeline.** Alternating cards on a glowing spine on desktop, a single column on mobile.
- 📊 **Stats and chart.** The headline stats and the wins-by-publisher bars are calculated from the data at build time.
- 🎮 **Played tracker.** Tap **Played it** on any winner, and a pure-CSS counter tracks how many you've played.
- 📂 **Nominees.** Expand any card to see the games it beat.
- 🎬 **Animated.** A floating trophy with turning light rays, a shimmering title, a spine that draws itself, and cards and bars that reveal as you scroll. All of it is CSS, and it switches off for users who turn on "reduce motion".
- 👁️ **Visitor counter** in the footer, via [hits.sh](https://hits.sh).
- 💾 **Remembers your progress.** Played ticks are saved in your browser (localStorage), so they're still there next visit. Nothing is sent anywhere.
- ⚡ **Zero runtime dependencies.** The output is one static HTML file. The only script is the 12-line progress saver.

<div align="center">
<img src="assets/preview-mobile.png" alt="Mobile preview" width="280">
</div>

## 🦀 How it works

```
data/winners.toml   ──┐
                      ├──►  cargo run --release  ──►  index.html
templates/page.html ──┘
```

The Rust builder (`src/main.rs`):

1. reads **`data/winners.toml`**, the only file you edit;
2. **validates** it: no duplicate years, no empty fields, and no winner listed as its own nominee;
3. **sorts** years newest first, whatever order they're written in;
4. **calculates** the stats: winner count, top publisher, repeat-winning studios and the record night;
5. **renders** the timeline and the publisher chart, escaping every value, and writes **`index.html`**.

### ➕ Add next year's winner

```toml
[[year]]
year = 2027
winner = "Some Great Game"
studio = "Studio Name"
publisher = "Publisher Name"
awards = 4                 # optional
note = "One line on why it won."
nominees = ["Game A", "Game B", "Game C", "Game D", "Game E"]
```

```bash
cargo run --release        # ✓ Built index.html: 14 winners
```

The stats, chart, counter and "2014–2027" range all update automatically.

## 🛠️ Run it locally

```bash
git clone https://github.com/sujanchhetri/game-of-the-year-timeline.git
cd game-of-the-year-timeline
cargo run --release        # needs Rust: https://rustup.rs
open index.html
```

## 📁 Structure

```
game-of-the-year-timeline/
├── data/winners.toml        # ✏️  every winner (edit this)
├── templates/page.html      # layout, styles and animations
├── src/main.rs              # 🦀 Rust builder, validator and stats
├── Cargo.toml
├── index.html               # generated output (served by Pages)
├── .github/workflows/
│   └── check.yml            # CI: fails if index.html is out of date
├── assets/                  # README screenshots
├── LICENSE
└── README.md
```

## ⚖️ Disclaimer

This is a fan-made tribute and isn't affiliated with or endorsed by The Game Awards or any publisher. Game titles are used only to identify them, and the site uses no logos, box art or official artwork.

---

<div align="center">

Built by **[Sujan Chhetri](https://github.com/sujanchhetri)** · [Najus Digital](https://najusdigital.com)

Also by me: [🟢 Road to Avengers: Doomsday](https://github.com/sujanchhetri/doomsday-watch-tree)

⭐ Star the repo if you've played them all!

</div>
