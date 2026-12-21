//! Public display only. The registry is an editorial allowlist, not a payment ledger.
//! Add a placement only after staff verify the public repository and right to
//! promote it, confirm the booking off-site, and review the public copy.
//! Do not store buyer details, payment IDs, tokens, or receipts in this file.
use chrono::{DateTime, Datelike, Days, Months, NaiveDate, Utc};
use repopulso::{esc, local_day, repo_ref};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::fmt::Write;

const BASE: &str = "/repopulso";
const CONTACT: &str = "contacto@alicelabs.site";
const NOTICE: &str = "Paid placement is separate from editorial rankings. It does not buy stars, votes, reviews, or a recommendation.";

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Tier {
    Day,
    Week,
    Month,
}
impl Tier {
    const ALL: [Self; 3] = [Self::Day, Self::Week, Self::Month];

    fn id(self) -> &'static str {
        match self { Self::Day => "today", Self::Week => "this-week", Self::Month => "this-month" }
    }
    fn title(self) -> &'static str {
        match self { Self::Day => "Today", Self::Week => "This Week", Self::Month => "This Month" }
    }
    fn plan(self) -> &'static str {
        match self { Self::Day => "One day", Self::Week => "One week", Self::Month => "One month" }
    }
    fn detail(self) -> &'static str {
        match self {
            Self::Day => "For a release, launch or milestone. Runs on one Quito calendar date.",
            Self::Week => "For an update that benefits from more time. Runs Monday through Sunday.",
            Self::Month => "For sustained visibility. Runs for one full calendar month.",
        }
    }
    fn bounds(self, day: NaiveDate) -> Option<(NaiveDate, NaiveDate)> {
        let (start, until) = match self {
            Self::Day => (day, day.checked_add_days(Days::new(1))?),
            Self::Week => {
                let start = day.checked_sub_days(Days::new(u64::from(day.weekday().num_days_from_monday())))?;
                (start, start.checked_add_days(Days::new(7))?)
            }
            Self::Month => {
                let start = day.with_day(1)?;
                (start, start.checked_add_months(Months::new(1))?)
            }
        };
        Some((start, until))
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Placement {
    tier: Tier,
    starts_on: NaiveDate,
    reviewed_on: NaiveDate,
    ownership_confirmed: bool,
    booking_confirmed: bool,
    repository: String,
    summary: String,
}

#[derive(Debug, Serialize)]
struct Listing {
    repository: String,
    name: String,
    forge: String,
    summary: String,
    label: &'static str,
}

fn public_placement(p: &Placement, tier: Tier, start: NaiveDate, day: NaiveDate) -> Option<Listing> {
    let summary = p.summary.trim();
    if p.tier != tier || p.starts_on != start || p.reviewed_on > p.starts_on
        || p.reviewed_on > day || !p.ownership_confirmed || !p.booking_confirmed
        || summary.is_empty() || summary.chars().count() > 170
        || summary.chars().any(char::is_control) {
        return None;
    }
    let (forge, name) = repo_ref(&p.repository)?;
    if name.split('/').any(|part| part.is_empty() || matches!(part, "." | ".." | "-")) {
        return None;
    }
    let host = match forge.as_str() {
        "GitHub" => "github.com", "GitLab" => "gitlab.com", "Codeberg" => "codeberg.org", _ => return None,
    };
    Some(Listing {
        repository: format!("https://{host}/{name}"),
        name, forge, summary: summary.into(), label: "Sponsored",
    })
}

fn window(placements: &[Placement], tier: Tier, day: NaiveDate) -> Value {
    let Some((from, until)) = tier.bounds(day) else { return json!(null) };
    let mut listings = placements.iter().filter_map(|p| public_placement(p, tier, from, day)).collect::<Vec<_>>();
    listings.sort_by_cached_key(|listing| listing.repository.to_ascii_lowercase());
    listings.dedup_by(|a, b| a.repository.eq_ignore_ascii_case(&b.repository));
    json!({
        "id": tier.id(), "title": tier.title(), "starts_on": from,
        "ends_before": until, "placements": listings
    })
}

fn registry() -> Vec<Placement> {
    serde_json::from_str(include_str!("sponsors.json")).expect("sponsors.json must be a valid public registry")
}

pub(crate) fn list(now: DateTime<Utc>) -> Value {
    let day = local_day(now.timestamp_millis());
    let placements = registry();
    let windows = Tier::ALL.iter().map(|tier| window(&placements, *tier, day)).collect::<Vec<_>>();
    json!({
        "schema_version": 1, "kind": "sponsored_placements", "timezone": "America/Guayaquil",
        "as_of": day, "editorial_ranking": false, "notice": NOTICE,
        "windows": windows
    })
}

pub(crate) fn board(now: DateTime<Utc>) -> String {
    render_board(&list(now))
}

fn render_board(data: &Value) -> String {
    let mut h = format!(r#"<section class="rp-sponsor" aria-labelledby="rp-sponsor-heading"><div class="rp-results-head"><h2 id="rp-sponsor-heading">Sponsored spotlight</h2><a href="{BASE}/promote/">Promote your repo ↗</a></div><p>{NOTICE}</p><div class="rp-plan-grid">"#);
    for window in data["windows"].as_array().into_iter().flatten() {
        let start = window["starts_on"].as_str().unwrap_or("");
        let end = window["ends_before"].as_str()
            .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
            .and_then(|d| d.pred_opt()).map(|d| d.to_string()).unwrap_or_default();
        let dates = if start == end { start.to_owned() } else { format!("{start} to {end}") };
        let _ = write!(h, r#"<section class="rp-plan" id="sponsor-{}"><h3>{}</h3><p class="rp-sponsor-dates">{}</p>"#,
            esc(window["id"].as_str().unwrap_or("")), esc(window["title"].as_str().unwrap_or("")), esc(&dates));
        let rows = window["placements"].as_array().map(Vec::as_slice).unwrap_or_default();
        if rows.is_empty() {
            h.push_str(r#"<p class="rp-sponsor-empty">No active placements.</p>"#);
        } else {
            h.push_str(r#"<ul class="rp-sponsor-list">"#);
            for row in rows {
                let _ = write!(h, r#"<li><span class="rp-sponsor-badge">Sponsored</span> <a href="{}" rel="sponsored nofollow">{}</a><p>{}</p></li>"#,
                    esc(row["repository"].as_str().unwrap_or("")), esc(row["name"].as_str().unwrap_or("")),
                    esc(row["summary"].as_str().unwrap_or("")));
            }
            h.push_str("</ul>");
        }
        h.push_str("</section>");
    }
    h.push_str(r#"</div><p class="rp-sponsor-note">Dates use Quito time (UTC−05:00).</p></section>"#);
    h
}

pub(crate) fn promote() -> String {
    let mut h = format!(r#"<section class="rp-sponsor" aria-labelledby="rp-promote-heading"><h2 id="rp-promote-heading">Choose a placement</h2><p>{NOTICE}</p><div class="rp-plan-grid">"#);
    for tier in Tier::ALL {
        let subject = format!("RepoPulso sponsorship inquiry: {}", tier.plan());
        let query: String = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("subject", &subject)
            .append_pair("body", "Public repository URL:\nPreferred date or period:\nOne sentence about the release or project:\n")
            .finish().replace('+', "%20");
        let _ = write!(h, r#"<section class="rp-plan"><span class="rp-sponsor-badge">{}</span><h3>{}</h3><p>{}</p><a class="cta" href="mailto:{CONTACT}?{}">Request {} placement</a></section>"#,
            tier.title(), tier.plan(), tier.detail(), esc(&query), tier.id().replace('-', " "));
    }
    let _ = write!(h, r#"</div><div class="rp-feature"><h3>How reservations work</h3><ol><li>Email a public GitHub, GitLab or Codeberg URL, your preferred dates, and a short project summary.</li><li>AliceLabs checks whether the project qualifies and confirms availability and price before any payment.</li><li>If approved and booked, the placement appears with the Sponsored label and expires at the end of the agreed period.</li></ol><p>This page does not collect payment or contact details. Read the <a href="{BASE}/privacy/">privacy policy</a> and <a href="{BASE}/terms/">terms</a>, or <a href="{BASE}/sponsored/">view current placements</a>.</p></div></section>"#);
    h
}

#[cfg(test)]
mod tests {
    use super::*;
    fn date(s: &str) -> NaiveDate { NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap() }
    fn placement(tier: Tier, starts_on: &str) -> Placement {
        Placement { tier, starts_on: date(starts_on), reviewed_on: date(starts_on), ownership_confirmed: true,
            booking_confirmed: true, repository: "https://github.com/org/repo".into(), summary: "Sample release".into() }
    }
    #[test] fn calendar_windows_handle_monday_and_month_end() {
        assert_eq!(Tier::Week.bounds(date("2026-12-27")), Some((date("2026-12-21"), date("2026-12-28"))));
        assert_eq!(Tier::Month.bounds(date("2026-12-31")), Some((date("2026-12-01"), date("2027-01-01"))));
        assert_eq!(Tier::Day.bounds(date("2026-12-31")), Some((date("2026-12-31"), date("2027-01-01"))));
    }
    #[test] fn unverified_expired_and_non_repo_links_are_not_listed() {
        let day = date("2026-12-21");
        let mut p = placement(Tier::Day, "2026-12-20");
        assert!(window(&[p], Tier::Day, day)["placements"].as_array().unwrap().is_empty());
        p = placement(Tier::Day, "2026-12-21");
        p.ownership_confirmed = false;
        assert!(public_placement(&p, Tier::Day, day, day).is_none());
        p.ownership_confirmed = true;
        p.repository = "https://github.com.attacker.example/org/repo".into();
        assert!(public_placement(&p, Tier::Day, day, day).is_none());
    }
    #[test] fn placements_appear_once_and_expire_automatically() {
        let from = "2026-12-21";
        let rows = [placement(Tier::Week, from), placement(Tier::Week, from)];
        assert_eq!(window(&rows, Tier::Week, date("2026-12-27"))["placements"].as_array().unwrap().len(), 1);
        assert_eq!(window(&rows, Tier::Week, date("2026-12-28"))["placements"].as_array().unwrap().len(), 0);
    }
    #[test] fn render_an_empty_board_and_reservation_link() {
        let day = date("2026-12-21");
        let empty = Tier::ALL.iter().map(|tier| window(&[], *tier, day)).collect::<Vec<_>>();
        assert_eq!(render_board(&json!({"windows": empty})).matches("No active placements.").count(), 3);
        let now = "2026-12-21T05:00:00Z".parse().unwrap();
        assert!(board(now).contains("Sponsored spotlight"));
        assert!(promote().contains("mailto:contacto@alicelabs.site?"));
    }
}
