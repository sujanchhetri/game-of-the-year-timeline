<div align="center">

# 🏆 Game of the Year: Every Winner

**Every Game of the Year at The Game Awards (2014–2026), with all 382 categories and 1,925 nominations, plus what BAFTA, DICE, GDC and the Golden Joysticks picked**

[![Live Demo](https://img.shields.io/badge/Live_Demo-View_Site-f2c14e?style=for-the-badge&logo=githubpages&logoColor=black)](https://sujanchhetri.github.io/game-of-the-year-timeline/)
&nbsp;
![Rust](https://img.shields.io/badge/Rust-builder-CE422B?style=for-the-badge&logo=rust&logoColor=white)
![HTML5](https://img.shields.io/badge/HTML5-E34F26?style=for-the-badge&logo=html5&logoColor=white)
![CSS3](https://img.shields.io/badge/CSS3-1572B6?style=for-the-badge&logo=css3&logoColor=white)
![TypeScript](https://img.shields.io/badge/TypeScript-3178C6?style=for-the-badge&logo=typescript&logoColor=white)

![Winners](https://img.shields.io/badge/winners-13-f2c14e?style=flat-square)
![Categories](https://img.shields.io/badge/categories-382-f2c14e?style=flat-square)
![Nominations](https://img.shields.io/badge/nominations-1%2C925-f2c14e?style=flat-square)
![Award shows](https://img.shields.io/badge/award_shows-5-a8781e?style=flat-square)
![Latest](https://img.shields.io/badge/2026_winner-Grand_Theft_Auto_VI-a8781e?style=flat-square)
![License](https://img.shields.io/badge/license-MIT-blue?style=flat-square)
[![Repo views](https://hits.sh/github.com/sujanchhetri/game-of-the-year-timeline.svg?label=repo%20views&color=f2c14e&labelColor=15110b&style=flat-square)](https://hits.sh/github.com/sujanchhetri/game-of-the-year-timeline/)
[![Build check](https://github.com/sujanchhetri/game-of-the-year-timeline/actions/workflows/check.yml/badge.svg)](https://github.com/sujanchhetri/game-of-the-year-timeline/actions/workflows/check.yml)

<br>

<img src="assets/preview-desktop.png" alt="Desktop preview of the Game of the Year timeline" width="100%">

</div>

---

## ✨ About

A trophy-cabinet timeline of every Game of the Year winner at The Game Awards. Each year's card shows:

- the winner, its studio and publisher, and **how many awards it won that night**;
- **what the other four big shows picked** that year, with the ones that agreed highlighted;
- the nominees it beat;
- **every category that year, with every nominee** (around 30 a year).

A **"Do the award shows agree?"** table, **Biggest nights** and **Most nominated** charts, and a wins-by-publisher chart round it off. A Rust program builds the whole page from plain data files.

## 🏅 The winners, and who agreed

| Year | The Game Awards | BAFTA | DICE | GDC | Golden Joysticks |
|:---:|---|---|---|---|---|
| 2026 | **Grand Theft Auto VI** | *next spring* | *next spring* | *next spring* | Resident Evil Requiem |
| 2025 | **Clair Obscur: Expedition 33** | ✅ | ✅ | ✅ | ✅ |
| 2024 | **Astro Bot** | ✅ | ✅ | Balatro | Black Myth: Wukong |
| 2023 | **Baldur's Gate 3** | ✅ | ✅ | ✅ | ✅ |
| 2022 | **Elden Ring** | Vampire Survivors | ✅ | ✅ | ✅ |
| 2021 | **It Takes Two** | Returnal | ✅ | Inscryption | Resident Evil Village |
| 2020 | **The Last of Us Part II** | Hades | Hades | Hades | ✅ |
| 2019 | **Sekiro: Shadows Die Twice** | Outer Wilds | Untitled Goose Game | Untitled Goose Game | Resident Evil 2 |
| 2018 | **God of War** | ✅ | ✅ | ✅ | Fortnite Battle Royale |
| 2017 | **The Legend of Zelda: Breath of the Wild** | What Remains of Edith Finch | ✅ | ✅ | ✅ |
| 2016 | **Overwatch** | Uncharted 4 | ✅ | ✅ | Dark Souls III |
| 2015 | **The Witcher 3: Wild Hunt** | Fallout 4 | Fallout 4 | ✅ | ✅ |
| 2014 | **Dragon Age: Inquisition** | Destiny | ✅ | Middle-earth: Shadow of Mordor | Dark Souls II |

<img src="assets/preview-shows.png" alt="Award show agreement table" width="100%">

✅ = same pick as The Game Awards. Only **Baldur's Gate 3** and **Clair Obscur: Expedition 33** swept all five shows.

## 🚀 Features

- 🏆 **Golden timeline.** Alternating cards on a glowing spine on desktop, a single column on mobile.
- 📂 **Every category, every nominee.** Open any year to see all its categories (Game of the Year, direction, narrative, art, music, audio, performance, genres, indie, mobile, VR, accessibility, esports, creators and more), with the winner marked and the Game of the Year winner's wins highlighted.
- 🗳️ **Five award shows compared.** Each card shows the BAFTA, DICE, GDC and Golden Joystick picks, and a year-by-year agreement table shows where they split.
- 📊 **Calculated stats.** Awards per night, record nights, most nominations, publisher wins and clean sweeps are all counted from the data at build time. Nothing is typed in by hand.
- 🎮 **Played tracker.** Tap **Played it** on any winner, and a CSS counter tracks how many you've played.
- 🔎 **Find a game.** Search every category and nominee by game, studio, actor or composer, then tap a result to jump to that category.
- 💾 **Remembers your progress.** Played ticks are saved in your browser (localStorage). Nothing is sent anywhere. A meter fills as you go, and playing all 13 triggers a celebration.
- 🎬 **Animated.** A floating trophy circled by twinkling canvas sparkles, stats that count up, gold confetti when you tick a game, cards that tilt towards your cursor, a spine that draws itself, and panels, table rows and bars that reveal as you scroll. All of it switches off for users who turn on "reduce motion".
- 👁️ **Visitor counter** in the footer, via [hits.sh](https://hits.sh).
- ⚡ **Zero runtime dependencies.** Static HTML plus a few small compiled TypeScript modules.

<div align="center">
<img src="assets/preview-mobile.png" alt="Mobile preview" width="280">
</div>

## 🦀 How it works

```
data/winners.toml       ──┐
data/tga/2014…2026.md   ──┼──►  cargo run --release  ──►  index.html
data/other-shows.toml   ──┤
templates/page.html     ──┘
```

The Rust builder (`src/main.rs`):

1. reads the **winner notes**, the **category file for each year**, and the **other shows' picks**;
2. **validates** everything: no duplicate years, a category file for every year, a winner in every category, and the Game of the Year winner matching across files;
3. **counts** each winner's awards that night, the biggest nights, the most-nominated games, publisher wins and clean sweeps. Performance nominations count towards the game named in brackets;
4. **renders** the timeline, agreement table and charts, escaping every value, and writes **`index.html`**.

### ✏️ Category files

Each year is one plain-text file in `data/tga/`, easy to read and fix:

```markdown
## Best Narrative
* Alan Wake 2 (Remedy Entertainment)        ← * marks the winner
- Baldur's Gate 3 (Larian Studios)          ← - marks a nominee
- Final Fantasy XVI (Square Enix)

## Best Performance
* Neil Newbon as Astarion (Baldur's Gate 3)  ← the game goes in brackets
```

### ➕ Add next year

1. Add a `[[year]]` block to `data/winners.toml` (winner, studio, publisher, note).
2. Create `data/tga/2027.md` with every category.
3. Add the 2027 picks to `data/other-shows.toml` (use `pending = true` until a show has voted).
4. Run `cargo run --release`, then commit.

Mistakes get a clear message instead of a broken page:

```
✗ needs fixing:
  • 2027: winners.toml says "Game A" but data/tga/2027.md says "Game B" won Game of the Year
```

## 🟦 TypeScript

All interactivity is strict-mode TypeScript in `ts/`, compiled to ES modules in `assets/js/`:

| Module | What it does |
|---|---|
| `main.ts` | Entry point; labels the agreement table for mobile |
| `search.ts` | "Find a game" index and search, built from the page itself |
| `tracker.ts` | Saves Played ticks, fills the meter, celebrates a full set |
| `sparkles.ts` | Canvas sparkles orbiting the trophy |
| `counters.ts` | Count-up animation for the headline stats |
| `confetti.ts` | Gold confetti and star bursts |
| `interactions.ts` | 3D card tilt and scroll reveals |
| `motion.ts` | Shared helpers (reduced motion, canvas sizing) |

```bash
npm install
npm run build      # compile ts/ → assets/js/
npm run watch      # recompile on save
```

The compiled JS is committed so GitHub Pages serves it with no build step. CI checks it's current.

## 🛠️ Run it locally

```bash
git clone https://github.com/sujanchhetri/game-of-the-year-timeline.git
cd game-of-the-year-timeline
npm install && npm run build   # TypeScript → assets/js
cargo run --release            # data → index.html (needs Rust: https://rustup.rs)
python3 -m http.server 8000    # then open http://localhost:8000
```

Use a local server rather than double-clicking `index.html`: browsers don't load JavaScript modules from `file://`.

## 📁 Structure

```
game-of-the-year-timeline/
├── data/
│   ├── winners.toml         # ✏️  one block per year: winner, studio, publisher, note
│   ├── tga/2014…2026.md     # ✏️  every category and nominee, one file per year
│   └── other-shows.toml     # ✏️  BAFTA, DICE, GDC, Golden Joystick picks
├── templates/page.html      # layout, styles and animations
├── src/main.rs              # 🦀 Rust builder, validator and stats
├── Cargo.toml
├── ts/                      # 🟦 TypeScript source (search, tracker, effects)
├── assets/js/               # compiled JavaScript (served by Pages)
├── package.json, tsconfig.json
├── index.html               # generated output (served by Pages)
├── .github/workflows/
│   └── check.yml            # CI: type-checks TS, then fails if JS or index.html is out of date
├── assets/                  # README screenshots
├── LICENSE
└── README.md
```

## 📚 Sources

Nominees and winners come from each year's Wikipedia article on The Game Awards, and from the Wikipedia lists for the BAFTA Games Award for Best Game, the D.I.C.E. Award for Game of the Year, the Game Developers Choice Award for Game of the Year and the Golden Joystick Award for Game of the Year. The 2026 Game Awards results come from published winners lists. Spotted a mistake? Open an issue or a pull request: every fact is one line in `data/`.

## ⚖️ Disclaimer

This is a fan-made tribute and isn't affiliated with or endorsed by The Game Awards or any publisher. Game titles are used only to identify them, and the site uses no logos, box art or official artwork.

---

<div align="center">

Built by **[Sujan Chhetri](https://github.com/sujanchhetri)** · [Najus Digital](https://najusdigital.com)

Also by me: [🟢 Road to Avengers: Doomsday](https://github.com/sujanchhetri/doomsday-watch-tree)

⭐ Star the repo if you've played them all!

</div>
