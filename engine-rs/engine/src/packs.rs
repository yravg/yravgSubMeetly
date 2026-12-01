//! Built-in industry term packs and per-field owner overlays.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

use serde_json::{json, Value};

use crate::glossary::{parse_csv, to_csv, GlossaryEntry, TERM_MAX};

/// Registered built-in packs: `(slug, display_name, csv_source)`.
/// Keep the literal `packs/<slug>.csv` path in each `include_str!` (checked by JS tests).
pub const PACKS: &[(&str, &str, &str)] = &[
    (
        "epci-offshore",
        "EPCI offshore oil and gas",
        include_str!("../packs/epci-offshore.csv"),
    ),
    (
        "lng-gas",
        "LNG and gas processing",
        include_str!("../packs/lng-gas.csv"),
    ),
    (
        "refining-petrochem",
        "Refining and petrochemicals",
        include_str!("../packs/refining-petrochem.csv"),
    ),
    (
        "mining",
        "Mining and minerals processing",
        include_str!("../packs/mining.csv"),
    ),
    (
        "power-grid",
        "Power generation, transmission and distribution",
        include_str!("../packs/power-grid.csv"),
    ),
    (
        "renewables",
        "Renewable energy and storage",
        include_str!("../packs/renewables.csv"),
    ),
    (
        "construction",
        "Building and civil construction",
        include_str!("../packs/construction.csv"),
    ),
    (
        "maritime-ports",
        "Shipping, shipbuilding and ports",
        include_str!("../packs/maritime-ports.csv"),
    ),
    (
        "logistics",
        "Logistics, freight and supply chain",
        include_str!("../packs/logistics.csv"),
    ),
    (
        "aviation",
        "Aviation, airlines and airports",
        include_str!("../packs/aviation.csv"),
    ),
    (
        "rail-transit",
        "Rail and urban transit",
        include_str!("../packs/rail-transit.csv"),
    ),
    (
        "automotive-ev",
        "Automotive and EV manufacturing",
        include_str!("../packs/automotive-ev.csv"),
    ),
    (
        "semiconductors",
        "Semiconductors and electronics manufacturing",
        include_str!("../packs/semiconductors.csv"),
    ),
    (
        "manufacturing",
        "Factory operations, lean and automation",
        include_str!("../packs/manufacturing.csv"),
    ),
    (
        "plantation-agri",
        "Palm oil, plantations and agriculture",
        include_str!("../packs/plantation-agri.csv"),
    ),
    (
        "food-beverage",
        "Food and beverage processing",
        include_str!("../packs/food-beverage.csv"),
    ),
    (
        "textiles-garments",
        "Textiles, garments and footwear",
        include_str!("../packs/textiles-garments.csv"),
    ),
    (
        "pharma",
        "Pharmaceuticals and life sciences",
        include_str!("../packs/pharma.csv"),
    ),
    (
        "healthcare",
        "Hospitals and clinical care",
        include_str!("../packs/healthcare.csv"),
    ),
    (
        "banking",
        "Banking and Islamic finance",
        include_str!("../packs/banking.csv"),
    ),
    (
        "insurance",
        "Insurance and takaful",
        include_str!("../packs/insurance.csv"),
    ),
    (
        "fintech-payments",
        "Fintech and digital payments",
        include_str!("../packs/fintech-payments.csv"),
    ),
    (
        "telecom",
        "Telecommunications",
        include_str!("../packs/telecom.csv"),
    ),
    (
        "software-it",
        "Software, cloud and IT services",
        include_str!("../packs/software-it.csv"),
    ),
    (
        "cybersecurity",
        "Cybersecurity",
        include_str!("../packs/cybersecurity.csv"),
    ),
    (
        "legal-compliance",
        "Legal, contracts and compliance",
        include_str!("../packs/legal-compliance.csv"),
    ),
    (
        "public-procurement",
        "Government and public procurement",
        include_str!("../packs/public-procurement.csv"),
    ),
    (
        "education",
        "Education and training",
        include_str!("../packs/education.csv"),
    ),
    (
        "real-estate",
        "Real estate and property development",
        include_str!("../packs/real-estate.csv"),
    ),
    (
        "retail-ecommerce",
        "Retail and e-commerce",
        include_str!("../packs/retail-ecommerce.csv"),
    ),
    (
        "tourism-hospitality",
        "Tourism and hospitality",
        include_str!("../packs/tourism-hospitality.csv"),
    ),
];

pub fn is_registered(slug: &str) -> bool {
    PACKS.iter().any(|(s, _, _)| *s == slug)
}

pub fn is_valid_field(field: &str) -> bool {
    field == "general" || is_registered(field)
}

fn builtin_csv(slug: &str) -> Option<&'static str> {
    PACKS
        .iter()
        .find(|(s, _, _)| *s == slug)
        .map(|(_, _, csv)| *csv)
}

#[derive(Clone)]
struct CachedPack {
    overlay_mtime: Option<SystemTime>,
    entries: Vec<GlossaryEntry>,
    owner_terms: usize,
}

pub struct PackStore {
    state_dir: PathBuf,
    cache: Mutex<HashMap<String, CachedPack>>,
}

impl PackStore {
    pub fn new(state_dir: PathBuf) -> Self {
        Self {
            state_dir,
            cache: Mutex::new(HashMap::new()),
        }
    }

    pub fn overlay_path(&self, slug: &str) -> PathBuf {
        self.state_dir.join("packs").join(format!("{slug}.csv"))
    }

    fn load_cached(&self, slug: &str) -> Option<CachedPack> {
        let builtin = builtin_csv(slug)?;
        let overlay = self.overlay_path(slug);
        let mtime = fs::metadata(&overlay).ok().and_then(|m| m.modified().ok());
        {
            let guard = self.cache.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(hit) = guard.get(slug) {
                if hit.overlay_mtime == mtime {
                    return Some(hit.clone());
                }
            }
        }
        let merged = merge_pack(builtin, &overlay);
        let cached = CachedPack {
            overlay_mtime: mtime,
            entries: merged.0,
            owner_terms: merged.1,
        };
        let mut guard = self.cache.lock().unwrap_or_else(|e| e.into_inner());
        guard.insert(slug.to_string(), cached.clone());
        Some(cached)
    }

    /// Merged entries (built-in + owner overlay) for a registered pack, or `None` for unknown/"general".
    pub fn entries(&self, slug: &str) -> Option<Vec<GlossaryEntry>> {
        self.load_cached(slug).map(|c| c.entries)
    }

    /// Metadata list for `GET /packs`.
    pub fn list(&self) -> Vec<Value> {
        PACKS
            .iter()
            .map(|(slug, name, _)| {
                let (terms, owner_terms) = self
                    .load_cached(slug)
                    .map(|c| (c.entries.len(), c.owner_terms))
                    .unwrap_or((0, 0));
                json!({
                    "slug": slug,
                    "name": name,
                    "terms": terms,
                    "ownerTerms": owner_terms,
                })
            })
            .collect()
    }

    /// Validate and append/merge a heard-as spelling into `<state_dir>/packs/<field>.csv`.
    /// Writes to a temporary file and renames atomically so the existing overlay is never lost.
    pub fn add_heard(&self, field: &str, term: &str, heard: &str) -> Result<usize, String> {
        let Some(builtin) = builtin_csv(field) else {
            return Err(format!("unknown field: {field}"));
        };
        let term = term.trim();
        let heard = heard.trim();
        let term_len = term.chars().count();
        if term_len == 0 || term_len > TERM_MAX {
            return Err(format!("term must be 1 to {TERM_MAX} characters"));
        }
        let heard_len = heard.chars().count();
        if heard_len == 0 || heard_len > TERM_MAX {
            return Err(format!("heard must be 1 to {TERM_MAX} characters"));
        }
        let term_key = term.to_lowercase();
        let heard_key = heard.to_lowercase();
        if heard_key == term_key {
            return Err("heard-as must not equal the term".to_string());
        }

        // Hold the cache lock across read-modify-write so concurrent POSTs serialize cleanly.
        let mut guard = self.cache.lock().unwrap_or_else(|e| e.into_inner());
        let overlay = self.overlay_path(field);
        let (merged, _) = merge_pack(builtin, &overlay);
        for entry in &merged {
            if entry.term.to_lowercase() != term_key
                && entry.heard.iter().any(|h| h.to_lowercase() == heard_key)
            {
                return Err(format!(
                    "heard-as \"{heard}\" already belongs to {}",
                    entry.term
                ));
            }
        }

        let mut owner_entries = read_overlay(&overlay);
        if let Some(existing) = owner_entries
            .iter_mut()
            .find(|e| e.term.to_lowercase() == term_key)
        {
            if !existing.heard.iter().any(|h| h.to_lowercase() == heard_key) {
                existing.heard.push(heard.to_string());
            }
        } else if let Some(base) = parse_csv(builtin)
            .entries
            .into_iter()
            .find(|e| e.term.to_lowercase() == term_key)
        {
            let mut next = base;
            if !next.heard.iter().any(|h| h.to_lowercase() == heard_key) {
                next.heard.push(heard.to_string());
            }
            owner_entries.push(next);
        } else {
            owner_entries.push(GlossaryEntry {
                term: term.to_string(),
                heard: vec![heard.to_string()],
                translation: String::new(),
            });
        }

        let csv = to_csv(&owner_entries);
        write_atomic(&overlay, csv.as_bytes()).map_err(|e| format!("save overlay failed: {e}"))?;
        let owner_count = owner_entries.len();
        guard.remove(field);
        Ok(owner_count)
    }
}

fn read_overlay(path: &Path) -> Vec<GlossaryEntry> {
    match fs::read_to_string(path) {
        Ok(text) => parse_csv(&text).entries,
        Err(_) => Vec::new(),
    }
}

fn merge_pack(builtin_csv: &str, overlay_path: &Path) -> (Vec<GlossaryEntry>, usize) {
    let mut entries = parse_csv(builtin_csv).entries;
    let owner = read_overlay(overlay_path);
    let owner_count = owner.len();
    if owner_count == 0 {
        return (entries, 0);
    }
    let mut by_key: HashMap<String, usize> = entries
        .iter()
        .enumerate()
        .map(|(i, e)| (e.term.to_lowercase(), i))
        .collect();
    for entry in owner {
        let key = entry.term.to_lowercase();
        if let Some(&idx) = by_key.get(&key) {
            entries[idx] = entry;
        } else {
            by_key.insert(key, entries.len());
            entries.push(entry);
        }
    }
    (entries, owner_count)
}

fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension(format!("csv.tmp.{}", std::process::id()));
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_store(label: &str) -> (PathBuf, PackStore) {
        let dir = std::env::temp_dir().join(format!("packs-{label}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let store = PackStore::new(dir.clone());
        (dir, store)
    }

    #[test]
    fn builtin_epci_pack_is_registered_and_lists_counts() {
        let (dir, store) = temp_store("builtin");
        assert!(is_valid_field("general"));
        assert!(is_valid_field("epci-offshore"));
        assert!(!is_valid_field("unknown-pack"));
        let list = store.list();
        assert_eq!(list.len(), 31);
        assert_eq!(list[0]["slug"], "epci-offshore");
        assert_eq!(list[0]["name"], "EPCI offshore oil and gas");
        assert!(list[0]["terms"].as_u64().unwrap() >= 60);
        assert_eq!(list[0]["ownerTerms"], 0);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn owner_overlay_replaces_builtin_and_add_heard_validates() {
        let (dir, store) = temp_store("overlay");
        let base_count = store.entries("epci-offshore").unwrap().len();

        // Validation errors.
        assert!(store.add_heard("nope", "SIMOPS", "sim ops").is_err());
        assert!(store.add_heard("epci-offshore", "SIMOPS", "").is_err());
        assert!(store
            .add_heard("epci-offshore", "SIMOPS", &"a".repeat(81))
            .is_err());
        assert!(store
            .add_heard("epci-offshore", "SIMOPS", "simops")
            .is_err());

        // Add a new heard form to an existing built-in term (preserves built-in heard forms).
        let n = store
            .add_heard("epci-offshore", "SIMOPS", "seem ops")
            .unwrap();
        assert_eq!(n, 1);
        let entries = store.entries("epci-offshore").unwrap();
        assert_eq!(entries.len(), base_count);
        let simops = entries.iter().find(|e| e.term == "SIMOPS").unwrap();
        assert!(simops.heard.iter().any(|h| h == "seem ops"));

        // Reject adding the same heard form to a different term.
        let err = store
            .add_heard("epci-offshore", "PTTEP", "Seem Ops")
            .unwrap_err();
        assert!(err.contains("SIMOPS"), "{err}");

        // Add a brand-new owner term (atomic overwrite of existing overlay file).
        let n = store
            .add_heard("epci-offshore", "Zawtika-1B", "saw tika one b")
            .unwrap();
        assert_eq!(n, 2);
        let entries = store.entries("epci-offshore").unwrap();
        assert_eq!(entries.len(), base_count + 1);
        assert_eq!(store.list()[0]["ownerTerms"], 2);
        let _ = fs::remove_dir_all(&dir);
    }
}
