//! The island's view of the yravgSubMeetly helper (the Rust engine in
//! engine-rs) over loopback: `GET /health`, `GET /notes`, `POST /notes`.
//!
//! The contract is the one `src/lib/notes-sync.js` writes and
//! the engine's note normalizer reads: a note document with `items[]` (ref, type,
//! text, owner, due, status, review, confidence), a `meeting{}` block
//! (attendees, chair, agenda counts, issuedAt) and, from the macOS app, a
//! `transcript[]` of `{t0, t1, source, translation}`.
//!
//! Everything here is pure except [`request`] and [`fetch`], which speak
//! plain HTTP/1.1 to `127.0.0.1` with `std::net` only. The pages ask this
//! module which of the five states they are in ([`PageState`]) and what a
//! decision button changes ([`decide`]); nothing in it draws.

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::time::Duration;

/// The engine's default port (`PORT`).
pub const DEFAULT_PORT: u16 = 17865;
/// The port to talk to: `YSM_HELPER_PORT`, else the helper's default.
pub fn port_from_env(var: Option<&str>) -> u16 {
    var.and_then(|v| v.trim().parse().ok()).filter(|p| *p != 0).unwrap_or(DEFAULT_PORT)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Decision,
    Action,
    Question,
    Risk,
    Metric,
    Info,
}

impl Kind {
    pub fn parse(s: &str) -> Kind {
        match s {
            "decision" => Kind::Decision,
            "action" => Kind::Action,
            "question" => Kind::Question,
            "risk" => Kind::Risk,
            "metric" => Kind::Metric,
            _ => Kind::Info,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Kind::Decision => "Decision",
            Kind::Action => "Action",
            Kind::Question => "Question",
            Kind::Risk => "Risk",
            Kind::Metric => "Metric",
            Kind::Info => "Info",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Open,
    Progress,
    Closed,
    Carried,
}

impl Status {
    fn parse(s: &str) -> Status {
        match s {
            "progress" => Status::Progress,
            "closed" => Status::Closed,
            "carried" => Status::Carried,
            _ => Status::Open,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Review {
    Ai,
    Accepted,
    Edited,
}

impl Review {
    fn parse(s: &str) -> Review {
        match s {
            "accepted" => Review::Accepted,
            "edited" => Review::Edited,
            _ => Review::Ai,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub rf: String,
    pub kind: Kind,
    pub text: String,
    pub owner: Option<String>,
    pub due: Option<String>,
    pub status: Status,
    pub review: Review,
}

impl Item {
    /// A decision, action or question nobody has taken yet: it waits on a person.
    pub fn waits(&self) -> bool {
        self.status == Status::Open && self.review == Review::Ai && matches!(self.kind, Kind::Decision | Kind::Action | Kind::Question)
    }

    /// Still open for the Inbox: an action, question or risk that is not closed.
    pub fn inbox_open(&self) -> bool {
        matches!(self.kind, Kind::Action | Kind::Question | Kind::Risk) && self.status != Status::Closed
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub t0: f64,
    pub t1: f64,
    pub source: String,
    pub translation: String,
    /// Who said it ("You", "Others", "Speaker 2"); empty when the engine did not label it.
    pub speaker: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub id: String,
    pub title: String,
    pub date: String,
    pub issued: bool,
    pub items: Vec<Item>,
    pub transcript: Vec<Line>,
    pub attendees: Vec<String>,
    pub agenda_total: u32,
    pub agenda_covered: u32,
    /// The document as the helper sent it. A decision edits this and posts it
    /// back, so keys this version does not know survive the round trip.
    pub raw: Value,
}

impl Note {
    pub fn waiting(&self) -> usize {
        self.items.iter().filter(|i| i.waits()).count()
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Health {
    pub engine: String,
    pub model: String,
    pub device: String,
    pub compute: String,
    pub translate: bool,
    pub platform: String,
    /// The Rust engine (it decodes media itself); false for the Python helper.
    pub rust: bool,
}

fn text(v: &Value, k: &str) -> Option<String> {
    v.get(k).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
}

pub fn parse_health(body: &str) -> Option<Health> {
    let v: Value = serde_json::from_str(body).ok()?;
    if v.get("ok").and_then(Value::as_bool) != Some(true) {
        return None;
    }
    Some(Health {
        engine: text(&v, "engine").unwrap_or_default(),
        model: text(&v, "model").unwrap_or_default(),
        device: text(&v, "device").unwrap_or_default(),
        compute: text(&v, "compute").unwrap_or_default(),
        translate: v.get("translate").and_then(Value::as_bool).unwrap_or(false),
        platform: text(&v, "platform").unwrap_or_default(),
        rust: text(&v, "media_decoder").as_deref() == Some("symphonia"),
    })
}

/// The engine's last caption (`GET /live`): the line, and how long the
/// engine took for it against the audio it heard. `seq` 0 = nothing yet.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Live {
    pub seq: u64,
    pub source: String,
    pub translation: String,
    pub ms: Option<u64>,
    pub audio_s: Option<f64>,
    /// Compute seconds per audio second; under 1 keeps up with real time.
    pub rtf: Option<f64>,
    /// When the engine heard it (epoch ms, the engine's clock).
    pub at: Option<u64>,
}

/// Engine lines kept for the "Recent lines" cards ([`View::earlier`]).
pub const EARLIER_KEPT: usize = 12;

/// How long a line counts as "now" for the collapsed pill.
pub const LIVE_FRESH_MS: u64 = 8_000;

impl Live {
    /// A real line heard at most [`LIVE_FRESH_MS`] before `now_ms`.
    pub fn fresh(&self, now_ms: u64) -> bool {
        self.seq > 0 && !self.source.is_empty() && self.at.is_some_and(|a| now_ms.saturating_sub(a) <= LIVE_FRESH_MS)
    }
}

pub fn parse_live(body: &str) -> Option<Live> {
    let v: Value = serde_json::from_str(body).ok()?;
    let seq = v.get("seq").and_then(Value::as_u64)?;
    Some(Live {
        seq,
        source: text(&v, "source").unwrap_or_default(),
        translation: text(&v, "translation").unwrap_or_default(),
        ms: v.get("ms").and_then(Value::as_u64),
        audio_s: v.get("audio_s").and_then(Value::as_f64),
        rtf: v.get("rtf").and_then(Value::as_f64),
        at: v.get("at").and_then(Value::as_u64),
    })
}

/// Epoch milliseconds now, to age a [`Live`] line against.
pub fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

fn parse_item(v: &Value, n: usize) -> Option<Item> {
    let body = text(v, "text")?;
    Some(Item {
        rf: text(v, "ref").unwrap_or_else(|| format!("I-{}", n + 1)),
        kind: Kind::parse(v.get("type").and_then(Value::as_str).unwrap_or("")),
        text: body,
        owner: text(v, "owner"),
        due: text(v, "due"),
        status: Status::parse(v.get("status").and_then(Value::as_str).unwrap_or("")),
        review: Review::parse(v.get("review").and_then(Value::as_str).unwrap_or("")),
    })
}

fn parse_note(v: &Value) -> Option<Note> {
    let id = text(v, "id")?;
    let meeting = v.get("meeting");
    let meeting_str = |k: &str| meeting.and_then(|m| text(m, k));
    let agenda = meeting.and_then(|m| m.get("agenda"));
    let count = |k: &str| agenda.and_then(|a| a.get(k)).and_then(Value::as_u64).unwrap_or(0) as u32;
    Some(Note {
        title: text(v, "title").unwrap_or_else(|| "Meeting".into()),
        date: text(v, "date").unwrap_or_default(),
        issued: text(v, "status").as_deref() == Some("issued") || meeting_str("issuedAt").is_some(),
        items: v.get("items").and_then(Value::as_array).map(|a| a.iter().enumerate().filter_map(|(n, i)| parse_item(i, n)).collect()).unwrap_or_default(),
        transcript: v
            .get("transcript")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|l| {
                        let source = text(l, "source")?;
                        Some(Line {
                            t0: l.get("t0").and_then(Value::as_f64).unwrap_or(0.0),
                            t1: l.get("t1").and_then(Value::as_f64).unwrap_or(0.0),
                            source,
                            translation: text(l, "translation").unwrap_or_default(),
                            speaker: text(l, "speaker").unwrap_or_default(),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default(),
        attendees: meeting.and_then(|m| m.get("attendees")).and_then(Value::as_array).map(|a| a.iter().filter_map(|x| x.as_str()).map(person_name).collect()).unwrap_or_default(),
        agenda_total: count("total"),
        agenda_covered: count("covered"),
        raw: v.clone(),
        id,
    })
}

/// "Mei Lin (Client HSE)" -> "Mei Lin".
fn person_name(s: &str) -> String {
    s.split(" (").next().unwrap_or(s).trim().to_string()
}

/// The notes of a `GET /notes` body, newest first as the helper keeps them.
pub fn parse_notes(body: &str) -> Option<Vec<Note>> {
    let v: Value = serde_json::from_str(body).ok()?;
    Some(v.get("notes")?.as_array()?.iter().filter_map(parse_note).collect())
}

/// One industry vocabulary pack reported by `GET /packs`.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct PackInfo {
    pub slug: String,
    pub name: String,
}

/// Parse `GET /packs` (`{"field":...,"packs":[{"slug":...,"name":...}, ...]}`).
pub fn parse_packs(body: &str) -> Vec<PackInfo> {
    let Ok(v) = serde_json::from_str::<Value>(body) else { return Vec::new() };
    let Some(arr) = v.get("packs").and_then(Value::as_array) else { return Vec::new() };
    arr.iter()
        .filter_map(|p| {
            let slug = text(p, "slug")?.trim().to_string();
            let name = text(p, "name").map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).unwrap_or_else(|| slug.clone());
            (!slug.is_empty() && slug != "general").then_some(PackInfo { slug, name })
        })
        .collect()
}

/// Choices for the "Meeting field" picker: always `"general"` ("General") first, then the engine's
/// packs, plus the saved slug if the engine is unreachable (or does not list it).
pub fn meeting_field_options(saved: &str, packs: &[PackInfo]) -> Vec<(String, String)> {
    let mut out = vec![("general".to_string(), "General".to_string())];
    for p in packs {
        if !out.iter().any(|(s, _)| s == &p.slug) {
            out.push((p.slug.clone(), p.name.clone()));
        }
    }
    let saved = saved.trim();
    if !saved.is_empty() && saved != "general" && !out.iter().any(|(s, _)| s == saved) {
        out.push((saved.to_string(), saved.to_string()));
    }
    out
}

/// Display label for `saved` given the engine's `packs`.
pub fn meeting_field_label(saved: &str, packs: &[PackInfo]) -> String {
    let key = saved.trim();
    if key.is_empty() || key == "general" {
        return "General".to_string();
    }
    packs.iter().find(|p| p.slug == key).map_or_else(|| key.to_string(), |p| p.name.clone())
}

/// Cycle `saved` by `step` through [`meeting_field_options`].
pub fn step_meeting_field(saved: &str, step: i32, packs: &[PackInfo]) -> String {
    let opts = meeting_field_options(saved, packs);
    let key = saved.trim();
    let at = opts.iter().position(|(s, _)| s == key).unwrap_or(0) as i32;
    opts[(at + step).rem_euclid(opts.len() as i32) as usize].0.clone()
}

/// What the island knows of the helper.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Snapshot {
    pub health: Health,
    pub notes: Vec<Note>,
    /// None from a helper without `GET /live` (older than this island).
    pub live: Option<Live>,
    /// Where the side panel wants live captions (`GET /ui-prefs`, `captionSurface`).
    pub surface: Surface,
    /// The spoken and target language (and meeting field) the engine keeps (`GET /ui-prefs`).
    pub langs: crate::lang_prefs::LangPrefs,
    /// Industry packs reported by `GET /packs` (empty when the engine is older or unreachable).
    pub packs: Vec<PackInfo>,
}

/// Where live captions show: the page overlay, the island, or both.
/// Contract: missing or unknown = `Overlay`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Surface {
    #[default]
    Overlay,
    Island,
    Both,
}

impl Surface {
    /// Whether the island's pill shows the engine's line.
    pub fn island(self) -> bool {
        self != Surface::Overlay
    }
}

/// `{"prefs":{"captionSurface":"island"}}` (the helper's `GET /ui-prefs`); anything else is `Overlay`.
pub fn parse_surface(body: &str) -> Surface {
    let v: Option<Value> = serde_json::from_str(body).ok();
    match v.as_ref().and_then(|v| v.pointer("/prefs/captionSurface")).and_then(Value::as_str) {
        Some("island") => Surface::Island,
        Some("both") => Surface::Both,
        _ => Surface::Overlay,
    }
}

/// Whether the helper answered the last time we asked.
#[derive(Clone, Debug, PartialEq, Default)]
pub enum Link {
    /// Not asked yet.
    #[default]
    Connecting,
    Online,
    /// Why not, in words for the person.
    Offline(String),
}

/// The five states every page has (boards I01-I08).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageState {
    Normal,
    Empty,
    Error,
    Locked,
    Needs,
}

/// The note the pages show: the newest one.
pub fn current(notes: &[Note]) -> Option<&Note> {
    notes.first()
}

pub fn meeting_state(link: &Link, notes: &[Note]) -> PageState {
    note_state(link, current(notes))
}

/// The Meeting page's state for the meeting it shows (the chosen one, else the newest).
pub fn note_state(link: &Link, note: Option<&Note>) -> PageState {
    if !matches!(link, Link::Online) {
        return PageState::Error;
    }
    match note {
        None => PageState::Empty,
        Some(n) if n.items.is_empty() => PageState::Empty,
        Some(n) if n.issued => PageState::Locked,
        Some(n) if n.waiting() > 0 => PageState::Needs,
        Some(_) => PageState::Normal,
    }
}

/// An open item and the meeting it came from.
#[derive(Clone, Debug, PartialEq)]
pub struct InboxRow<'a> {
    pub note: &'a Note,
    pub item: &'a Item,
}

/// Open items across meetings. Issued meetings are read-only and listed
/// apart ([`inbox_locked`]).
pub fn inbox(notes: &[Note]) -> Vec<InboxRow<'_>> {
    notes.iter().filter(|n| !n.issued).flat_map(|n| n.items.iter().filter(|i| i.inbox_open()).map(move |item| InboxRow { note: n, item })).collect()
}

/// Open items that sit in issued meetings.
pub fn inbox_locked(notes: &[Note]) -> usize {
    notes.iter().filter(|n| n.issued).map(|n| n.items.iter().filter(|i| i.inbox_open()).count()).sum()
}

pub fn inbox_state(link: &Link, notes: &[Note]) -> PageState {
    if !matches!(link, Link::Online) {
        PageState::Error
    } else if !inbox(notes).is_empty() {
        PageState::Normal
    } else if inbox_locked(notes) > 0 {
        PageState::Locked
    } else {
        PageState::Empty
    }
}

/// The three caption lines of the Live page.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Captions {
    pub previous: String,
    pub current: String,
    pub translation: String,
    /// Who said the current line (empty when not labelled).
    pub speaker: String,
}

/// The lines up to and including index `at` (the newest when `None`: a
/// paused page passes the index it froze on).
pub fn captions(note: &Note, at: Option<usize>) -> Captions {
    let n = note.transcript.len();
    if n == 0 {
        return Captions::default();
    }
    let i = at.map_or(n - 1, |a| a.min(n - 1));
    Captions {
        previous: if i > 0 { note.transcript[i - 1].source.clone() } else { String::new() },
        current: note.transcript[i].source.clone(),
        translation: note.transcript[i].translation.clone(),
        speaker: note.transcript[i].speaker.clone(),
    }
}

/// `following`: the person has not pressed Stop on the Live page.
pub fn live_state(link: &Link, notes: &[Note], following: bool) -> PageState {
    if !matches!(link, Link::Online) {
        return PageState::Error;
    }
    match current(notes) {
        Some(n) if n.issued && !n.transcript.is_empty() => PageState::Locked,
        Some(n) if following && !n.transcript.is_empty() => {
            if n.waiting() > 0 {
                PageState::Needs
            } else {
                PageState::Normal
            }
        }
        _ => PageState::Empty,
    }
}

/// What the three decision buttons and Assign change on an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    /// A person confirms what the engine wrote.
    Accept,
    /// A question that got its answer.
    Answered,
    /// Move it to the next meeting.
    Carry,
    /// Give it to the next attendee after the current owner.
    Assign,
}

/// The person Assign gives `item` to: the next attendee after its owner (the
/// first when it has none or the owner is not listed).
pub fn next_owner(item: &Item, attendees: &[String]) -> Option<String> {
    if attendees.is_empty() {
        return None;
    }
    let at = item.owner.as_deref().and_then(|o| attendees.iter().position(|a| a == o));
    Some(attendees[at.map_or(0, |i| (i + 1) % attendees.len())].clone())
}

/// The `POST /notes` body that applies `d` to the item `rf` of `note`, or
/// `None` when the meeting is issued, the item is missing, or Assign has
/// nobody to give it to. The document is the helper's own, edited in place,
/// so nothing the island does not know is lost; an action's entry in the
/// v1 `actions[]` list follows its status (older readers use that list).
pub fn decide(note: &Note, rf: &str, d: Decision) -> Option<String> {
    if note.issued {
        return None;
    }
    let item = note.items.iter().find(|i| i.rf == rf)?;
    let owner = if d == Decision::Assign { Some(next_owner(item, &note.attendees)?) } else { None };
    let mut doc = note.raw.clone();
    let it = doc.get_mut("items")?.as_array_mut()?.iter_mut().find(|i| i.get("ref").and_then(Value::as_str) == Some(rf))?;
    match d {
        Decision::Accept => it["review"] = json!("accepted"),
        Decision::Answered => {
            it["status"] = json!("closed");
            it["review"] = json!("accepted");
        }
        Decision::Carry => it["status"] = json!("carried"),
        Decision::Assign => {
            it["owner"] = json!(owner);
            it["review"] = json!("edited");
        }
    }
    let status = it.get("status").cloned();
    let owner_now = it.get("owner").cloned();
    if let (Some(actions), Some(status)) = (doc.get_mut("actions").and_then(Value::as_array_mut), status) {
        if let Some(a) = actions.iter_mut().find(|a| a.get("id").and_then(Value::as_str) == Some(rf)) {
            a["status"] = if status == json!("closed") { json!("closed") } else { json!("open") };
            if let Some(o) = owner_now.filter(|o| !o.is_null()) {
                a["owner"] = o;
            }
        }
    }
    serde_json::to_string(&json!({ "note": doc })).ok()
}

/// Talk time as far as the register knows it: how many items each speaker
/// raised (the helper's transcript lines carry no speaker), most first.
pub fn talk_share(note: &Note) -> Vec<(String, f32)> {
    let mut by: Vec<(String, u32)> = Vec::new();
    for who in note.items.iter().filter_map(|i| i.owner.clone()) {
        match by.iter_mut().find(|(n, _)| *n == who) {
            Some((_, c)) => *c += 1,
            None => by.push((who, 1)),
        }
    }
    let total: u32 = by.iter().map(|(_, c)| c).sum();
    by.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    by.into_iter().map(|(n, c)| (n, c as f32 / total.max(1) as f32)).collect()
}

/// One HTTP/1.1 request to the helper on loopback. Returns the status and body.
pub fn request(port: u16, method: &str, path: &str, body: Option<&str>) -> Result<(u16, String), String> {
    request_bytes(port, method, path, "application/json", body.unwrap_or("").as_bytes(), Duration::from_secs(4))
}

/// [`request`] with a binary body and its own read timeout (`/draft` waits on a model).
pub fn request_bytes(port: u16, method: &str, path: &str, content_type: &str, payload: &[u8], wait: Duration) -> Result<(u16, String), String> {
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let mut s = TcpStream::connect_timeout(&addr, Duration::from_millis(800)).map_err(|e| e.to_string())?;
    let _ = s.set_read_timeout(Some(wait));
    let _ = s.set_write_timeout(Some(Duration::from_secs(4)));
    let head = format!("{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\n\r\n", payload.len());
    s.write_all(head.as_bytes()).and_then(|_| s.write_all(payload)).map_err(|e| e.to_string())?;
    let mut raw = Vec::new();
    s.read_to_end(&mut raw).map_err(|e| e.to_string())?;
    parse_response(&raw)
}

/// The status line and body of a raw HTTP response.
pub fn parse_response(raw: &[u8]) -> Result<(u16, String), String> {
    let split = raw.windows(4).position(|w| w == b"\r\n\r\n").ok_or("no response")?;
    let head = String::from_utf8_lossy(&raw[..split]);
    let status = head.lines().next().and_then(|l| l.split_whitespace().nth(1)).and_then(|c| c.parse().ok()).ok_or("bad status line")?;
    let body = &raw[split + 4..];
    // The helpers send Content-Length; a chunked body would need its own reader.
    if head.to_ascii_lowercase().contains("transfer-encoding: chunked") {
        return Err("chunked responses are not supported".into());
    }
    Ok((status, String::from_utf8_lossy(body).into_owned()))
}

/// Ask `/health` and `/notes`. An answer that is not JSON of the expected
/// shape counts as "not the helper".
pub fn fetch(port: u16) -> Result<Snapshot, String> {
    let (code, body) = request(port, "GET", "/health", None).map_err(|e| format!("The engine is not running ({e})."))?;
    let health = if code == 200 { parse_health(&body) } else { None }.ok_or_else(|| format!("Port {port} answered, but not as the engine."))?;
    let (code, body) = request(port, "GET", "/notes", None)?;
    let notes = if code == 200 { parse_notes(&body) } else { None }.ok_or("The engine's notes could not be read.")?;
    // An older helper has no /live (404): the island falls back to the note's transcript.
    let live = request(port, "GET", "/live", None).ok().filter(|(code, _)| *code == 200).and_then(|(_, body)| parse_live(&body));
    // Missing on an older helper (404) = the overlay only.
    let prefs = request(port, "GET", "/ui-prefs", None).ok().filter(|(code, _)| *code == 200).map(|(_, b)| b).unwrap_or_default();
    // Missing on an older helper (404) = General only.
    let packs = request(port, "GET", "/packs", None).ok().filter(|(code, _)| *code == 200).map(|(_, b)| parse_packs(&b)).unwrap_or_default();
    Ok(Snapshot { health, notes, live, surface: parse_surface(&prefs), langs: crate::lang_prefs::parse(&prefs), packs })
}

/// `POST /notes` with a body from [`decide`].
pub fn post_note(port: u16, body: &str) -> Result<(), String> {
    let (code, reply) = request(port, "POST", "/notes", Some(body))?;
    if code == 200 {
        Ok(())
    } else {
        Err(serde_json::from_str::<Value>(&reply).ok().and_then(|v| text(&v, "error")).unwrap_or_else(|| format!("The engine said {code}.")))
    }
}

/// `DELETE /notes/<id>`: the meeting is gone from the engine's notes (cannot be undone).
pub fn delete_note(port: u16, id: &str) -> Result<(), String> {
    let (code, reply) = request(port, "DELETE", &format!("/notes/{}", crate::urlenc::encode(id)), None)?;
    if code == 200 {
        Ok(())
    } else {
        Err(serde_json::from_str::<Value>(&reply).ok().and_then(|v| text(&v, "error")).unwrap_or_else(|| format!("The engine said {code}.")))
    }
}

/// What `POST /draft` heard: the line and its translation (both empty for a silent window), and
/// why the translation is missing when it is (`translateState`).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Draft {
    pub source: String,
    pub translation: String,
    pub translate: Option<crate::capture::TranslateState>,
    /// Where the line was heard: "local", or the cloud speech provider ("groq", "openai").
    pub asr_via: String,
    /// Which translation engine answered: "opus-mt", "llm", "whisper", or a cloud provider id.
    pub translate_via: String,
    /// The model repository id that produced the translation (e.g. "Helsinki-NLP/opus-mt-en-id").
    pub translate_model: String,
    /// The spoken language the engine used or detected (when reported).
    pub language: String,
    /// Number of glossary / heard-as fixes applied by the engine (when reported).
    pub fixes: u32,
}

impl Draft {
    /// Heard by the person's cloud speech service, not this computer.
    pub fn cloud(&self) -> bool {
        !self.asr_via.is_empty() && self.asr_via != "local"
    }
}

/// The engine's answer to `/draft`: the line, or the reason as one sentence. A 409
/// `model-not-downloaded` is the speech model (the translation one never fails a draft: it
/// answers with `translateState`), and says [`crate::capture::SPEECH_MISSING`].
pub fn parse_draft(code: u16, body: &str) -> Result<Draft, String> {
    let v: Option<Value> = serde_json::from_str(body).ok();
    if code == 200 {
        let v = v.ok_or("The engine's answer was not JSON.")?;
        return Ok(Draft {
            source: text(&v, "source").unwrap_or_default(),
            translation: text(&v, "translation").unwrap_or_default(),
            translate: text(&v, "translateState").and_then(|s| crate::capture::TranslateState::parse(&s)),
            asr_via: text(&v, "asr_via").unwrap_or_default(),
            translate_via: text(&v, "translate_via").unwrap_or_default(),
            translate_model: text(&v, "translate_model").unwrap_or_default(),
            language: text(&v, "language").unwrap_or_default(),
            fixes: v.get("fixes").and_then(Value::as_u64).unwrap_or(0) as u32,
        });
    }
    if code == 409 && v.as_ref().and_then(|v| text(v, "code")).as_deref() == Some("model-not-downloaded") {
        return Err(crate::capture::SPEECH_MISSING.into());
    }
    if code == 503 && v.as_ref().and_then(|v| text(v, "code")).as_deref() == Some("busy") {
        return Err(crate::capture::ENGINE_BUSY.into());
    }
    let why = v.as_ref().and_then(|v| text(v, "error")).unwrap_or_else(|| format!("The engine said {code}."));
    // Engine errors can be long (a missing model prints its whole path chain).
    Err(why.chars().take(160).collect())
}

/// `POST /draft`: 16 kHz mono f32 PCM in, a caption out. The engine also keeps
/// it for `GET /live`, which is what the pill reads, except an `interim` (PMM-025): the spoken text
/// of an utterance still going, with no translation, which the next post replaces.
pub fn post_draft(port: u16, src: &str, tgt: &str, interim: bool, pcm: &[u8]) -> Result<Draft, String> {
    post_draft_with(port, src, tgt, interim, false, pcm)
}

/// `POST /draft`, optionally translating interims in parallel (`translate_interim = true`, using
/// fast OPUS-MT when downloaded).
pub fn post_draft_with(port: u16, src: &str, tgt: &str, interim: bool, translate_interim: bool, pcm: &[u8]) -> Result<Draft, String> {
    post_draft_ctx(port, src, tgt, interim, translate_interim, &crate::capture::DraftCtx::default(), pcm)
}

/// `POST /draft` with meeting field, session id, and previous final source line context.
pub fn post_draft_ctx(port: u16, src: &str, tgt: &str, interim: bool, translate_interim: bool, ctx: &crate::capture::DraftCtx<'_>, pcm: &[u8]) -> Result<Draft, String> {
    // shortcut: 25 s wait; a cold model load can take longer, and then the next window retries.
    let path = crate::capture::draft_path_with(src, tgt, interim, translate_interim, ctx);
    let (code, body) = request_bytes(port, "POST", &path, "application/octet-stream", pcm, Duration::from_secs(25))?;
    parse_draft(code, &body)
}

/// `POST /translate_refine`: semantic refinement of a finished phrase and its fast draft translation.
/// Returns `None` when no LLM/agent refiner is available (e.g. 501) or the reply is empty.
pub fn post_translate_refine(port: u16, src: &str, tgt: &str, text_src: &str, draft: &str) -> Option<String> {
    let path = format!("/translate_refine?src={src}&tgt={tgt}");
    let payload = serde_json::json!({ "text": text_src, "draft": draft }).to_string();
    let (code, body) = request_bytes(port, "POST", &path, "application/json", payload.as_bytes(), Duration::from_secs(15)).ok()?;
    if code != 200 {
        return None;
    }
    let v: Value = serde_json::from_str(&body).ok()?;
    let out = text(&v, "text")?.trim().to_string();
    (!out.is_empty()).then_some(out)
}

/// Items nobody owns yet (the Talk page asks who).
pub fn unowned(note: &Note) -> usize {
    note.items.iter().filter(|i| i.owner.is_none() && i.kind != Kind::Info).count()
}

pub fn timer_state(link: &Link, notes: &[Note]) -> PageState {
    if !matches!(link, Link::Online) {
        return PageState::Error;
    }
    match current(notes) {
        None => PageState::Empty,
        Some(n) if n.issued => PageState::Locked,
        Some(n) if n.agenda_total == 0 => PageState::Needs,
        Some(_) => PageState::Normal,
    }
}

pub fn talk_state(link: &Link, notes: &[Note]) -> PageState {
    if !matches!(link, Link::Online) {
        return PageState::Error;
    }
    match current(notes) {
        Some(n) if !talk_share(n).is_empty() => {
            if n.issued {
                PageState::Locked
            } else if unowned(n) > 0 {
                PageState::Needs
            } else {
                PageState::Normal
            }
        }
        _ => PageState::Empty,
    }
}

/// No Locked here: the engine has nothing to read-protect.
pub fn engine_state(link: &Link, health: &Health) -> PageState {
    match link {
        Link::Offline(_) => PageState::Error,
        Link::Connecting => PageState::Empty,
        Link::Online if !health.translate => PageState::Needs,
        Link::Online => PageState::Normal,
    }
}

/// "m:ss" or "h:mm:ss".
pub fn clock(secs: f64) -> String {
    let t = secs.max(0.0) as u64;
    if t >= 3600 {
        format!("{}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60)
    } else {
        format!("{}:{:02}", t / 60, t % 60)
    }
}

/// A stopwatch on the island's own clock (mono seconds), for the Agenda timer.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Stopwatch {
    since: Option<f64>,
    before: f64,
}

impl Stopwatch {
    pub fn running(&self) -> bool {
        self.since.is_some()
    }
    pub fn elapsed(&self, now: f64) -> f64 {
        self.before + self.since.map_or(0.0, |s| (now - s).max(0.0))
    }
    pub fn toggle(&mut self, now: f64) {
        match self.since.take() {
            Some(s) => self.before += (now - s).max(0.0),
            None => self.since = Some(now),
        }
    }
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// Round trips kept for the Engine monitor's bars.
pub const RTT_KEPT: usize = 24;

/// Everything the island pages read of the helper, owned by the UI thread.
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub link: Link,
    pub snap: Snapshot,
    /// Live follows the newest line until Stop; Start follows again.
    pub following: bool,
    /// Live is paused on this line of the newest note.
    pub frozen: Option<usize>,
    /// Milliseconds of the last answers, oldest first.
    pub rtt: Vec<u32>,
    pub timer: Stopwatch,
    /// The engine line before its newest one.
    pub prev_line: String,
    /// The engine lines before its newest one, oldest first ([`EARLIER_KEPT`] of them): the
    /// "Recent lines" cards of a session that has no note yet ([`crate::history_cards`]).
    pub earlier: Vec<Line>,
    /// Live is paused on the engine's line: what the page shows meanwhile.
    pub held: Option<Captions>,
    /// The engine's calendar, asked less often than the notes. None until it answers once.
    pub calendar: Option<crate::calendar::Calendar>,
    /// Why the last calendar ask failed; the last good calendar stays on screen.
    pub calendar_err: Option<String>,
    /// The island itself is capturing the PC's audio (`capture`): its line shows
    /// in the pill whatever the extension's caption surface says.
    pub capturing: bool,
    /// The meeting the person chose on the Meeting page (its id); None follows the newest.
    pub selected: Option<String>,
}

impl Default for View {
    fn default() -> Self {
        Self { link: Link::Connecting, snap: Snapshot::default(), following: true, frozen: None, rtt: Vec::new(), timer: Stopwatch::default(), prev_line: String::new(), earlier: Vec::new(), held: None, calendar: None, calendar_err: None, capturing: false, selected: None }
    }
}

impl View {
    /// Take the calendar answer. A failure keeps the last calendar (stale, not blank).
    pub fn apply_calendar(&mut self, r: Result<crate::calendar::Calendar, String>) {
        match r {
            Ok(c) => {
                self.calendar = Some(c);
                self.calendar_err = None;
            }
            Err(e) => self.calendar_err = Some(e),
        }
    }

    /// Take the service's answer: a snapshot and how long it took, or why not.
    /// An offline helper keeps the last notes on screen (stale, not blank).
    pub fn apply(&mut self, r: Result<(Snapshot, u32), String>) {
        match r {
            Ok((snap, ms)) => {
                match (&self.snap.live, &snap.live) {
                    (Some(old), Some(new)) if new.seq > old.seq && old.seq > 0 => {
                        self.prev_line = old.source.clone();
                        self.earlier.push(Line { t0: 0.0, t1: 0.0, source: old.source.clone(), translation: old.translation.clone(), speaker: String::new() });
                        if self.earlier.len() > EARLIER_KEPT {
                            self.earlier.remove(0);
                        }
                    }
                    (_, Some(new)) if new.seq == 0 => {
                        self.prev_line.clear();
                        self.earlier.clear();
                    }
                    _ => {}
                }
                self.link = Link::Online;
                self.snap = snap;
                self.rtt.push(ms);
                if self.rtt.len() > RTT_KEPT {
                    self.rtt.remove(0);
                }
            }
            Err(e) => self.link = Link::Offline(e),
        }
    }

    /// The meeting the pages show: the chosen one while it exists, else the newest.
    pub fn note(&self) -> Option<&Note> {
        self.selected.as_ref().and_then(|id| self.snap.notes.iter().find(|n| &n.id == id)).or_else(|| current(&self.snap.notes))
    }

    /// Where the shown meeting sits, newest first: (1-based position, how many).
    pub fn position(&self) -> (usize, usize) {
        let at = self.note().and_then(|n| self.snap.notes.iter().position(|m| m.id == n.id)).map_or(0, |i| i + 1);
        (at, self.snap.notes.len())
    }

    /// Show the meeting `step` places older (+) or newer (-), stopping at the ends.
    pub fn select_step(&mut self, step: i32) {
        let n = self.snap.notes.len();
        if n == 0 {
            return;
        }
        let at = self.position().0.max(1) as i64 - 1;
        let to = (at + step as i64).clamp(0, n as i64 - 1) as usize;
        self.selected = Some(self.snap.notes[to].id.clone());
    }

    pub fn select(&mut self, id: &str) {
        self.selected = Some(id.to_string());
    }

    /// Pause on the current line, or let go.
    pub fn toggle_pause(&mut self) {
        self.toggle_pause_at(now_ms());
    }

    pub fn toggle_pause_at(&mut self, now_ms: u64) {
        if self.held.take().is_some() {
            return;
        }
        if self.followed_line(now_ms).is_some() {
            self.held = Some(self.captions_at(now_ms));
            return;
        }
        self.frozen = match (self.frozen, self.note()) {
            (None, Some(n)) if !n.transcript.is_empty() => Some(n.transcript.len() - 1),
            _ => None,
        };
    }

    /// Stop following; Start follows again from the newest line.
    pub fn set_following(&mut self, on: bool) {
        self.following = on;
        self.frozen = None;
        self.held = None;
    }

    pub fn live_state(&self) -> PageState {
        self.live_state_at(now_ms())
    }

    pub fn captions(&self) -> Captions {
        self.captions_at(now_ms())
    }

    /// The engine's fresh line, only while the page follows (not paused, not stopped).
    fn followed_line(&self, now_ms: u64) -> Option<&Live> {
        if self.following && self.frozen.is_none() && self.held.is_none() {
            self.live_line(now_ms)
        } else {
            None
        }
    }

    /// The page shows the engine's own fresh line (not a saved meeting's lines): its header must not name an older note.
    pub fn on_live_line(&self) -> bool {
        self.followed_line(now_ms()).is_some()
    }

    /// [`live_state`], plus: with no note to follow, a fresh engine line is enough.
    pub fn live_state_at(&self, now_ms: u64) -> PageState {
        match live_state(&self.link, &self.snap.notes, self.following) {
            PageState::Empty if self.held.is_some() || self.followed_line(now_ms).is_some() => PageState::Normal,
            s => s,
        }
    }

    /// The engine's fresh line (over the one before it) while the page follows;
    /// else the held pair, else the note's lines (a note is saved when a meeting ends).
    pub fn captions_at(&self, now_ms: u64) -> Captions {
        if let Some(h) = &self.held {
            return h.clone();
        }
        match self.followed_line(now_ms) {
            Some(l) => Captions { previous: self.prev_line.clone(), current: l.source.clone(), translation: l.translation.clone(), speaker: String::new() },
            None => self.note().map(|n| captions(n, self.frozen)).unwrap_or_default(),
        }
    }

    /// The "Recent lines" cards above the caption now shown: the lines before the one the page
    /// already shows dim over the caption ([`captions`]'s `previous`), so no line appears twice.
    /// The engine's lines while that is the caption, else the note's. None while the page is held
    /// on an engine line (the cards would drift under a held caption).
    pub fn cards(&self, now_ms: u64, n: u8) -> Vec<crate::history_cards::Card> {
        use crate::history_cards::recent;
        if self.held.is_some() {
            return Vec::new();
        }
        if let Some(l) = self.followed_line(now_ms) {
            let mut lines = self.earlier.clone();
            lines.push(Line { t0: 0.0, t1: 0.0, source: l.source.clone(), translation: l.translation.clone(), speaker: String::new() });
            // [.., older, previous, current]: the cards are the lines before `previous`.
            return lines.len().checked_sub(2).map(|prev| recent(&lines, Some(prev), n)).unwrap_or_default();
        }
        let Some(note) = self.note() else { return Vec::new() };
        let cur = self.frozen.unwrap_or(note.transcript.len().saturating_sub(1)).min(note.transcript.len().saturating_sub(1));
        cur.checked_sub(1).map(|prev| recent(&note.transcript, Some(prev), n)).unwrap_or_default()
    }

    /// Live is paused, on a note line or on the engine's line.
    pub fn paused(&self) -> bool {
        self.frozen.is_some() || self.held.is_some()
    }

    /// What the collapsed pill shows: the engine's fresh line, unless Stop was pressed on the Live page
    /// or the side panel sends captions to the page overlay only. Our own capture overrides the
    /// surface: that pref belongs to the extension's overlay.
    pub fn pill_line(&self, now_ms: u64) -> Option<&Live> {
        if self.following && (self.capturing || self.snap.surface.island()) {
            self.live_line(now_ms)
        } else {
            None
        }
    }

    /// The pill's two lines: the source, and its translation (empty when the engine made none).
    pub fn pill_text(&self, now_ms: u64) -> Option<(&str, &str)> {
        self.pill_line(now_ms).map(|l| (l.source.as_str(), l.translation.as_str()))
    }

    /// The engine's newest line while it is still fresh (the collapsed pill).
    pub fn live_line(&self, now_ms: u64) -> Option<&Live> {
        if !matches!(self.link, Link::Online) {
            return None;
        }
        self.snap.live.as_ref().filter(|l| l.fresh(now_ms))
    }
}

/// `YSM_HELPER_PORT`, else the helper's default.
pub fn configured_port() -> u16 {
    port_from_env(std::env::var("YSM_HELPER_PORT").ok().as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTES: &str = r#"{"notes":[
      {"id":"MOM-1","title":"Rapat K3","date":"2026-02-17","status":"ready","summary":"s",
       "decisions":["Drill dipindah"],"actions":[{"id":"A-1","text":"Topik","owner":null,"due":"Fri","status":"open"}],
       "meeting":{"attendees":["Lars Nilsen (CSE)","Mei Lin"],"agenda":{"total":5,"covered":2},"issuedAt":null},
       "transcript":[{"t0":0,"t1":2,"source":"Satu.","translation":"One."},{"t0":2,"t1":4,"source":"Dua.","translation":"Two."}],
       "items":[
        {"ref":"D-1","type":"decision","text":"Drill dipindah ke Jumat","status":"open","review":"ai"},
        {"ref":"Q-1","type":"question","text":"Near-miss log?","status":"open","review":"ai"},
        {"ref":"A-1","type":"action","text":"Topik","owner":"Mei Lin","due":"Fri","status":"open","review":"accepted"},
        {"ref":"R-1","type":"risk","text":"Heat stress","status":"open","review":"accepted"},
        {"ref":"I-1","type":"info","text":"fyi"}]},
      {"id":"MOM-0","title":"Rapat W01","status":"issued","items":[{"ref":"A-9","type":"action","text":"Lama","status":"open","review":"accepted"}]}
    ]}"#;

    fn notes() -> Vec<Note> {
        parse_notes(NOTES).unwrap()
    }

    #[test]
    fn draft_answers_become_a_line_or_one_sentence() {
        let d = parse_draft(200, r#"{"source":" Hallo Welt ","translation":"Hello world","ms":900}"#).unwrap();
        assert_eq!((d.source.as_str(), d.translation.as_str()), ("Hallo Welt", "Hello world"));
        assert_eq!(parse_draft(200, r#"{"source":"","translation":""}"#).unwrap(), Draft::default());
        assert_eq!(parse_draft(500, r#"{"error":"Error: model missing"}"#), Err("Error: model missing".into()));
        assert_eq!(parse_draft(503, "<html>"), Err("The engine said 503.".into()));
        assert!(parse_draft(200, "nope").is_err());
        // The engine's 409 is the speech model, said in the one sentence the Live page keys on.
        assert_eq!(parse_draft(409, r#"{"error":"model x is not downloaded","code":"model-not-downloaded","id":"x"}"#), Err(crate::capture::SPEECH_MISSING.into()));
        assert_eq!(parse_draft(503, r#"{"code":"busy","error":"x"}"#), Err(crate::capture::ENGINE_BUSY.into()));
        assert_eq!(parse_draft(409, r#"{"error":"busy"}"#), Err("busy".into()), "another 409 is not a missing model");
        // translateState rides along; an unknown word or none is no news.
        use crate::capture::TranslateState as S;
        let t = |b: &str| parse_draft(200, b).unwrap().translate;
        assert_eq!(t(r#"{"source":"a","translation":"","translateState":"missing"}"#), Some(S::Missing));
        assert_eq!(t(r#"{"source":"a","translation":"b","translateState":"ready"}"#), Some(S::Ready));
        assert_eq!((t(r#"{"source":"a","translateState":"x"}"#), t(r#"{"source":"a"}"#)), (None, None));
        // asr_via says where the line was heard; an older engine says nothing: this computer.
        let cloud = |b: &str| parse_draft(200, b).unwrap().cloud();
        assert!(cloud(r#"{"source":"a","asr_via":"groq"}"#));
        assert!(!cloud(r#"{"source":"a","asr_via":"local"}"#) && !cloud(r#"{"source":"a"}"#));
        assert_eq!(parse_draft(500, &format!(r#"{{"error":"{}"}}"#, "x".repeat(400))).unwrap_err().len(), 160);
    }

    #[test]
    fn our_own_capture_puts_the_line_in_the_pill_whatever_the_surface() {
        let mut v = View::default();
        let snap = Snapshot { live: Some(Live { seq: 1, source: "Halo".into(), at: Some(1000), ..Default::default() }), surface: Surface::Overlay, ..Default::default() };
        v.apply(Ok((snap, 5)));
        assert!(v.pill_line(2000).is_none(), "the extension's overlay-only pref hides it");
        v.capturing = true;
        assert!(v.pill_line(2000).is_some());
        // Unfollow still lets the island go, and an offline helper shows nothing.
        v.set_following(false);
        assert!(v.pill_line(2000).is_none());
        v.set_following(true);
        v.apply(Err("down".into()));
        assert!(v.pill_line(2000).is_none());
    }

    #[test]
    fn pill_shows_the_line_only_when_the_surface_is_island_or_both() {
        assert_eq!(parse_surface(r#"{"prefs":{"captionSurface":"island"}}"#), Surface::Island);
        assert_eq!(parse_surface(r#"{"prefs":{"captionSurface":"both"}}"#), Surface::Both);
        for body in [r#"{"prefs":{"captionSurface":"overlay"}}"#, r#"{"prefs":{"theme":"auto"}}"#, r#"{"prefs":{"captionSurface":"x"}}"#, "nope"] {
            assert_eq!(parse_surface(body), Surface::Overlay, "{body}");
        }
        let line = Live { seq: 1, source: "Halo".into(), at: Some(1000), ..Default::default() };
        let pill = |surface| {
            let mut v = View::default();
            v.apply(Ok((Snapshot { live: Some(line.clone()), surface, ..Default::default() }, 5)));
            v.pill_line(2000).is_some()
        };
        assert!(!pill(Surface::Overlay) && pill(Surface::Island) && pill(Surface::Both));
        let mut v = View::default();
        let heard = |t: &str| Snapshot { live: Some(Live { seq: 1, source: "Halo".into(), translation: t.into(), at: Some(1000), ..Default::default() }), surface: Surface::Both, ..Default::default() };
        v.apply(Ok((heard("Hello"), 5)));
        assert_eq!(v.pill_text(2000), Some(("Halo", "Hello")));
        v.apply(Ok((heard(""), 5)));
        assert_eq!(v.pill_text(2000), Some(("Halo", "")), "no translation: the second line is empty");
        assert_eq!(v.pill_text(20_000), None, "an old line is not now");
    }

    #[test]
    fn recent_cards_follow_the_engine_lines() {
        let mut v = View::default();
        let snap = |seq: u64, s: &str| Snapshot {
            live: Some(Live { seq, source: s.into(), translation: format!("T{s}"), at: Some(now_ms()), ..Live::default() }),
            ..Snapshot::default()
        };
        for (i, s) in ["a", "b", "c", "d"].iter().enumerate() {
            v.apply(Ok((snap(i as u64 + 1, s), 5)));
        }
        // The same seq again (every poll) adds nothing.
        v.apply(Ok((snap(4, "d"), 5)));
        // "d" is the caption and "c" the dim previous line: the cards are the lines before those.
        let c = v.cards(now_ms(), 2);
        assert_eq!(c.iter().map(|c| c.source.as_str()).collect::<Vec<_>>(), ["a", "b"]);
        assert_eq!(c[1].translation, "Tb");
        // A held page shows no cards; a new session (seq 0) forgets the old lines.
        v.held = Some(Captions::default());
        assert!(v.cards(now_ms(), 2).is_empty());
        v.held = None;
        v.apply(Ok((snap(0, ""), 5)));
        assert!(v.earlier.is_empty());
    }

    #[test]
    fn live_line_parses_idle_and_ages_out() {
        let idle = parse_live(r#"{"seq":0,"source":"","translation":"","ms":null,"audio_s":null,"rtf":null,"at":null}"#).unwrap();
        assert_eq!(idle, Live::default());
        assert!(!idle.fresh(1_000));
        let l = parse_live(r#"{"seq":3,"source":" Halo dunia ","translation":"Hello world","ms":420,"audio_s":2.0,"rtf":0.21,"at":100000}"#).unwrap();
        assert_eq!((l.seq, l.source.as_str(), l.rtf, l.ms), (3, "Halo dunia", Some(0.21), Some(420)));
        assert!(l.fresh(100_000 + LIVE_FRESH_MS) && !l.fresh(100_000 + LIVE_FRESH_MS + 1));
        assert!(parse_live("{}").is_none() && parse_live("nope").is_none());
        let mut v = View::default();
        v.apply(Ok((Snapshot { live: Some(l), ..Default::default() }, 5)));
        assert!(v.live_line(100_500).is_some() && v.live_line(200_000).is_none());
        v.apply(Err("down".into()));
        assert!(v.live_line(100_500).is_none(), "an offline helper shows no line");

        // On the Live page: no note, a fresh line = something to follow; stopped = nothing.
        let mut v = View::default();
        v.apply(Ok((Snapshot { live: Some(Live { seq: 1, source: "Halo".into(), translation: "Hi".into(), at: Some(1000), ..Default::default() }), ..Default::default() }, 5)));
        assert_eq!(v.live_state_at(2000), PageState::Normal);
        assert_eq!((v.captions_at(2000).current.as_str(), v.captions_at(2000).translation.as_str()), ("Halo", "Hi"));
        assert_eq!(v.live_state_at(20_000), PageState::Empty, "an old line is not now");
        v.set_following(false);
        assert_eq!(v.live_state_at(2000), PageState::Empty);
        // Lines arrive one by one: the one before becomes the previous line, and Pause holds the pair.
        let mut v = View::default();
        let at = |seq: u64, s: &str| Snapshot { live: Some(Live { seq, source: s.into(), at: Some(1000), ..Default::default() }), ..Default::default() };
        v.apply(Ok((at(1, "Satu."), 5)));
        v.apply(Ok((at(2, "Dua."), 5)));
        assert_eq!((v.captions_at(2000).previous.as_str(), v.captions_at(2000).current.as_str()), ("Satu.", "Dua."));
        v.toggle_pause_at(2000);
        assert!(v.paused());
        v.apply(Ok((at(3, "Tiga."), 5)));
        assert_eq!(v.captions_at(2000).current, "Dua.", "paused holds the engine line");
        assert_eq!(v.live_state_at(60_000), PageState::Normal, "a held page stays a page");
        v.toggle_pause_at(2000);
        assert_eq!((v.captions_at(2000).previous.as_str(), v.captions_at(2000).current.as_str()), ("Dua.", "Tiga."));
        // A line older than LIVE_FRESH_MS is not the page's source: the saved note's lines are.
        assert!(v.followed_line(2000).is_some() && v.followed_line(60_000).is_none());
    }

    #[test]
    fn health_needs_ok_true() {
        let h = parse_health(r#"{"ok":true,"engine":"faster-whisper","model":"large-v3","device":"cuda","compute":"float16","translate":true,"platform":"windows"}"#).unwrap();
        assert_eq!((h.engine.as_str(), h.device.as_str(), h.translate), ("faster-whisper", "cuda", true));
        assert!(parse_health(r#"{"ok":false}"#).is_none());
        assert!(parse_health("<html>").is_none());
    }

    #[test]
    fn notes_parse_items_transcript_and_meeting() {
        let n = notes();
        assert_eq!(n.len(), 2);
        let a = &n[0];
        assert_eq!((a.id.as_str(), a.items.len(), a.transcript.len()), ("MOM-1", 5, 2));
        assert_eq!(a.attendees, ["Lars Nilsen", "Mei Lin"]);
        assert_eq!((a.agenda_total, a.agenda_covered, a.issued), (5, 2, false));
        assert!(n[1].issued);
        assert_eq!(a.waiting(), 2);
        // Bad bodies are not notes.
        assert!(parse_notes("{}").is_none());
        assert!(parse_notes("nope").is_none());
        // An item without text, and a note without id, are dropped.
        let v = parse_notes(r#"{"notes":[{"title":"x"},{"id":"a","items":[{"ref":"x"}]}]}"#).unwrap();
        assert_eq!((v.len(), v[0].items.len()), (1, 0));
    }

    #[test]
    fn before_the_first_answer_no_page_claims_to_be_empty() {
        // The island starts the engine itself: until /notes answers, say so (the offline page) instead of "No decisions yet".
        let n = notes();
        let c = Link::Connecting;
        assert_eq!(meeting_state(&c, &n), PageState::Error);
        assert_eq!(inbox_state(&c, &n), PageState::Error);
        assert_eq!(live_state(&c, &n, true), PageState::Error);
        assert_eq!(timer_state(&c, &n), PageState::Error);
        assert_eq!(talk_state(&c, &n), PageState::Error);
    }

    #[test]
    fn meeting_states() {
        let n = notes();
        assert_eq!(meeting_state(&Link::Online, &n), PageState::Needs);
        assert_eq!(meeting_state(&Link::Offline("x".into()), &n), PageState::Error);
        assert_eq!(meeting_state(&Link::Online, &[]), PageState::Empty);
        assert_eq!(meeting_state(&Link::Online, &n[1..]), PageState::Locked);
        let mut done = n[0].clone();
        for i in &mut done.items {
            i.review = Review::Accepted;
        }
        assert_eq!(meeting_state(&Link::Online, &[done]), PageState::Normal);
    }

    #[test]
    fn inbox_lists_open_items_and_reports_locked() {
        let n = notes();
        let rows = inbox(&n);
        let refs: Vec<&str> = rows.iter().map(|r| r.item.rf.as_str()).collect();
        assert_eq!(refs, ["Q-1", "A-1", "R-1"]);
        assert_eq!(inbox_locked(&n), 1);
        assert_eq!(inbox_state(&Link::Online, &n), PageState::Normal);
        assert_eq!(inbox_state(&Link::Online, &n[1..]), PageState::Locked);
        assert_eq!(inbox_state(&Link::Online, &[]), PageState::Empty);
        assert_eq!(inbox_state(&Link::Offline("x".into()), &n), PageState::Error);
    }

    #[test]
    fn captions_follow_the_tail_or_a_frozen_line() {
        let n = notes();
        let c = captions(&n[0], None);
        assert_eq!((c.previous.as_str(), c.current.as_str(), c.translation.as_str()), ("Satu.", "Dua.", "Two."));
        let f = captions(&n[0], Some(0));
        assert_eq!((f.previous.as_str(), f.current.as_str()), ("", "Satu."));
        assert_eq!(captions(&n[0], Some(99)).current, "Dua.");
        assert_eq!(captions(&n[1], None), Captions::default());
    }

    #[test]
    fn live_states() {
        let n = notes();
        assert_eq!(live_state(&Link::Online, &n, true), PageState::Needs);
        assert_eq!(live_state(&Link::Online, &n, false), PageState::Empty);
        assert_eq!(live_state(&Link::Online, &[], true), PageState::Empty);
        assert_eq!(live_state(&Link::Offline("x".into()), &n, true), PageState::Error);
        let mut issued = n[0].clone();
        issued.issued = true;
        assert_eq!(live_state(&Link::Online, &[issued], true), PageState::Locked);
    }

    #[test]
    fn decisions_edit_the_document_and_keep_unknown_keys() {
        let mut n = notes().remove(0);
        n.raw["futureKey"] = json!(42);
        n.raw["items"][0]["futureItemKey"] = json!("x");
        let post = |d, rf| -> Value { serde_json::from_str(&decide(&n, rf, d).unwrap()).unwrap() };
        let v = post(Decision::Accept, "D-1");
        assert_eq!(v["note"]["items"][0]["review"], "accepted");
        assert_eq!(v["note"]["futureKey"], 42);
        assert_eq!(v["note"]["items"][0]["futureItemKey"], "x");
        assert_eq!(v["note"]["items"][1]["review"], "ai", "other items stay");
        let v = post(Decision::Answered, "Q-1");
        assert_eq!((v["note"]["items"][1]["status"].as_str(), v["note"]["items"][1]["review"].as_str()), (Some("closed"), Some("accepted")));
        let v = post(Decision::Carry, "A-1");
        assert_eq!(v["note"]["items"][2]["status"], "carried");
        assert_eq!(v["note"]["actions"][0]["status"], "open", "v1 list: carried is not closed");
        let v = post(Decision::Assign, "D-1");
        assert_eq!(v["note"]["items"][0]["owner"], "Lars Nilsen");
        // Assign again from Mei Lin wraps to the first attendee.
        let v = post(Decision::Assign, "A-1");
        assert_eq!(v["note"]["items"][2]["owner"], "Lars Nilsen");
        assert_eq!(v["note"]["actions"][0]["owner"], "Lars Nilsen");
    }

    #[test]
    fn closing_an_action_closes_its_v1_entry() {
        let mut n = notes().remove(0);
        n.items[2].status = Status::Open;
        let body = decide(&n, "A-1", Decision::Answered).unwrap();
        let v: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(v["note"]["actions"][0]["status"], "closed");
    }

    #[test]
    fn decide_refuses_issued_missing_and_nobody_to_assign() {
        let n = notes();
        assert!(decide(&n[1], "A-9", Decision::Accept).is_none(), "issued meetings are read-only");
        assert!(decide(&n[0], "NOPE", Decision::Accept).is_none());
        let mut alone = n[0].clone();
        alone.attendees.clear();
        assert!(decide(&alone, "D-1", Decision::Assign).is_none());
    }

    #[test]
    fn talk_share_counts_owners() {
        let n = notes();
        let t = talk_share(&n[0]);
        assert_eq!(t, vec![("Mei Lin".to_string(), 1.0)]);
        assert!(talk_share(&n[1]).is_empty());
    }

    #[test]
    fn port_and_response_parsing() {
        assert_eq!(port_from_env(None), DEFAULT_PORT);
        assert_eq!(port_from_env(Some(" 4100 ")), 4100);
        assert_eq!(port_from_env(Some("0")), DEFAULT_PORT);
        assert_eq!(port_from_env(Some("abc")), DEFAULT_PORT);
        let (c, b) = parse_response(b"HTTP/1.0 200 OK\r\nContent-Length: 2\r\n\r\n{}").unwrap();
        assert_eq!((c, b.as_str()), (200, "{}"));
        assert!(parse_response(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n").is_err());
        assert!(parse_response(b"garbage").is_err());
    }

    #[test]
    fn a_closed_port_is_an_error_not_a_hang() {
        // Port 1 is never open on a dev machine; the connect is refused at once.
        assert!(fetch(1).is_err());
    }

    #[test]
    fn stopwatch_and_view() {
        let mut w = Stopwatch::default();
        assert_eq!(w.elapsed(10.0), 0.0);
        w.toggle(10.0);
        assert!(w.running());
        assert_eq!(w.elapsed(15.0), 5.0);
        w.toggle(15.0);
        assert_eq!(w.elapsed(99.0), 5.0, "paused keeps its time");
        w.toggle(20.0);
        assert_eq!(w.elapsed(22.0), 7.0);
        w.reset();
        assert!(!w.running() && w.elapsed(30.0) == 0.0);

        let mut v = View::default();
        assert_eq!(v.live_state(), PageState::Error, "no answer yet is not an empty meeting");
        v.apply(Ok((Snapshot { notes: notes(), ..Default::default() }, 12)));
        assert_eq!(v.link, Link::Online);
        assert_eq!(v.live_state(), PageState::Needs);
        assert_eq!(v.captions().current, "Dua.");
        v.toggle_pause();
        assert_eq!(v.frozen, Some(1));
        v.frozen = Some(0);
        assert_eq!(v.captions().current, "Satu.");
        v.toggle_pause();
        assert_eq!(v.frozen, None);
        v.set_following(false);
        assert_eq!(v.live_state(), PageState::Empty);
        v.apply(Err("down".into()));
        assert_eq!(v.live_state(), PageState::Error);
        assert!(!v.snap.notes.is_empty(), "the last notes stay");
        for i in 0..40 {
            v.apply(Ok((Snapshot::default(), i)));
        }
        assert_eq!(v.rtt.len(), RTT_KEPT);
        assert_eq!(*v.rtt.last().unwrap(), 39);
    }

    #[test]
    fn timer_talk_engine_states() {
        let n = notes();
        let off = Link::Offline("x".into());
        assert_eq!(timer_state(&Link::Online, &n), PageState::Normal);
        assert_eq!(timer_state(&Link::Online, &n[1..]), PageState::Locked);
        assert_eq!(timer_state(&Link::Online, &[]), PageState::Empty);
        assert_eq!(timer_state(&off, &n), PageState::Error);
        let mut none = n[0].clone();
        none.agenda_total = 0;
        assert_eq!(timer_state(&Link::Online, &[none]), PageState::Needs, "no agenda to count");

        assert_eq!(unowned(&n[0]), 3, "decision, question, risk have no owner; the info row is not counted");
        assert_eq!(talk_state(&Link::Online, &n), PageState::Needs);
        assert_eq!(talk_state(&Link::Online, &n[1..]), PageState::Empty, "nobody owns anything");
        assert_eq!(talk_state(&off, &n), PageState::Error);
        let mut owned = n[0].clone();
        for i in &mut owned.items {
            i.owner = Some("Mei Lin".into());
        }
        assert_eq!(talk_state(&Link::Online, &[owned.clone()]), PageState::Normal);
        owned.issued = true;
        assert_eq!(talk_state(&Link::Online, &[owned]), PageState::Locked);

        let mut h = Health { translate: true, ..Default::default() };
        assert_eq!(engine_state(&Link::Online, &h), PageState::Normal);
        h.translate = false;
        assert_eq!(engine_state(&Link::Online, &h), PageState::Needs);
        assert_eq!(engine_state(&Link::Connecting, &h), PageState::Empty);
        assert_eq!(engine_state(&off, &h), PageState::Error);
    }

    #[test]
    fn clock_formats() {
        assert_eq!((clock(0.0).as_str(), clock(65.4).as_str(), clock(3725.0).as_str(), clock(-3.0).as_str()), ("0:00", "1:05", "1:02:05", "0:00"));
    }

    #[test]
    fn a_failed_calendar_ask_keeps_the_last_calendar() {
        let mut v = View::default();
        assert!(v.calendar.is_none());
        v.apply_calendar(Ok(crate::calendar::Calendar::default()));
        assert!(v.calendar.is_some() && v.calendar_err.is_none());
        v.apply_calendar(Err("down".into()));
        assert!(v.calendar.is_some(), "stale, not blank");
        assert_eq!(v.calendar_err.as_deref(), Some("down"));
        v.apply_calendar(Ok(crate::calendar::Calendar::default()));
        assert!(v.calendar_err.is_none());
    }

    #[test]
    fn the_person_can_step_through_every_meeting_and_a_gone_one_falls_back() {
        let mk = |id: &str| parse_note(&json!({ "id": id, "title": id, "date": "2026-11-10" })).unwrap();
        let mut v = View::default();
        v.snap.notes = vec![mk("c"), mk("b"), mk("a")];
        assert_eq!((v.note().unwrap().id.as_str(), v.position()), ("c", (1, 3)));
        v.select_step(1);
        assert_eq!((v.note().unwrap().id.as_str(), v.position()), ("b", (2, 3)));
        v.select_step(5);
        assert_eq!(v.position(), (3, 3), "stops at the oldest");
        v.select_step(-9);
        assert_eq!(v.position(), (1, 3), "stops at the newest");
        v.select("b");
        v.snap.notes.retain(|n| n.id != "b");
        assert_eq!(v.note().unwrap().id, "c", "a deleted meeting falls back to the newest");
        assert_eq!(note_state(&Link::Online, v.note()), PageState::Empty);
    }

    #[test]
    fn packs_parse_and_meeting_field_steps_with_offline_fallback() {
        let body = r#"{"field":"general","packs":[{"slug":"epci-offshore","name":"EPCI offshore oil and gas","terms":137,"ownerTerms":0},{"slug":"banking","name":"Banking and Islamic finance","terms":90,"ownerTerms":0}]}"#;
        let packs = parse_packs(body);
        assert_eq!(packs.len(), 2);
        assert_eq!(meeting_field_label("general", &packs), "General");
        assert_eq!(meeting_field_label("epci-offshore", &packs), "EPCI offshore oil and gas");
        assert_eq!(step_meeting_field("general", 1, &packs), "epci-offshore");
        assert_eq!(step_meeting_field("epci-offshore", 1, &packs), "banking");
        assert_eq!(step_meeting_field("banking", 1, &packs), "general");
        assert_eq!(step_meeting_field("general", -1, &packs), "banking");
        // Offline (no packs): General + saved value.
        assert_eq!(meeting_field_options("epci-offshore", &[]), vec![("general".into(), "General".into()), ("epci-offshore".into(), "epci-offshore".into())]);
        assert_eq!(meeting_field_label("epci-offshore", &[]), "epci-offshore");
        assert_eq!(step_meeting_field("epci-offshore", 1, &[]), "general");
        assert_eq!(step_meeting_field("general", 1, &[]), "general");
        // Parse draft carries optional language and fixes while keeping older engines working.
        let d = parse_draft(200, r#"{"source":"SIMOPS check","translation":"cek SIMOPS","language":"en","fixes":2}"#).unwrap();
        assert_eq!((d.language.as_str(), d.fixes), ("en", 2));
        let old = parse_draft(200, r#"{"source":"hello","translation":"halo"}"#).unwrap();
        assert_eq!((old.language.as_str(), old.fixes), ("", 0));
    }
}
