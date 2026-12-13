//! Builds `index.html` from `data/winners.toml` and `templates/page.html`.
//!
//!     cargo run --release            # build index.html
//!     cargo run --release -- --check # fail if index.html is out of date (CI)

use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::{env, fs, process};

const DATA: &str = "data/winners.toml";
const TEMPLATE: &str = "templates/page.html";
const OUTPUT: &str = "index.html";

#[derive(Deserialize)]
struct Data {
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
    awards: Option<u8>,
    note: String,
    #[serde(default)]
    nominees: Vec<String>,
}

/// Escape text for HTML content and attributes.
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

fn validate(d: &Data) -> Result<(), String> {
    let mut errors = Vec::new();
    let mut seen = BTreeSet::new();
    if d.years.is_empty() {
        errors.push("no [[year]] entries found".into());
    }
    for y in &d.years {
        if !seen.insert(y.year) {
            errors.push(format!("year {} appears more than once", y.year));
        }
        for (field, val) in [("winner", &y.winner), ("studio", &y.studio), ("publisher", &y.publisher), ("note", &y.note)] {
            if val.trim().is_empty() {
                errors.push(format!("{}: {field} is empty", y.year));
            }
        }
        if y.nominees.iter().any(|n| n == &y.winner) {
            errors.push(format!("{}: the winner is also listed as a nominee", y.year));
        }
    }
    if errors.is_empty() { Ok(()) } else { Err(errors.join("\n  • ")) }
}

/// Count wins per key, most first, then alphabetical.
fn tally<'a>(years: &'a [Year], key: impl Fn(&'a Year) -> &'a str) -> Vec<(&'a str, usize)> {
    let mut m: BTreeMap<&str, usize> = BTreeMap::new();
    for y in years {
        *m.entry(key(y)).or_default() += 1;
    }
    let mut v: Vec<_> = m.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    v
}

fn plural(n: usize, word: &str) -> String {
    if n == 1 { format!("{n} {word}") } else { format!("{n} {word}s") }
}

fn render_stats(years: &[Year]) -> String {
    let pubs = tally(years, |y| &y.publisher);
    let studios = tally(years, |y| &y.studio);
    let record = years.iter().filter(|y| y.awards.is_some()).max_by_key(|y| (y.awards, std::cmp::Reverse(y.year)));

    let mut cards: Vec<(String, String, String)> = vec![(
        years.len().to_string(),
        "Winners".into(),
        format!("{}–{}", years.last().map_or(0, |y| y.year), years.first().map_or(0, |y| y.year)),
    )];
    if let Some((name, n)) = pubs.first() {
        cards.push((format!("×{n}"), esc(name), "Most wins by a publisher".into()));
    }
    let repeat: Vec<_> = studios.iter().filter(|(_, n)| *n > 1).collect();
    match repeat.first() {
        Some((name, n)) => cards.push((format!("×{n}"), esc(name), "Only studio to win twice".into())),
        None => cards.push(("0".into(), "Repeat studios".into(), "No studio has won twice".into())),
    }
    if let Some(y) = record {
        cards.push((y.awards.unwrap_or(0).to_string(), esc(&y.winner), format!("Most awards in one night ({})", y.year)));
    }
    if repeat.len() > 1 {
        cards[2].2 = format!("One of {} repeat-winning studios", repeat.len());
    }

    let mut html = String::new();
    for (i, (big, label, small)) in cards.iter().enumerate() {
        let _ = writeln!(
            html,
            "    <div class=\"stat\" style=\"--d:{:.2}s\"><b>{big}</b><span>{label}</span><small>{small}</small></div>",
            0.5 + i as f32 * 0.1
        );
    }
    html
}

const TROPHY_ICON: &str = r#"<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M7 3h10v2h3v3a4 4 0 0 1-4 4h-.3A5 5 0 0 1 13 14.9V18h3v3H8v-3h3v-3.1A5 5 0 0 1 8.3 12H8a4 4 0 0 1-4-4V5h3V3Zm0 4H6v1a2 2 0 0 0 1 1.7V7Zm11 0h-1v2.7A2 2 0 0 0 18 8V7Z"/></svg>"#;

fn render_timeline(years: &[Year]) -> String {
    let mut html = String::new();
    for (i, y) in years.iter().enumerate() {
        let latest = i == 0;
        let awards = y
            .awards
            .map(|n| format!("<span class=\"awards\">{TROPHY_ICON}{}</span>", plural(n as usize, "award")))
            .unwrap_or_default();
        let nominees = if y.nominees.is_empty() {
            String::new()
        } else {
            let items: String = y.nominees.iter().map(|n| format!("<li>{}</li>", esc(n))).collect();
            format!(
                "\n        <details><summary>Beat {} other nominees</summary><ul>{items}</ul></details>",
                y.nominees.len()
            )
        };
        let _ = write!(
            html,
            "  <li class=\"entry{cls}\" style=\"--d:{d:.2}s\">\n    \
             <input type=\"checkbox\" id=\"y{yr}\">\n    \
             <span class=\"badge\" aria-hidden=\"true\">{yr}</span>\n    \
             <article class=\"card\" data-year=\"{yr}\">\n        \
             {flag}<h3 class=\"winner\">{winner}</h3>\n        \
             <p class=\"by\"><b>{studio}</b>{publisher}</p>\n        \
             <p class=\"note\">{note}</p>\n        \
             <div class=\"row\">{awards}<label class=\"played\" for=\"y{yr}\">Played it</label></div>{nominees}\n    \
             </article>\n  </li>\n",
            cls = if latest { " latest" } else { "" },
            d = 1.0 + i as f32 * 0.12,
            yr = y.year,
            flag = if latest { format!("<span class=\"flag\">Latest · {}</span>", y.year) } else { format!("<span class=\"flag\" style=\"background:transparent;color:var(--gold);padding:0;\">{}</span>", y.year) },
            winner = esc(&y.winner),
            studio = esc(&y.studio),
            publisher = if y.publisher == y.studio { String::new() } else { format!(" · {}", esc(&y.publisher)) },
            note = esc(&y.note),
        );
    }
    html
}

fn render_chart(years: &[Year]) -> (String, String) {
    let pubs = tally(years, |y| &y.publisher);
    let max = pubs.first().map_or(1, |p| p.1) as f32;
    let mut html = String::new();
    for (i, (name, n)) in pubs.iter().enumerate() {
        let pct = (*n as f32 / max * 100.0).max(18.0);
        let _ = writeln!(
            html,
            "      <li class=\"bar{top}\"><span class=\"name\">{name}</span><span class=\"track\"><span class=\"fill\" style=\"--w:{pct:.1}%;--d:{d:.2}s\">{label}</span></span></li>",
            top = if *n as f32 == max { " top" } else { "" },
            name = esc(name),
            d = 0.3 + i as f32 * 0.08,
            label = plural(*n, "win"),
        );
    }
    let caption = format!(
        "{} publishers have shared {} trophies since the first show.",
        pubs.len(),
        years.len()
    );
    (html, caption)
}

fn build() -> Result<(String, usize), String> {
    let raw = fs::read_to_string(DATA).map_err(|e| format!("can't read {DATA}: {e}"))?;
    let mut data: Data = toml::from_str(&raw).map_err(|e| format!("{DATA} has an error:\n{e}"))?;
    validate(&data).map_err(|e| format!("{DATA} needs fixing:\n  • {e}"))?;
    data.years.sort_by_key(|y| std::cmp::Reverse(y.year)); // newest first, whatever order the file uses

    let template = fs::read_to_string(TEMPLATE).map_err(|e| format!("can't read {TEMPLATE}: {e}"))?;
    let (chart, caption) = render_chart(&data.years);
    let first = data.years.last().map_or(0, |y| y.year).to_string();
    let latest = data.years.first().map_or(0, |y| y.year).to_string();

    let page = template
        .replace("{{GENERATED_NOTE}}", "Generated by the Rust builder from data/winners.toml. Do not edit by hand; run `cargo run --release`.")
        .replace("{{TITLE}}", &esc(&data.site.title))
        .replace("{{SUBTITLE}}", &esc(&data.site.subtitle))
        .replace("{{FIRST}}", &first)
        .replace("{{LATEST}}", &latest)
        .replace("{{TOTAL}}", &data.years.len().to_string())
        .replace("{{STATS}}", &render_stats(&data.years))
        .replace("{{TIMELINE}}", &render_timeline(&data.years))
        .replace("{{CHART_CAPTION}}", &esc(&caption))
        .replace("{{CHART}}", &chart);

    if page.contains("{{") {
        return Err(format!("{TEMPLATE} still has an unknown placeholder"));
    }
    Ok((page, data.years.len()))
}

fn main() {
    let check = env::args().any(|a| a == "--check");
    match build() {
        Ok((page, n)) => {
            if check {
                if fs::read_to_string(OUTPUT).unwrap_or_default() != page {
                    eprintln!("✗ {OUTPUT} is out of date. Run `cargo run --release` and commit the result.");
                    process::exit(1);
                }
                println!("✓ {OUTPUT} is up to date ({n} winners)");
            } else if let Err(e) = fs::write(OUTPUT, page) {
                eprintln!("✗ can't write {OUTPUT}: {e}");
                process::exit(1);
            } else {
                println!("✓ Built {OUTPUT}: {n} winners");
            }
        }
        Err(e) => {
            eprintln!("✗ {e}");
            process::exit(1);
        }
    }
}
