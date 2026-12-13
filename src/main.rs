//! Builds `index.html` from the files in `data/` and `templates/page.html`.
//!
//!     cargo run --release            # build index.html
//!     cargo run --release -- --check # fail if index.html is out of date (CI)
//!
//! Data:
//!   data/winners.toml       one block per year: winner, studio, publisher, note
//!   data/tga/<year>.md      every category that year:  ## Category / * Winner / - Nominee
//!   data/other-shows.toml   BAFTA, DICE, GDC and Golden Joystick picks per year

use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::{env, fs, process};

const WINNERS: &str = "data/winners.toml";
const TGA_DIR: &str = "data/tga";
const SHOWS: &str = "data/other-shows.toml";
const TEMPLATE: &str = "templates/page.html";
const OUTPUT: &str = "index.html";

// ───────────────────────── data types ─────────────────────────

#[derive(Deserialize)]
struct Winners {
    site: Site,
    #[serde(rename = "year")]
    years: Vec<Year>,
}

#[derive(Deserialize)]
struct Site {
    title: String,
    subtitle: String,
}

#[derive(Deserialize)]
struct Year {
    year: u16,
    winner: String,
    studio: String,
    publisher: String,
    note: String,
}

#[derive(Deserialize)]
struct Shows {
    #[serde(rename = "show")]
    shows: Vec<Show>,
}

#[derive(Deserialize)]
struct Show {
    id: String,
    name: String,
    award: String,
    note: String,
    picks: Vec<Pick>,
}

#[derive(Deserialize)]
struct Pick {
    year: u16,
    winner: Option<String>,
    studio: Option<String>,
    #[serde(default)]
    pending: bool,
}

/// One line in a category: "Title (credit)".
#[derive(Clone)]
struct Entry {
    name: String,
    credit: Option<String>,
}

struct Category {
    name: String,
    winners: Vec<Entry>,
    nominees: Vec<Entry>,
}

/// Everything known about one year.
struct YearData<'a> {
    info: &'a Year,
    cats: Vec<Category>,
    /// The other GOTY nominees, taken from the "Game of the Year" category.
    goty_nominees: Vec<Entry>,
    /// Categories the GOTY winner won that night.
    winner_awards: usize,
}

// ───────────────────────── parsing ─────────────────────────

fn parse_entry(s: &str) -> Entry {
    let s = s.trim();
    if let (Some(open), true) = (s.rfind(" ("), s.ends_with(')')) {
        return Entry { name: s[..open].trim().into(), credit: Some(s[open + 2..s.len() - 1].trim().into()) };
    }
    Entry { name: s.into(), credit: None }
}

fn parse_categories(text: &str, file: &str) -> Result<Vec<Category>, String> {
    let mut cats: Vec<Category> = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim_end();
        if line.trim().is_empty() || (line.starts_with('#') && !line.starts_with("## ")) {
            continue;
        }
        if let Some(name) = line.strip_prefix("## ") {
            cats.push(Category { name: name.trim().into(), winners: vec![], nominees: vec![] });
            continue;
        }
        let cat = cats.last_mut().ok_or(format!("{file}:{}: entry before any \"## Category\" line", i + 1))?;
        if let Some(w) = line.strip_prefix("* ") {
            cat.winners.push(parse_entry(w));
        } else if let Some(n) = line.strip_prefix("- ") {
            cat.nominees.push(parse_entry(n));
        } else {
            return Err(format!("{file}:{}: lines must start with \"## \", \"* \" or \"- \"", i + 1));
        }
    }
    for c in &cats {
        if c.winners.is_empty() {
            return Err(format!("{file}: category \"{}\" has no winner (a line starting with \"* \")", c.name));
        }
    }
    Ok(cats)
}

/// Lower-case, letters and digits only, so "Elden Ring: Shadow of the Erdtree"
/// and "Elden Ring Shadow of the Erdtree" compare equal.
fn key(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// The game an entry is about. Performance lines read "Actor as Role (Game)".
fn game_of(cat: &str, e: &Entry) -> String {
    if cat.contains("Performance") {
        e.credit.clone().unwrap_or_else(|| e.name.clone())
    } else {
        e.name.clone()
    }
}

// ───────────────────────── helpers ─────────────────────────

fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

fn plural(n: usize, word: &str) -> String {
    if n == 1 { format!("{n} {word}") } else { format!("{n} {word}s") }
}

fn entry_html(e: &Entry) -> String {
    match &e.credit {
        Some(c) => format!("<b>{}</b> <small>{}</small>", esc(&e.name), esc(c)),
        None => format!("<b>{}</b>", esc(&e.name)),
    }
}

fn tally<'a>(items: impl Iterator<Item = &'a str>) -> Vec<(&'a str, usize)> {
    let mut m: BTreeMap<&str, usize> = BTreeMap::new();
    for k in items {
        *m.entry(k).or_default() += 1;
    }
    let mut v: Vec<_> = m.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    v
}

const TROPHY: &str = r#"<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M7 3h10v2h3v3a4 4 0 0 1-4 4h-.3A5 5 0 0 1 13 14.9V18h3v3H8v-3h3v-3.1A5 5 0 0 1 8.3 12H8a4 4 0 0 1-4-4V5h3V3Zm0 4H6v1a2 2 0 0 0 1 1.7V7Zm11 0h-1v2.7A2 2 0 0 0 18 8V7Z"/></svg>"#;

fn short_show(id: &str) -> &str {
    match id {
        "bafta" => "BAFTA",
        "dice" => "DICE",
        "gdc" => "GDC",
        "joystick" => "Joysticks",
        other => other,
    }
}

// ───────────────────────── loading + validation ─────────────────────────

fn load_years(w: &Winners) -> Result<Vec<YearData<'_>>, String> {
    let mut errors = Vec::new();
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for y in &w.years {
        if !seen.insert(y.year) {
            errors.push(format!("{WINNERS}: year {} appears more than once", y.year));
            continue;
        }
        for (field, val) in [("winner", &y.winner), ("studio", &y.studio), ("publisher", &y.publisher), ("note", &y.note)] {
            if val.trim().is_empty() {
                errors.push(format!("{WINNERS}: {}: {field} is empty", y.year));
            }
        }
        let file = format!("{TGA_DIR}/{}.md", y.year);
        let Ok(text) = fs::read_to_string(&file) else {
            errors.push(format!("{file} is missing (every year needs its category file)"));
            continue;
        };
        let cats = match parse_categories(&text, &file) {
            Ok(c) => c,
            Err(e) => {
                errors.push(e);
                continue;
            }
        };
        let Some(goty) = cats.iter().find(|c| c.name == "Game of the Year") else {
            errors.push(format!("{file} has no \"## Game of the Year\" category"));
            continue;
        };
        if key(&goty.winners[0].name) != key(&y.winner) {
            errors.push(format!(
                "{}: winners.toml says \"{}\" but {file} says \"{}\" won Game of the Year",
                y.year, y.winner, goty.winners[0].name
            ));
        }
        let goty_nominees = goty.nominees.clone();
        let wk = key(&y.winner);
        let winner_awards = cats
            .iter()
            .filter(|c| c.winners.iter().any(|e| key(&game_of(&c.name, e)) == wk))
            .count();
        out.push(YearData { info: y, cats, goty_nominees, winner_awards });
    }
    if errors.is_empty() {
        out.sort_by_key(|y| std::cmp::Reverse(y.info.year));
        Ok(out)
    } else {
        Err(errors.join("\n  • "))
    }
}

fn validate_shows(shows: &Shows) -> Result<(), String> {
    let mut errors = Vec::new();
    for s in &shows.shows {
        let mut seen = BTreeSet::new();
        for p in &s.picks {
            if !seen.insert(p.year) {
                errors.push(format!("{SHOWS}: {} lists {} twice", s.name, p.year));
            }
            if !p.pending && p.winner.as_deref().unwrap_or("").trim().is_empty() {
                errors.push(format!("{SHOWS}: {} {} needs a winner, or pending = true", s.name, p.year));
            }
        }
    }
    if errors.is_empty() { Ok(()) } else { Err(errors.join("\n  • ")) }
}

// ───────────────────────── rendering ─────────────────────────

fn picks_for(shows: &Shows, year: u16) -> Vec<(&Show, Option<&Pick>)> {
    shows.shows.iter().map(|s| (s, s.picks.iter().find(|p| p.year == year))).collect()
}

/// (other shows that picked the same winner, other shows that have voted)
fn agreement(shows: &Shows, y: &YearData) -> (usize, usize) {
    let wk = key(&y.info.winner);
    let mut agree = 0;
    let mut decided = 0;
    for (_, p) in picks_for(shows, y.info.year) {
        if let Some(p) = p.filter(|p| !p.pending) {
            decided += 1;
            if p.winner.as_deref().map(key).as_deref() == Some(wk.as_str()) {
                agree += 1;
            }
        }
    }
    (agree, decided)
}

fn render_stats(years: &[YearData], shows: &Shows) -> String {
    let pubs = tally(years.iter().map(|y| y.info.publisher.as_str()));
    let total_cats: usize = years.iter().map(|y| y.cats.len()).sum();
    let total_noms: usize = years.iter().flat_map(|y| &y.cats).map(|c| c.winners.len() + c.nominees.len()).sum();
    let record = years.iter().max_by_key(|y| (y.winner_awards, std::cmp::Reverse(y.info.year)));
    let sweeps: Vec<&YearData> = years
        .iter()
        .filter(|y| {
            let (a, d) = agreement(shows, y);
            d == shows.shows.len() && a == d
        })
        .collect();

    let mut cards: Vec<(String, String, String)> = vec![
        (
            years.len().to_string(),
            "Winners".into(),
            format!("{}–{}", years.last().map_or(0, |y| y.info.year), years.first().map_or(0, |y| y.info.year)),
        ),
        (total_cats.to_string(), "Categories".into(), format!("{total_noms} nominations in all")),
    ];
    if let Some((name, n)) = pubs.first() {
        cards.push((format!("×{n}"), esc(name), "Most wins by a publisher".into()));
    }
    if let Some(y) = record {
        cards.push((y.winner_awards.to_string(), esc(&y.info.winner), format!("Most awards in one night ({})", y.info.year)));
    }
    let sweep_names: Vec<String> = sweeps.iter().map(|y| format!("{} ({})", y.info.winner, y.info.year)).collect();
    cards.push((
        sweeps.len().to_string(),
        "Clean sweeps".into(),
        if sweep_names.is_empty() {
            "No game has won all five shows".into()
        } else {
            format!("Won all five shows: {}", esc(&sweep_names.join(", ")))
        },
    ));

    let mut html = String::new();
    for (i, (big, label, small)) in cards.iter().enumerate() {
        let _ = writeln!(
            html,
            "    <div class=\"stat\" style=\"--d:{:.2}s\"><b>{big}</b><span>{label}</span><small>{small}</small></div>",
            0.5 + i as f32 * 0.08
        );
    }
    html
}

fn render_timeline(years: &[YearData], shows: &Shows) -> String {
    let mut html = String::new();
    for (i, y) in years.iter().enumerate() {
        let info = y.info;
        let latest = i == 0;
        let wk = key(&info.winner);

        let mut chips = String::new();
        for (s, p) in picks_for(shows, info.year) {
            let (cls, text, title) = match p {
                Some(p) if !p.pending => {
                    let w = p.winner.clone().unwrap_or_default();
                    let studio = p.studio.as_deref().map(|st| format!(" by {st}")).unwrap_or_default();
                    let cls = if key(&w) == wk { "same" } else { "diff" };
                    (cls, w.clone(), format!("{} {}: {w}{studio}", s.name, s.award))
                }
                _ => ("pending", "Not yet awarded".to_string(), format!("{}: ceremony not held yet", s.name)),
            };
            let _ = write!(
                chips,
                "<li class=\"chip {cls}\" title=\"{}\"><span class=\"show\">{}</span><span class=\"pick\">{}</span></li>",
                esc(&title),
                esc(short_show(&s.id)),
                esc(&text)
            );
        }
        let (agree, decided) = agreement(shows, y);
        let verdict = if decided == 0 {
            "The other shows haven't voted yet".to_string()
        } else if agree == decided {
            format!("Every other show agreed ({agree} of {decided})")
        } else if agree == 0 {
            format!("None of the other {decided} shows picked it")
        } else {
            format!("{agree} of {decided} other shows agreed")
        };

        let noms: String = y.goty_nominees.iter().map(|n| format!("<li>{}</li>", esc(&n.name))).collect();

        let mut grid = String::new();
        for c in &y.cats {
            let ws: String = c.winners.iter().map(|e| format!("<li class=\"won\">{TROPHY}<span>{}</span></li>", entry_html(e))).collect();
            let ns: String = c.nominees.iter().map(|e| format!("<li>{}</li>", entry_html(e))).collect();
            let hl = if c.winners.iter().any(|e| key(&game_of(&c.name, e)) == wk) { " hl" } else { "" };
            let _ = write!(grid, "<section class=\"cat{hl}\"><h4>{}</h4><ul>{ws}{ns}</ul></section>", esc(&c.name));
        }

        let _ = write!(
            html,
            "  <li class=\"entry{cls}\" style=\"--d:{d:.2}s\">\n    \
             <input type=\"checkbox\" id=\"y{yr}\">\n    \
             <span class=\"badge\" aria-hidden=\"true\">{yr}</span>\n    \
             <article class=\"card\" data-year=\"{yr}\">\n      \
             {flag}<h3 class=\"winner\">{winner}</h3>\n      \
             <p class=\"by\"><b>{studio}</b>{publisher}</p>\n      \
             <p class=\"note\">{note}</p>\n      \
             <div class=\"row\"><span class=\"awards\">{TROPHY}{awards} that night</span><label class=\"played\" for=\"y{yr}\">Played it</label></div>\n      \
             <div class=\"others\"><p class=\"verdict\">{verdict}</p><ul class=\"chips\">{chips}</ul></div>\n      \
             <details><summary>Beat {n_noms} other nominees</summary><ul class=\"noms\">{noms}</ul></details>\n      \
             <details class=\"all\"><summary>Every category in {yr} ({n_cats})</summary><div class=\"grid\">{grid}</div></details>\n    \
             </article>\n  </li>\n",
            cls = if latest { " latest" } else { "" },
            d = 1.0 + i as f32 * 0.12,
            yr = info.year,
            flag = if latest { format!("<span class=\"flag\">Latest · {}</span>", info.year) } else { format!("<span class=\"flag plain\">{}</span>", info.year) },
            winner = esc(&info.winner),
            studio = esc(&info.studio),
            publisher = if info.publisher == info.studio { String::new() } else { format!(" · {}", esc(&info.publisher)) },
            note = esc(&info.note),
            awards = plural(y.winner_awards, "award"),
            n_noms = y.goty_nominees.len(),
            n_cats = y.cats.len(),
        );
    }
    html
}

fn bars(rows: &[(String, usize, String)]) -> String {
    let max = rows.iter().map(|r| r.1).max().unwrap_or(1) as f32;
    let mut html = String::new();
    for (i, (name, n, label)) in rows.iter().enumerate() {
        let pct = (*n as f32 / max * 100.0).max(14.0);
        let _ = writeln!(
            html,
            "      <li class=\"bar{top}\"><span class=\"name\">{name}</span><span class=\"track\"><span class=\"fill\" style=\"--w:{pct:.1}%;--d:{d:.2}s\">{label}</span></span></li>",
            top = if *n as f32 == max { " top" } else { "" },
            name = esc(name),
            d = 0.3 + i as f32 * 0.06,
            label = esc(label),
        );
    }
    html
}

fn render_publishers(years: &[YearData]) -> (String, String) {
    let pubs = tally(years.iter().map(|y| y.info.publisher.as_str()));
    let rows: Vec<_> = pubs.iter().map(|(p, n)| (p.to_string(), *n, plural(*n, "win"))).collect();
    (bars(&rows), format!("{} publishers have shared {} Game of the Year trophies.", pubs.len(), years.len()))
}

/// Most awards and most nominations any game collected in a single year.
fn render_records(years: &[YearData]) -> (String, String) {
    let mut wins: Vec<(String, usize)> = Vec::new();
    let mut noms: Vec<(String, usize)> = Vec::new();
    for y in years {
        let mut w: HashMap<String, (String, usize)> = HashMap::new();
        let mut n: HashMap<String, (String, usize)> = HashMap::new();
        for c in &y.cats {
            // Count each game once per category, however many of its people were nominated.
            let mut in_cat: BTreeSet<String> = BTreeSet::new();
            for e in c.winners.iter().chain(&c.nominees) {
                let g = game_of(&c.name, e);
                if in_cat.insert(key(&g)) {
                    n.entry(key(&g)).or_insert((g.clone(), 0)).1 += 1;
                }
            }
            let mut won: BTreeSet<String> = BTreeSet::new();
            for e in &c.winners {
                let g = game_of(&c.name, e);
                if won.insert(key(&g)) {
                    w.entry(key(&g)).or_insert((g, 0)).1 += 1;
                }
            }
        }
        wins.extend(w.into_values().map(|(g, c)| (format!("{g} ({})", y.info.year), c)));
        noms.extend(n.into_values().map(|(g, c)| (format!("{g} ({})", y.info.year), c)));
    }
    let top = |mut v: Vec<(String, usize)>, word: &str| -> String {
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        let rows: Vec<_> = v.into_iter().take(10).map(|(g, c)| (g, c, plural(c, word))).collect();
        bars(&rows)
    };
    (top(wins, "award"), top(noms, "nomination"))
}

/// Year × show table: who each show crowned.
fn render_matrix(years: &[YearData], shows: &Shows) -> String {
    let mut head = String::from("<th scope=\"col\">Year</th><th scope=\"col\">The Game Awards</th>");
    for s in &shows.shows {
        let _ = write!(head, "<th scope=\"col\">{}</th>", esc(short_show(&s.id)));
    }
    head.push_str("<th scope=\"col\" class=\"num\">Agree</th>");
    let mut body = String::new();
    for y in years {
        let wk = key(&y.info.winner);
        let mut row = format!("<th scope=\"row\">{}</th><td class=\"tga\">{}</td>", y.info.year, esc(&y.info.winner));
        for (_, p) in picks_for(shows, y.info.year) {
            match p {
                Some(p) if !p.pending => {
                    let w = p.winner.clone().unwrap_or_default();
                    let cls = if key(&w) == wk { "same" } else { "diff" };
                    let _ = write!(row, "<td class=\"{cls}\">{}</td>", esc(&w));
                }
                _ => row.push_str("<td class=\"pending\">Not yet</td>"),
            }
        }
        let (a, d) = agreement(shows, y);
        let _ = write!(row, "<td class=\"num\">{} of {}</td>", a + 1, d + 1);
        let _ = writeln!(body, "      <tr>{row}</tr>");
    }
    format!("<table class=\"matrix stack\"><thead><tr>{head}</tr></thead><tbody>\n{body}    </tbody></table>")
}

// ───────────────────────── build ─────────────────────────

fn build() -> Result<(String, usize, usize), String> {
    let raw = fs::read_to_string(WINNERS).map_err(|e| format!("can't read {WINNERS}: {e}"))?;
    let winners: Winners = toml::from_str(&raw).map_err(|e| format!("{WINNERS} has an error:\n{e}"))?;
    let raw = fs::read_to_string(SHOWS).map_err(|e| format!("can't read {SHOWS}: {e}"))?;
    let shows: Shows = toml::from_str(&raw).map_err(|e| format!("{SHOWS} has an error:\n{e}"))?;
    validate_shows(&shows).map_err(|e| format!("needs fixing:\n  • {e}"))?;
    let years = load_years(&winners).map_err(|e| format!("needs fixing:\n  • {e}"))?;

    let template = fs::read_to_string(TEMPLATE).map_err(|e| format!("can't read {TEMPLATE}: {e}"))?;
    let (pub_chart, pub_caption) = render_publishers(&years);
    let (wins_chart, noms_chart) = render_records(&years);
    let first = years.last().map_or(0, |y| y.info.year).to_string();
    let latest = years.first().map_or(0, |y| y.info.year).to_string();
    let n_cats: usize = years.iter().map(|y| y.cats.len()).sum();
    let show_notes: String = shows
        .shows
        .iter()
        .map(|s| format!("<li><b>{}</b> ({}): {}</li>", esc(&s.name), esc(&s.award), esc(&s.note)))
        .collect();

    let page = template
        .replace("{{GENERATED_NOTE}}", "Generated by the Rust builder from the files in data/. Do not edit by hand; run `cargo run --release`.")
        .replace("{{TITLE}}", &esc(&winners.site.title))
        .replace("{{SUBTITLE}}", &esc(&winners.site.subtitle))
        .replace("{{FIRST}}", &first)
        .replace("{{LATEST}}", &latest)
        .replace("{{TOTAL}}", &years.len().to_string())
        .replace("{{STATS}}", &render_stats(&years, &shows))
        .replace("{{TIMELINE}}", &render_timeline(&years, &shows))
        .replace("{{MATRIX}}", &render_matrix(&years, &shows))
        .replace("{{SHOW_NOTES}}", &show_notes)
        .replace("{{WINS_CHART}}", &wins_chart)
        .replace("{{NOMS_CHART}}", &noms_chart)
        .replace("{{CHART_CAPTION}}", &esc(&pub_caption))
        .replace("{{CHART}}", &pub_chart);

    if let Some(pos) = page.find("{{") {
        let end = page[pos..].find("}}").map_or(pos + 20, |e| pos + e + 2);
        return Err(format!("{TEMPLATE} has an unknown placeholder {}", &page[pos..end]));
    }
    Ok((page, years.len(), n_cats))
}

fn main() {
    let check = env::args().any(|a| a == "--check");
    match build() {
        Ok((page, n, cats)) => {
            if check {
                if fs::read_to_string(OUTPUT).unwrap_or_default() != page {
                    eprintln!("✗ {OUTPUT} is out of date. Run `cargo run --release` and commit the result.");
                    process::exit(1);
                }
                println!("✓ {OUTPUT} is up to date ({n} years, {cats} categories)");
            } else if let Err(e) = fs::write(OUTPUT, page) {
                eprintln!("✗ can't write {OUTPUT}: {e}");
                process::exit(1);
            } else {
                println!("✓ Built {OUTPUT}: {n} years, {cats} categories");
            }
        }
        Err(e) => {
            eprintln!("✗ {e}");
            process::exit(1);
        }
    }
}
