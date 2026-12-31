//! Odczyt jednego pakietu: `manifest.json`, `layout.json`, miniatury, warianty samolotów,
//! lotniska z plików BGL i kategoria. Wynik jest zapisywany w pamięci podręcznej skanu,
//! więc kolejne skany czytają z dysku tylko pakiety, które się zmieniły.

use crate::{airports, bgl};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AirportRef {
    /// Stable internal key (`icao:<code>` or `custom:<position>:<name>`).
    pub id: String,
    pub icao: String,
    pub name: String,
    pub city: String,
    pub country: String,
    pub lat: f64,
    pub lon: f64,
    /// "bgl" – odczytane z pliku scenerii, "name" – odgadnięte z nazwy paczki.
    pub source: String,
    /// Conflicting developer-supplied identifiers, if any; shown to the user.
    pub identifier_conflict: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Dependency {
    pub name: String,
    pub version: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PackageInfo {
    pub has_manifest: bool,
    pub has_layout: bool,
    /// Original `manifest.json` title, kept for metadata/search compatibility.
    pub title: String,
    /// User-facing package label; airport packages may use their BGL name.
    pub display_title: String,
    pub creator: String,
    pub manufacturer: String,
    pub version: String,
    pub content_type: String,
    pub min_game_version: String,
    pub category: String,
    pub size: u64,
    pub files: u64,
    pub thumbs: Vec<String>,
    pub aircraft: Vec<String>,
    pub airports: Vec<AirportRef>,
    pub dependencies: Vec<Dependency>,
    pub has_model: bool,
    pub has_panels: bool,
    /// Pakiet ma model lotu (`flight_model.cfg` / `engines.cfg`) – to samolot, a nie malowanie.
    pub has_flight_model: bool,
    /// Nazwy folderów w `SimObjects/<rodzaj>/` – łączą malowania z samolotami.
    pub sim_objects: Vec<String>,
    /// Samoloty bazowe malowań (`base_container` w aircraft.cfg).
    pub base_aircraft: Vec<String>,
    /// Data modyfikacji folderu (ms od 1970) – „data instalacji” w sortowaniu.
    pub modified: u64,
    pub error: String,
}

/// Znacznik zmian: daty modyfikacji folderu, manifestu i layoutu. Inny znacznik = ponowny odczyt.
pub fn stamp(dir: &Path) -> u64 {
    let m = |p: PathBuf| {
        std::fs::metadata(p)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0)
    };
    let a = m(dir.to_path_buf());
    let b = m(dir.join("manifest.json"));
    let c = m(dir.join("layout.json"));
    a.wrapping_mul(31)
        .wrapping_add(b)
        .wrapping_mul(31)
        .wrapping_add(c)
}

fn modified_ms(dir: &Path) -> u64 {
    std::fs::metadata(dir)
        .and_then(|m| m.created().or_else(|_| m.modified()))
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn read_json(path: &Path) -> Option<serde_json::Value> {
    let bytes = std::fs::read(path).ok()?;
    // Część paczek ma BOM na początku pliku.
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
    serde_json::from_slice(bytes).ok()
}

fn s(v: &serde_json::Value, key: &str) -> String {
    v.get(key)
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .trim()
        .to_string()
}

/// Navigation-data packages contain airport records for the simulator's flight
/// planning database, not installed airport scenery. Do not publish those records
/// as Community airports even though their manifest content type is SCENERY.
fn is_navigation_data_package(manifest: Option<&serde_json::Value>) -> bool {
    manifest
        .map(|m| {
            matches!(
                s(m, "package_order_hint").as_str(),
                "CUSTOM_NAVDATA" | "CUSTOM_NAVDATA_PATCH"
            )
        })
        .unwrap_or(false)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum IdentifierSource {
    ContentHistory,
    Manifest,
    PackagePath,
    SceneryPath,
}

impl IdentifierSource {
    fn label(self) -> &'static str {
        match self {
            Self::ContentHistory => "ContentHistory.json",
            Self::Manifest => "Manifest.json",
            Self::PackagePath => "package folder",
            Self::SceneryPath => "scenery path",
        }
    }
}

#[derive(Debug, Clone)]
struct LocatedAirport {
    airport: bgl::BglAirport,
    file: String,
    identifier_conflict: String,
}

#[derive(Debug, Clone)]
struct IdentifierEvidence {
    code: String,
    source: IdentifierSource,
}

fn normalize_supplied_code(value: &str) -> Option<String> {
    let code = value.trim().to_ascii_uppercase();
    (2..=8)
        .contains(&code.len())
        .then_some(())
        .filter(|_| code.bytes().all(|b| b.is_ascii_alphanumeric()))
        .map(|_| code)
}

fn airport_codes_in_content_history(dir: &Path, files: &[(String, u64)]) -> Vec<String> {
    let mut codes = Vec::new();
    for (path, _) in files.iter().filter(|(p, _)| {
        p.rsplit('/')
            .next()
            .is_some_and(|n| n.eq_ignore_ascii_case("ContentHistory.json"))
    }) {
        let Some(history) = read_json(&dir.join(path)) else {
            continue;
        };
        let Some(items) = history.get("items").and_then(|v| v.as_array()) else {
            continue;
        };
        for item in items {
            if !item
                .get("type")
                .and_then(|v| v.as_str())
                .is_some_and(|t| t.eq_ignore_ascii_case("Airport"))
            {
                continue;
            }
            let Some(code) = item
                .get("content")
                .and_then(|v| v.as_str())
                .and_then(normalize_supplied_code)
            else {
                continue;
            };
            if !codes.contains(&code) {
                codes.push(code);
            }
        }
    }
    codes
}

#[derive(Debug, Clone)]
struct AirportHistoryName {
    code: String,
    name: String,
}

fn airport_names_in_content_history(
    dir: &Path,
    files: &[(String, u64)],
) -> Vec<AirportHistoryName> {
    const NAME_KEYS: &[&str] = &[
        "name",
        "display_name",
        "displayName",
        "airport_name",
        "airportName",
        "title",
    ];
    let mut names = Vec::new();
    for (path, _) in files.iter().filter(|(p, _)| {
        p.rsplit('/')
            .next()
            .is_some_and(|n| n.eq_ignore_ascii_case("ContentHistory.json"))
    }) {
        let Some(history) = read_json(&dir.join(path)) else {
            continue;
        };
        let Some(items) = history.get("items").and_then(|v| v.as_array()) else {
            continue;
        };
        for item in items {
            if !item
                .get("type")
                .and_then(|v| v.as_str())
                .is_some_and(|t| t.eq_ignore_ascii_case("Airport"))
            {
                continue;
            }
            let Some(code) = item
                .get("content")
                .and_then(|v| v.as_str())
                .and_then(normalize_supplied_code)
            else {
                continue;
            };
            let Some(name) = item.as_object().and_then(|fields| {
                fields
                    .iter()
                    .find(|(key, _)| {
                        NAME_KEYS
                            .iter()
                            .any(|known| key.eq_ignore_ascii_case(known))
                    })
                    .and_then(|(_, value)| value.as_str())
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
            }) else {
                continue;
            };
            names.push(AirportHistoryName {
                code,
                name: name.to_string(),
            });
        }
    }
    names
}

fn name_tokens(name: &str) -> Vec<String> {
    name.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|token| !token.is_empty())
        .map(str::to_ascii_lowercase)
        .collect()
}

fn meaningful_airport_name(name: &str, code: &str) -> bool {
    const PLACEHOLDERS: &[&str] = &[
        "airport",
        "airfield",
        "airstrip",
        "heliport",
        "helipad",
        "unknown",
        "unnamed",
        "custom",
        "none",
        "null",
        "na",
        "simple",
        "scenery",
        "package",
        "identifier",
        "generic",
        "default",
        "addon",
    ];
    let tokens = name_tokens(name);
    if tokens.is_empty() {
        return false;
    }
    let code = code.to_ascii_lowercase();
    tokens.iter().any(|token| {
        if token == &code || PLACEHOLDERS.contains(&token.as_str()) {
            return false;
        }
        !["airport", "airfield", "airstrip", "heliport", "helipad"]
            .iter()
            .any(|prefix| {
                token
                    .strip_prefix(prefix)
                    .is_some_and(|suffix| suffix.chars().all(|c| c.is_ascii_digit()))
            })
    })
}

fn title_case_slug(words: impl IntoIterator<Item = String>) -> Option<String> {
    let words: Vec<String> = words.into_iter().filter(|word| !word.is_empty()).collect();
    if words.is_empty() {
        return None;
    }
    Some(
        words
            .into_iter()
            .map(|word| {
                let mut chars = word.chars();
                match chars.next() {
                    Some(first) => {
                        first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase()
                    }
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" "),
    )
}

fn folder_airport_name(folder: &str, code: &str) -> Option<String> {
    let mut tokens: Vec<String> = folder
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|token| !token.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    if let Some(prefix) = tokens.iter().position(|token| {
        matches!(
            token.as_str(),
            "airport" | "airfield" | "airstrip" | "heliport" | "helipad"
        )
    }) {
        tokens.drain(..=prefix);
    }
    if !code.is_empty() {
        tokens.retain(|token| !token.eq_ignore_ascii_case(code));
    }
    let name = title_case_slug(tokens)?;
    meaningful_airport_name(&name, code).then_some(name)
}

fn scenery_folder_for_bgl(file: &str) -> Option<&str> {
    let parts: Vec<_> = file.split('/').collect();
    for (index, part) in parts.iter().enumerate() {
        if part.eq_ignore_ascii_case("scenery") {
            if let Some(folder) = parts
                .get(index + 1)
                .filter(|next| !next.eq_ignore_ascii_case("scenery"))
            {
                let lower = folder.to_ascii_lowercase();
                if [
                    "airport-",
                    "airfield-",
                    "airstrip-",
                    "heliport-",
                    "helipad-",
                ]
                .iter()
                .any(|prefix| lower.starts_with(prefix))
                {
                    return Some(folder);
                }
            }
        }
    }
    None
}

fn content_info_folder_for_airport(files: &[(String, u64)], code: &str) -> Option<String> {
    let mut folders = Vec::new();
    for (path, _) in files {
        let parts: Vec<_> = path.split('/').collect();
        let Some(folder) = parts.get(1).filter(|_| {
            parts
                .first()
                .is_some_and(|root| root.eq_ignore_ascii_case("ContentInfo"))
        }) else {
            continue;
        };
        if !folders
            .iter()
            .any(|existing: &String| existing.eq_ignore_ascii_case(folder))
        {
            folders.push((*folder).to_string());
        }
    }
    let matching: Vec<_> = folders
        .iter()
        .filter(|folder| path_has_code(folder, code))
        .collect();
    if matching.len() == 1 {
        return Some(matching[0].to_string());
    }
    (folders.len() == 1).then(|| folders[0].clone())
}

fn history_name_for_airport(code: &str, records: &[AirportHistoryName]) -> Option<String> {
    let mut matches: Vec<String> = records
        .iter()
        .filter(|record| record.code.eq_ignore_ascii_case(code))
        .map(|record| record.name.clone())
        .collect();
    matches.sort_by_key(|name| name.to_ascii_lowercase());
    matches.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    (matches.len() == 1).then(|| matches.remove(0))
}

#[allow(clippy::too_many_arguments)]
fn airport_display_name(
    bgl_name: &str,
    code: &str,
    bgl_file: &str,
    records: &[AirportHistoryName],
    files: &[(String, u64)],
    package_name: &str,
    database_name: Option<&str>,
    manifest_title: &str,
) -> String {
    if meaningful_airport_name(bgl_name, code) {
        return bgl_name.trim().to_string();
    }
    if let Some(name) =
        history_name_for_airport(code, records).filter(|name| meaningful_airport_name(name, code))
    {
        return name.trim().to_string();
    }
    if let Some(name) = database_name.filter(|name| meaningful_airport_name(name, code)) {
        return name.trim().to_string();
    }
    if meaningful_airport_name(manifest_title, code) {
        return manifest_title.trim().to_string();
    }
    if let Some(name) =
        scenery_folder_for_bgl(bgl_file).and_then(|folder| folder_airport_name(folder, code))
    {
        return name;
    }
    if let Some(name) = content_info_folder_for_airport(files, code)
        .and_then(|folder| folder_airport_name(&folder, code))
    {
        return name;
    }
    if let Some(name) = folder_airport_name(package_name, code) {
        return name;
    }
    String::new()
}

fn normalized_title(value: &str) -> String {
    value
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn is_generic_package_title(title: &str, folder: &str, airports: &[AirportRef]) -> bool {
    let title = title.trim();
    if title.is_empty() || is_junk_title(title) {
        return true;
    }
    let normalized = normalized_title(title);
    if [
        "simplescenery",
        "scenery",
        "airportscenery",
        "customscenery",
        "packageidentifier",
    ]
    .contains(&normalized.as_str())
        || normalized == normalized_title(folder)
    {
        return true;
    }
    airports.iter().any(|airport| {
        let code = normalized_title(&airport.icao);
        if code.is_empty() {
            return false;
        }
        if normalized.starts_with(&code) {
            let suffix = &normalized[code.len()..];
            return suffix.is_empty()
                || suffix.starts_with("airport")
                    && suffix[7..].chars().all(|c| c.is_ascii_digit());
        }
        // Some manifests abbreviate an airport identifier in the title (e.g. `myv`
        // for KMYV). Treat this as a generic title only; never use it to assign a code.
        normalized.len() <= 3 && code.len() > normalized.len() && code.ends_with(&normalized)
    })
}

fn product_group_title(folder: &str) -> Option<&'static str> {
    let tokens: Vec<String> = folder
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|token| !token.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    (tokens.iter().any(|token| token == "orbx")
        && tokens.iter().any(|token| token == "png")
        && tokens.iter().any(|token| token == "highlands"))
    .then_some("ORBX – PNG Highlands")
}

fn resolve_package_display_title(
    folder: &str,
    manifest_title: &str,
    airports: &[AirportRef],
) -> String {
    if let Some(group) = product_group_title(folder) {
        return group.to_string();
    }
    if !is_generic_package_title(manifest_title, folder, airports) {
        return manifest_title.trim().to_string();
    }
    if airports.len() == 1 {
        let airport = &airports[0];
        match (airport.icao.trim(), airport.name.trim()) {
            (code, name) if !code.is_empty() && !name.is_empty() => format!("{code} · {name}"),
            (code, _) if !code.is_empty() => code.to_string(),
            (_, name) if !name.is_empty() => name.to_string(),
            _ => pretty_name(folder),
        }
    } else {
        pretty_name(folder)
    }
}

fn collect_manifest_codes(value: &serde_json::Value, codes: &mut Vec<String>) {
    const CODE_KEYS: &[&str] = &[
        "icao",
        "icao_code",
        "airport_code",
        "airport_identifier",
        "airport_ident",
        "airport_id",
        "ident",
    ];
    match value {
        serde_json::Value::Object(map) => {
            for (key, value) in map {
                if CODE_KEYS
                    .iter()
                    .any(|known| key.eq_ignore_ascii_case(known))
                {
                    if let Some(code) = value.as_str().and_then(normalize_supplied_code) {
                        if !codes.contains(&code) {
                            codes.push(code);
                        }
                    }
                }
                collect_manifest_codes(value, codes);
            }
        }
        serde_json::Value::Array(values) => {
            for value in values {
                collect_manifest_codes(value, codes);
            }
        }
        _ => {}
    }
}

fn manifest_airport_codes(manifest: Option<&serde_json::Value>) -> Vec<String> {
    let mut codes = Vec::new();
    if let Some(manifest) = manifest {
        collect_manifest_codes(manifest, &mut codes);
        // A title may explicitly start with a code (for example "42BC Bush Plane
        // Campout"). Accept it only when it is independently recognized by the
        // airport database or corroborated by a BGL identifier/path below.
        let title = s(manifest, "title");
        if let Some(first) = title
            .split_whitespace()
            .next()
            .and_then(normalize_supplied_code)
        {
            if (airports::get(&first).is_some() || first.bytes().any(|b| b.is_ascii_digit()))
                && !codes.contains(&first)
            {
                codes.push(first);
            }
        }
    }
    codes
}

fn path_tokens(path: &str) -> Vec<String> {
    path.split(|c: char| !c.is_ascii_alphanumeric())
        .filter_map(normalize_supplied_code)
        .collect()
}

fn path_has_code(path: &str, code: &str) -> bool {
    path_tokens(path).iter().any(|token| token == code)
}

fn add_evidence(
    evidence: &mut [Vec<IdentifierEvidence>],
    index: usize,
    code: &str,
    source: IdentifierSource,
) {
    if !evidence[index]
        .iter()
        .any(|e| e.code == code && e.source == source)
    {
        evidence[index].push(IdentifierEvidence {
            code: code.to_string(),
            source,
        });
    }
}

fn match_metadata_codes(
    records: &[LocatedAirport],
    evidence: &mut [Vec<IdentifierEvidence>],
    codes: &[String],
    source: IdentifierSource,
) {
    let mut unmatched_codes = Vec::new();
    for code in codes {
        let mut matched = false;
        for (i, record) in records.iter().enumerate() {
            if record.airport.icao.eq_ignore_ascii_case(code) {
                add_evidence(evidence, i, code, source);
                matched = true;
            }
        }
        if matched {
            continue;
        }
        let path_matches: Vec<usize> = records
            .iter()
            .enumerate()
            .filter(|(_, record)| path_has_code(&record.file, code))
            .map(|(i, _)| i)
            .collect();
        let path_match = if path_matches.len() == 1 {
            Some(path_matches[0])
        } else if path_matches.len() > 1 {
            let missing_identifiers: Vec<_> = path_matches
                .iter()
                .copied()
                .filter(|i| records[*i].airport.icao.is_empty())
                .collect();
            if missing_identifiers.len() == 1 {
                Some(missing_identifiers[0])
            } else {
                None
            }
        } else {
            None
        };
        if let Some(index) = path_match {
            add_evidence(evidence, index, code, source);
        } else {
            unmatched_codes.push(code.clone());
        }
    }

    // Package metadata can list several airports without coordinates. Only use
    // positional matching when one code and one unclaimed BGL record remain.
    unmatched_codes.sort();
    unmatched_codes.dedup();
    let unclaimed: Vec<usize> = records
        .iter()
        .enumerate()
        .filter(|(i, _)| !evidence[*i].iter().any(|e| e.source == source))
        .map(|(i, _)| i)
        .collect();
    if unmatched_codes.len() == 1 && unclaimed.len() == 1 {
        add_evidence(evidence, unclaimed[0], &unmatched_codes[0], source);
    }
}

fn path_evidence(
    package_name: &str,
    records: &[LocatedAirport],
    evidence: &mut [Vec<IdentifierEvidence>],
) {
    let package_tokens = path_tokens(package_name);
    for (i, record) in records.iter().enumerate() {
        if !record.airport.icao.is_empty() {
            continue;
        }
        let unmatched_in_file = records
            .iter()
            .filter(|other| {
                other.file.eq_ignore_ascii_case(&record.file) && other.airport.icao.is_empty()
            })
            .count();
        if unmatched_in_file != 1 {
            continue;
        }
        let file_tokens = path_tokens(&record.file);
        for code in &package_tokens {
            // Require the developer's code token in both the package directory
            // and this airport BGL path; names alone are not treated as codes.
            if file_tokens.contains(code)
                && (code.bytes().any(|b| b.is_ascii_digit()) || airports::get(code).is_some())
            {
                add_evidence(evidence, i, code, IdentifierSource::PackagePath);
            }
        }
        let mut repeated = Vec::new();
        for code in &file_tokens {
            if file_tokens.iter().filter(|other| *other == code).count() > 1
                && (code.bytes().any(|b| b.is_ascii_digit()) || airports::get(code).is_some())
                && !repeated.contains(code)
            {
                repeated.push(code.clone());
            }
        }
        for code in repeated {
            add_evidence(evidence, i, &code, IdentifierSource::SceneryPath);
        }
    }
}

fn apply_identifier_evidence(records: &mut [LocatedAirport], evidence: &[Vec<IdentifierEvidence>]) {
    for (i, record) in records.iter_mut().enumerate() {
        let evidence = &evidence[i];
        let distinct: Vec<String> = {
            let mut codes: Vec<String> = evidence.iter().map(|e| e.code.clone()).collect();
            codes.sort();
            codes.dedup();
            codes
        };
        if !record.airport.icao.is_empty() {
            let conflicts: Vec<_> = evidence
                .iter()
                .filter(|e| e.code != record.airport.icao)
                .map(|e| format!("{}={}", e.source.label(), e.code))
                .collect();
            if conflicts.is_empty() {
                record.identifier_conflict.clear();
            } else {
                record.identifier_conflict =
                    std::iter::once(format!("BGL={}", record.airport.icao))
                        .chain(conflicts)
                        .collect::<Vec<_>>()
                        .join(", ");
            }
            continue;
        }

        let Some(best_source) = evidence.iter().map(|e| e.source).min() else {
            continue;
        };
        let best_codes: Vec<_> = evidence
            .iter()
            .filter(|e| e.source == best_source)
            .map(|e| e.code.as_str())
            .collect();
        let mut best_codes = best_codes;
        best_codes.sort_unstable();
        best_codes.dedup();
        if best_codes.len() == 1 {
            let code = best_codes[0];
            record.airport.icao = code.to_string();
            record.airport.id = format!("icao:{code}");
        }
        if distinct.len() > 1 || best_codes.len() > 1 {
            record.identifier_conflict = evidence
                .iter()
                .map(|e| format!("{}={}", e.source.label(), e.code))
                .collect::<Vec<_>>()
                .join(", ");
        }
    }
}

/// Lista plików pakietu: z `layout.json` (szybko) albo z przejścia po folderze.
fn file_list(dir: &Path) -> (Vec<(String, u64)>, bool) {
    if let Some(layout) = read_json(&dir.join("layout.json")) {
        if let Some(items) = layout.get("content").and_then(|c| c.as_array()) {
            let files = items
                .iter()
                .filter_map(|i| {
                    Some((
                        i.get("path")?.as_str()?.replace('\\', "/"),
                        i.get("size").and_then(|x| x.as_u64()).unwrap_or(0),
                    ))
                })
                .collect();
            return (files, true);
        }
    }
    let files = walkdir::WalkDir::new(dir)
        .max_depth(12)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
        .take(200_000)
        .filter_map(|e| {
            let rel = e
                .path()
                .strip_prefix(dir)
                .ok()?
                .to_string_lossy()
                .replace('\\', "/");
            Some((rel, e.metadata().map(|m| m.len()).unwrap_or(0)))
        })
        .collect();
    (files, false)
}

fn is_image(lower: &str) -> bool {
    lower.ends_with(".jpg")
        || lower.ends_with(".jpeg")
        || lower.ends_with(".png")
        || lower.ends_with(".webp")
}

/// Miniatury: najpierw okładka z ContentInfo, potem miniatury samolotów i malowań, potem zrzuty.
fn thumbnails(dir: &Path, files: &[(String, u64)]) -> Vec<String> {
    let mut scored: Vec<(u8, &str)> = files
        .iter()
        .filter_map(|(p, size)| {
            let lower = p.to_lowercase();
            if !is_image(&lower) || *size == 0 {
                return None;
            }
            let file = lower.rsplit('/').next().unwrap_or("");
            let score = if lower.starts_with("contentinfo/") && file.starts_with("thumbnail") {
                0
            } else if file.starts_with("thumbnail") && !file.contains("small") {
                1
            } else if lower.starts_with("contentinfo/")
                && (file.contains("screenshot") || file.contains("preview"))
            {
                2
            } else if file.starts_with("thumbnail") {
                3
            } else if lower.starts_with("contentinfo/") {
                4
            } else {
                return None;
            };
            Some((score, p.as_str()))
        })
        .collect();
    scored.sort_by_key(|(score, p)| (*score, p.len()));
    scored
        .into_iter()
        .take(24)
        .map(|(_, p)| dir.join(p).to_string_lossy().into_owned())
        .collect()
}

/// Tytuły wariantów z `aircraft.cfg` (sekcje `[FLTSIM.n]`) i samoloty bazowe (`base_container`).
fn aircraft_titles(dir: &Path, files: &[(String, u64)]) -> (Vec<String>, Vec<String>) {
    let mut titles = vec![];
    let mut bases: Vec<String> = vec![];
    for (p, _) in files
        .iter()
        .filter(|(p, _)| p.to_lowercase().ends_with("aircraft.cfg"))
        .take(40)
    {
        let Ok(bytes) = std::fs::read(dir.join(p)) else {
            continue;
        };
        let text = String::from_utf8_lossy(&bytes);
        let mut in_fltsim = false;
        for line in text.lines() {
            let line = line.split(';').next().unwrap_or("").trim();
            if line.starts_with('[') {
                in_fltsim = line.to_lowercase().starts_with("[fltsim.");
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                if k.trim().eq_ignore_ascii_case("base_container") {
                    let base = v.trim().trim_matches('"').replace('\\', "/");
                    let base = base
                        .trim_end_matches('/')
                        .rsplit('/')
                        .next()
                        .unwrap_or("")
                        .to_string();
                    if !base.is_empty() && !bases.contains(&base) {
                        bases.push(base);
                    }
                }
            }
            if !in_fltsim {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                if k.trim().eq_ignore_ascii_case("title") {
                    let v = v.trim().trim_matches('"').trim().to_string();
                    if !v.is_empty() && !titles.contains(&v) {
                        titles.push(v);
                    }
                }
            }
        }
    }
    titles.truncate(60);
    (titles, bases)
}

/// Foldery obiektów: `SimObjects/Airplanes/PMDG 737-800/...` → „PMDG 737-800”.
fn sim_objects(files: &[(String, u64)]) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for (p, _) in files {
        let mut parts = p.split('/');
        let (Some(a), Some(_kind), Some(name), Some(_)) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        if a.eq_ignore_ascii_case("simobjects") && !out.iter().any(|o| o.eq_ignore_ascii_case(name))
        {
            out.push(name.to_string());
            if out.len() >= 40 {
                break;
            }
        }
    }
    out
}

fn airport_refs(
    dir: &Path,
    files: &[(String, u64)],
    name: &str,
    title: &str,
    manifest: Option<&serde_json::Value>,
) -> Vec<AirportRef> {
    let mut found: Vec<LocatedAirport> = vec![];
    let bgls = files
        .iter()
        .filter(|(p, size)| p.to_lowercase().ends_with(".bgl") && *size < 512 * 1024 * 1024)
        .take(400);
    for (p, _) in bgls {
        for a in bgl::airports_in(&dir.join(p)) {
            if let Some(existing) = found.iter_mut().find(|f| bgl::same_airport(&f.airport, &a)) {
                if existing.airport.icao.is_empty() && !a.icao.is_empty() {
                    existing.airport = a;
                    existing.file = p.clone();
                }
            } else {
                found.push(LocatedAirport {
                    airport: a,
                    file: p.clone(),
                    identifier_conflict: String::new(),
                });
            }
        }
    }

    let mut evidence = vec![Vec::new(); found.len()];
    match_metadata_codes(
        &found,
        &mut evidence,
        &airport_codes_in_content_history(dir, files),
        IdentifierSource::ContentHistory,
    );
    match_metadata_codes(
        &found,
        &mut evidence,
        &manifest_airport_codes(manifest),
        IdentifierSource::Manifest,
    );
    path_evidence(
        &dir.file_name().unwrap_or_default().to_string_lossy(),
        &found,
        &mut evidence,
    );
    apply_identifier_evidence(&mut found, &evidence);
    let history_names = airport_names_in_content_history(dir, files);
    let package_name = dir.file_name().unwrap_or_default().to_string_lossy();

    let mut refs: Vec<AirportRef> = found
        .into_iter()
        .map(|located| {
            let a = located.airport;
            let db = if a.icao.is_empty() {
                None
            } else {
                airports::get(&a.icao)
            };
            let display_name = airport_display_name(
                &a.name,
                &a.icao,
                &located.file,
                &history_names,
                files,
                &package_name,
                db.map(|d| d.name.as_str()),
                title,
            );
            AirportRef {
                id: a.id,
                name: display_name,
                city: db.map(|d| d.city.clone()).unwrap_or_default(),
                country: db.map(|d| d.country.clone()).unwrap_or_default(),
                icao: a.icao,
                lat: a.lat,
                lon: a.lon,
                source: "bgl".into(),
                identifier_conflict: located.identifier_conflict,
            }
        })
        .collect();
    if refs.is_empty() {
        for a in airports::guess_from_name(name)
            .into_iter()
            .chain(airports::guess_from_name(title))
        {
            if !refs.iter().any(|r| r.icao == a.icao) {
                refs.push(AirportRef {
                    id: format!("icao:{}", a.icao),
                    icao: a.icao.clone(),
                    name: a.name.clone(),
                    city: a.city.clone(),
                    country: a.country.clone(),
                    lat: a.lat,
                    lon: a.lon,
                    source: "name".into(),
                    identifier_conflict: String::new(),
                });
            }
        }
    }
    // Paczki z setkami lotnisk (np. poprawki całego kraju) – na mapie wystarczy próbka.
    refs.truncate(600);
    refs
}

/// Kategoria na podstawie `content_type`, zawartości i nazwy.
///
/// Samolot od malowania odróżnia model lotu: `flight_model.cfg` / `engines.cfg` ma tylko prawdziwy
/// samolot. Malowania (także te z własnymi fragmentami modelu) mają same tekstury, `livery.cfg`
/// albo `base_container`. Pakiet AIRCRAFT bez modelu lotu i bez tekstur to obiekty pomocnicze.
pub fn categorize(
    content_type: &str,
    name: &str,
    files: &[(String, u64)],
    airports: usize,
    has_flight_model: bool,
    has_base: bool,
) -> String {
    let ct = content_type.to_uppercase();
    let lname = name.to_lowercase();
    let has = |needle: &str| files.iter().any(|(p, _)| p.to_lowercase().contains(needle));
    let has_textures = || has_base || has("/texture.") || has("livery.cfg") || has("/liveries/");
    let cat = match ct.as_str() {
        "LIVERY" => "livery",
        "AIRCRAFT" if has_flight_model => "aircraft",
        "AIRCRAFT" if has("html_ui/") || has("/panel/") => "utility",
        "AIRCRAFT" if has_textures() || lname.contains("livery") || lname.contains("liveries") => {
            "livery"
        }
        "AIRCRAFT" => "other",
        "SCENERY" if airports > 0 => "airport",
        "SCENERY"
            if lname.contains("lib") || lname.contains("library") || lname.contains("objects") =>
        {
            "library"
        }
        "SCENERY" => "scenery",
        "INSTRUMENTS" | "MISC" | "CORE" | "MOD" => {
            if lname.contains("library") || lname.contains("-lib") {
                "library"
            } else {
                "utility"
            }
        }
        _ => {
            if has("simobjects/airplanes/") || has("simobjects/rotorcraft/") {
                if has_flight_model {
                    "aircraft"
                } else {
                    "livery"
                }
            } else if airports > 0 {
                "airport"
            } else if has("ingamepanels/") || has("html_ui/") {
                "utility"
            } else if has("scenery/") {
                "scenery"
            } else {
                "other"
            }
        }
    };
    cat.into()
}

pub fn read(dir: &Path) -> PackageInfo {
    let name = dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut info = PackageInfo {
        modified: modified_ms(dir),
        ..Default::default()
    };
    let manifest = read_json(&dir.join("manifest.json"));
    if let Some(m) = &manifest {
        info.has_manifest = true;
        info.title = s(m, "title");
        info.creator = s(m, "creator");
        info.manufacturer = s(m, "manufacturer");
        info.version = s(m, "package_version");
        info.content_type = s(m, "content_type").to_uppercase();
        info.min_game_version = s(m, "minimum_game_version");
        if let Some(deps) = m.get("dependencies").and_then(|d| d.as_array()) {
            info.dependencies = deps
                .iter()
                .filter_map(|d| {
                    Some(Dependency {
                        name: d.get("name")?.as_str()?.to_string(),
                        version: s(d, "package_version"),
                    })
                })
                .collect();
        }
    } else if dir.join("manifest.json").exists() {
        info.error = MANIFEST_BROKEN.into();
    }
    let manifest_title = info.title.clone();
    let (files, has_layout) = file_list(dir);
    info.has_layout = has_layout;
    info.files = files.len() as u64;
    info.size = files.iter().map(|(_, s)| s).sum();
    info.has_model = files.iter().any(|(p, _)| {
        let l = p.to_lowercase();
        l.contains("/model") && (l.ends_with(".gltf") || l.ends_with(".bin") || l.ends_with(".xml"))
    });
    info.has_panels = files
        .iter()
        .any(|(p, _)| p.to_lowercase().starts_with("ingamepanels/"));
    info.has_flight_model = files.iter().any(|(p, _)| {
        let l = p.to_lowercase();
        l.ends_with("/flight_model.cfg") || l.ends_with("/engines.cfg")
    });
    info.sim_objects = sim_objects(&files);
    info.thumbs = thumbnails(dir, &files);
    let is_aircraft = info.content_type == "AIRCRAFT" || info.content_type == "LIVERY";
    if is_aircraft
        || files
            .iter()
            .any(|(p, _)| p.to_lowercase().ends_with("aircraft.cfg"))
    {
        (info.aircraft, info.base_aircraft) = aircraft_titles(dir, &files);
    }
    if !is_aircraft && !is_navigation_data_package(manifest.as_ref()) {
        info.airports = airport_refs(dir, &files, &name, &info.title, manifest.as_ref());
    }
    info.category = categorize(
        &info.content_type,
        &name,
        &files,
        info.airports.len(),
        info.has_flight_model,
        !info.base_aircraft.is_empty(),
    );
    if info.title.is_empty() || is_junk_title(&info.title) {
        info.title = pretty_name(&name);
    }
    info.display_title = resolve_package_display_title(&name, &manifest_title, &info.airports);
    info
}

/// Część twórców wpisuje w tytuł notkę o prawach autorskich zamiast nazwy dodatku.
fn is_junk_title(title: &str) -> bool {
    let l = title.to_lowercase();
    l.contains('©')
        || l.contains("(c) ")
        || l.contains("copyright")
        || l.contains("no free use")
        || l.contains("all rights reserved")
}

/// „barellimsfsaddon-airport-limf-turin” → „LIMF Turin”, „vendor-aircraft-c172” → „Aircraft C172”.
pub fn pretty_name(folder: &str) -> String {
    let words: Vec<&str> = folder
        .split(['-', '_', ' '])
        .filter(|w| !w.is_empty())
        .collect();
    let start = words
        .iter()
        .position(|w| {
            matches!(
                w.to_lowercase().as_str(),
                "airport" | "airfield" | "heliport" | "scenery" | "aircraft" | "landmarks"
            )
        })
        .map(|i| i + 1)
        .filter(|i| *i < words.len())
        .unwrap_or(usize::from(words.len() > 1));
    words[start..]
        .iter()
        .map(|w| {
            if w.len() <= 4 && airports::get(w).is_some() && start > 0 {
                w.to_uppercase()
            } else {
                let mut c = w.chars();
                c.next()
                    .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
                    .unwrap_or_default()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Czy folder wygląda na pakiet MSFS.
pub fn is_package(dir: &Path) -> bool {
    dir.join("manifest.json").is_file()
}

/// Folder w trakcie instalacji albo odłożona na chwilę stara wersja.
pub fn is_staging(name: &str) -> bool {
    [".fsat-", ".ltm-"].iter().any(|p| name.starts_with(p))
}

/// Pakiety wewnątrz folderu (np. rozpakowane archiwum z dodatkowym poziomem folderów).
pub fn find_packages(root: &Path, max_depth: usize) -> Vec<PathBuf> {
    let mut out = vec![];
    let mut it = walkdir::WalkDir::new(root).max_depth(max_depth).into_iter();
    while let Some(Ok(e)) = it.next() {
        if !e.file_type().is_dir() {
            continue;
        }
        // Foldery robocze instalacji (nasze i LiDAR Terrain Managera) to nie są pakiety.
        if e.depth() > 0 && is_staging(&e.file_name().to_string_lossy()) {
            it.skip_current_dir();
            continue;
        }
        if is_package(e.path()) {
            out.push(e.path().to_path_buf());
            it.skip_current_dir();
        }
    }
    out
}

/// Windows FILETIME (setki nanosekund od 1601-01-01), jak w `layout.json` generowanym przez SDK.
fn filetime(t: std::time::SystemTime) -> u64 {
    let unix = t
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64 / 100)
        .unwrap_or(0);
    unix + 116_444_736_000_000_000
}

/// Odtwarza `layout.json` i pole `total_package_size` w manifeście (jak MSFSLayoutGenerator).
pub fn generate_layout(dir: &Path) -> Result<usize, String> {
    let manifest_path = dir.join("manifest.json");
    let raw = std::fs::read(&manifest_path)
        .map_err(|e| tr!("Brak manifest.json: {e}", "manifest.json missing: {e}"))?;
    let raw = raw.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&raw);
    let mut manifest: serde_json::Value = serde_json::from_slice(raw).map_err(|e| {
        tr!(
            "Uszkodzony manifest.json: {e}",
            "Damaged manifest.json: {e}"
        )
    })?;
    let mut entries = vec![];
    let mut total: u64 = 0;
    for e in walkdir::WalkDir::new(dir)
        .into_iter()
        .filter_map(Result::ok)
    {
        if !e.file_type().is_file() {
            continue;
        }
        let rel = e
            .path()
            .strip_prefix(dir)
            .map_err(|e| e.to_string())?
            .to_string_lossy()
            .replace('\\', "/");
        let lower = rel.to_lowercase();
        if lower == "layout.json"
            || lower == "manifest.json"
            || lower.starts_with("_cvt_")
            || lower == "msfslayoutgenerator.exe"
        {
            continue;
        }
        let meta = e.metadata().map_err(|e| e.to_string())?;
        total += meta.len();
        entries.push(serde_json::json!({
            "path": rel,
            "size": meta.len(),
            "date": filetime(meta.modified().unwrap_or(UNIX_EPOCH)),
        }));
    }
    entries.sort_by(|a, b| a["path"].as_str().cmp(&b["path"].as_str()));
    let count = entries.len();
    let layout = serde_json::to_string_pretty(&serde_json::json!({ "content": entries }))
        .map_err(|e| e.to_string())?;
    std::fs::write(dir.join("layout.json"), layout)
        .map_err(|e| tr!("Zapis layout.json: {e}", "Writing layout.json: {e}"))?;
    if let Some(obj) = manifest.as_object_mut() {
        obj.insert(
            "total_package_size".into(),
            serde_json::Value::String(format!("{total:020}")),
        );
        let text = serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?;
        std::fs::write(&manifest_path, text)
            .map_err(|e| tr!("Zapis manifest.json: {e}", "Writing manifest.json: {e}"))?;
    }
    Ok(count)
}

/// Kod błędu w `info.error` (skan trafia do pamięci podręcznej, więc tekst tłumaczymy dopiero przy wyświetlaniu).
pub const MANIFEST_BROKEN: &str = "manifest-broken";

/// Tekst błędu pakietu w bieżącym języku. Rozumie też polski tekst ze starszych wersji pamięci podręcznej.
pub fn error_text(code: &str) -> String {
    match code {
        MANIFEST_BROKEN | "Uszkodzony plik manifest.json" => tr!(
            "Uszkodzony plik manifest.json",
            "Damaged manifest.json file"
        ),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(p: &Path, text: &str) {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    fn test_ident(code: &str) -> u32 {
        let mut value = 0u32;
        for c in code.chars() {
            let digit = match c {
                '0'..='9' => c as u32 - '0' as u32 + 2,
                'A'..='Z' => c as u32 - 'A' as u32 + 12,
                _ => 0,
            };
            value = value * 38 + digit;
        }
        value << 5
    }

    fn test_airport_record(code: &str, name: &str, lat: f64, lon: f64) -> Vec<u8> {
        let mut record = vec![0u8; 0x38];
        record[0..2].copy_from_slice(&0x003Cu16.to_le_bytes());
        let name_bytes = name.as_bytes();
        let child_size = (6 + name_bytes.len() + 1) as u32;
        let record_size = 0x38 + child_size as usize;
        record[2..6].copy_from_slice(&(record_size as u32).to_le_bytes());
        let lon_raw = ((lon + 180.0) * (3.0 * 268_435_456.0) / 360.0) as u32;
        let lat_raw = ((90.0 - lat) * (2.0 * 268_435_456.0) / 180.0) as u32;
        record[0x0C..0x10].copy_from_slice(&lon_raw.to_le_bytes());
        record[0x10..0x14].copy_from_slice(&lat_raw.to_le_bytes());
        record[0x28..0x2C].copy_from_slice(&test_ident(code).to_le_bytes());
        record.extend(0x0019u16.to_le_bytes());
        record.extend(child_size.to_le_bytes());
        record.extend(name_bytes);
        record.push(0);
        record
    }

    fn test_bgl(records: &[Vec<u8>]) -> Vec<u8> {
        let data: Vec<u8> = records.iter().flatten().copied().collect();
        let sub_offset = 0x38 + 20;
        let data_offset = sub_offset + 16;
        let mut bgl = vec![0u8; 0x38];
        bgl[0..4].copy_from_slice(&0x19920201u32.to_le_bytes());
        bgl[0x14..0x18].copy_from_slice(&1u32.to_le_bytes());
        for value in [3u32, 0, 1, sub_offset as u32, 16] {
            bgl.extend(value.to_le_bytes());
        }
        for value in [0u32, 2, data_offset as u32, data.len() as u32] {
            bgl.extend(value.to_le_bytes());
        }
        bgl.extend(data);
        bgl
    }

    #[test]
    fn reads_aircraft_package() {
        let dir = tempfile::tempdir().unwrap();
        let pkg = dir.path().join("vendor-aircraft-c172");
        write(
            &pkg.join("manifest.json"),
            r#"{"title":"C172 Classic","creator":"Vendor","package_version":"1.2.0","content_type":"AIRCRAFT","dependencies":[{"name":"vendor-lib","package_version":"1.0.0"}]}"#,
        );
        write(&pkg.join("SimObjects/Airplanes/C172/aircraft.cfg"), "[FLTSIM.0]\ntitle = \"C172 Blue\" ; komentarz\n[FLTSIM.1]\ntitle=C172 Red\n[GENERAL]\ntitle=nie\n");
        write(
            &pkg.join("SimObjects/Airplanes/C172/model/c172.xml"),
            "<x/>",
        );
        write(
            &pkg.join("SimObjects/Airplanes/C172/flight_model.cfg"),
            "[x]",
        );
        write(
            &pkg.join("SimObjects/Airplanes/C172/texture.blue/thumbnail.jpg"),
            "jpg",
        );
        write(
            &pkg.join("ContentInfo/vendor-aircraft-c172/Thumbnail.jpg"),
            "jpg",
        );
        let info = read(&pkg);
        assert_eq!(info.title, "C172 Classic");
        assert_eq!(info.category, "aircraft");
        assert_eq!(info.aircraft, vec!["C172 Blue", "C172 Red"]);
        assert_eq!(info.dependencies[0].name, "vendor-lib");
        assert!(info.thumbs[0]
            .replace('\\', "/")
            .ends_with("ContentInfo/vendor-aircraft-c172/Thumbnail.jpg"));
        assert!(!info.has_layout);

        assert_eq!(info.sim_objects, vec!["C172"]);
        let n = generate_layout(&pkg).unwrap();
        assert_eq!(n, 5);
        let again = read(&pkg);
        assert!(again.has_layout);
        assert_eq!(again.files, 5);
        let m: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(pkg.join("manifest.json")).unwrap())
                .unwrap();
        assert_eq!(m["total_package_size"].as_str().unwrap().len(), 20);
        assert_eq!(m["title"], "C172 Classic");
    }

    #[test]
    fn livery_base() {
        let dir = tempfile::tempdir().unwrap();
        let pkg = dir.path().join("pmdg-aircraft-738-liveries");
        write(
            &pkg.join("manifest.json"),
            r#"{"title":"Liveries","content_type":"AIRCRAFT"}"#,
        );
        write(
            &pkg.join("SimObjects/Airplanes/PMDG 737-800 LOT/aircraft.cfg"),
            r#"[VARIATION]
base_container = "..\PMDG 737-800"
[FLTSIM.0]
title=737 LOT
"#,
        );
        write(
            &pkg.join("SimObjects/Airplanes/PMDG 737-800 LOT/texture.LOT/a.dds"),
            "x",
        );
        let info = read(&pkg);
        assert_eq!(info.category, "livery");
        assert_eq!(info.base_aircraft, vec!["PMDG 737-800"]);
    }

    #[test]
    fn titles() {
        assert!(is_junk_title("©bma NO FREE USE ALLOWED"));
        assert_eq!(
            pretty_name("barellimsfsaddon-airport-limf-turin"),
            "LIMF Turin"
        );
    }

    #[test]
    fn airport_name_priority_and_placeholder_filtering() {
        let history = vec![AirportHistoryName {
            code: "NTTE".into(),
            name: "Tetiaroa History Name".into(),
        }];
        let files = vec![(
            "ContentInfo/kohheiva-airport-ntte-contentinfo-name/ContentHistory.json".into(),
            1,
        )];
        let bgl_file = "Scenery/airport-ntte-scenery-name/scenery/NTTE.bgl";

        assert_eq!(
            airport_display_name(
                "Tetiaroa",
                "NTTE",
                bgl_file,
                &history,
                &files,
                "kohheiva-airport-ntte-package-name",
                Some("Tetiaroa Airport"),
                "Simple Scenery"
            ),
            "Tetiaroa",
            "a meaningful BGL name must be preserved ahead of every fallback"
        );
        assert_eq!(
            airport_display_name(
                "NTTE",
                "NTTE",
                bgl_file,
                &history,
                &files,
                "kohheiva-airport-ntte-package-name",
                Some("Tetiaroa Airport"),
                "Simple Scenery"
            ),
            "Tetiaroa History Name",
            "identifier-only BGL names must fall through to ContentHistory"
        );
        assert!(!meaningful_airport_name("NTTE", "NTTE"));
        assert!(!meaningful_airport_name("Airport - NTTE", "NTTE"));
        assert!(!meaningful_airport_name("Unnamed", ""));
        assert!(!meaningful_airport_name("Simple Scenery", ""));
        assert!(!meaningful_airport_name("LFQA_AIRPORT1", "LFQA"));
    }

    #[test]
    fn airport_name_fallbacks_follow_reference_manifest_and_folder_priority() {
        let files = vec![(
            "ContentInfo/kohheiva-airport-ntte-contentinfo-name/ContentHistory.json".into(),
            1,
        )];
        let package = "kohheiva-airport-ntte-package-name";
        let empty_history = Vec::new();

        assert_eq!(
            folder_airport_name("kohheiva-airport-ntte-tetiaroa", "NTTE").as_deref(),
            Some("Tetiaroa")
        );
        assert_eq!(
            airport_display_name(
                "ntte",
                "NTTE",
                "Scenery/airport-ntte-scenery-name/scenery/NTTE.bgl",
                &empty_history,
                &files,
                package,
                None,
                "ntte"
            ),
            "Scenery Name"
        );
        assert_eq!(
            airport_display_name(
                "ntte",
                "NTTE",
                "Scenery/airport-ntte/scenery/NTTE.bgl",
                &empty_history,
                &files,
                package,
                None,
                "ntte"
            ),
            "Contentinfo Name"
        );
        assert_eq!(
            airport_display_name(
                "ntte",
                "NTTE",
                "airport.bgl",
                &empty_history,
                &[],
                package,
                None,
                "ntte"
            ),
            "Package Name"
        );
        assert_eq!(
            airport_display_name(
                "ntte",
                "NTTE",
                "Scenery/airport-ntte-scenery-name/scenery/NTTE.bgl",
                &empty_history,
                &files,
                package,
                None,
                "Tetiaroa Manifest"
            ),
            "Tetiaroa Manifest",
            "a proper manifest airport title is used before folder names"
        );
        assert_eq!(
            airport_display_name(
                "ntte",
                "NTTE",
                "airport.bgl",
                &empty_history,
                &[],
                "ntte",
                Some("Tetiaroa Airport"),
                "Simple Scenery"
            ),
            "Tetiaroa Airport",
            "the airport database resolves a recognized code before generic metadata"
        );
    }

    #[test]
    fn reference_codes_use_bgl_names_and_database_city_without_overwriting_them() {
        let examples = [
            ("KMYV", "Yuba County", 39.0978, -121.57),
            ("NTTB", "Motu Mute", -16.4444, -151.751),
            ("NTGA", "Anaa", -17.3526, -145.51),
            ("NTTE", "Tetiaroa", -17.0151, -149.5894),
            ("NTTU", "Tupai Airport", -16.2423, -151.8338),
            // The installed BGL says "Aeroport de Huahine"; the Toolkit database
            // supplies Huahine-Fare Airport and Fare as reference data.
            ("NTTH", "Aeroport de Huahine", -16.6871, -151.0216),
            ("SKFL", "Gustavo Artunduaga Paredes", 1.5892, -75.5644),
            ("ULMM", "Murmansk", 68.7817, 32.7508),
            ("UMMS", "Minsk", 53.8881, 28.04),
            ("LSER", "air zermatt raron", 46.3016, 7.8329),
            ("ENFL", "Florø Airport", 61.5836, 5.0247),
            ("LIBD", "Karol Wojtyla", 41.1389, 16.7606),
            ("YHID", "Horn Island", -10.5856, 142.2928),
            ("LFQA", "Prunay", 49.2087, 4.1566),
            ("ENMH", "Mehamn", 71.0297, 27.8267),
            ("GCFV", "Fuerteventura Airport", 28.4527, -13.8638),
        ];

        for (code, bgl_name, lat, lon) in examples {
            let dir = tempfile::tempdir().unwrap();
            let pkg = dir
                .path()
                .join(format!("vendor-airport-{}", code.to_ascii_lowercase()));
            write(
                &pkg.join("manifest.json"),
                r#"{"title":"Simple Scenery","content_type":"SCENERY"}"#,
            );
            let bgl_path = pkg.join("scenery/airport.bgl");
            std::fs::create_dir_all(bgl_path.parent().unwrap()).unwrap();
            std::fs::write(
                &bgl_path,
                test_bgl(&[test_airport_record(code, bgl_name, lat, lon)]),
            )
            .unwrap();

            let info = read(&pkg);
            assert_eq!(info.airports.len(), 1, "{code}");
            assert_eq!(info.airports[0].icao, code, "{code}");
            assert_eq!(
                info.airports[0].name, bgl_name,
                "BGL name must remain primary for {code}"
            );
            assert!(
                !info.airports[0].city.is_empty(),
                "reference database city for {code}"
            );
            assert_eq!(info.display_title, format!("{code} · {bgl_name}"), "{code}");
            assert_eq!(
                info.title, "Simple Scenery",
                "original manifest title remains available"
            );
        }
    }

    #[test]
    fn generic_single_airport_title_uses_airport_but_product_package_name_is_preserved() {
        let dir = tempfile::tempdir().unwrap();
        let single = dir.path().join("vendor-airport-kmyv-yuba-county");
        write(
            &single.join("manifest.json"),
            r#"{"title":"Simple Scenery","content_type":"SCENERY"}"#,
        );
        let single_bgl = single.join("scenery/KMYV.bgl");
        std::fs::create_dir_all(single_bgl.parent().unwrap()).unwrap();
        std::fs::write(
            &single_bgl,
            test_bgl(&[test_airport_record("KMYV", "Yuba County", 39.0978, -121.57)]),
        )
        .unwrap();
        let single_info = read(&single);
        assert_eq!(single_info.display_title, "KMYV · Yuba County");
        assert_eq!(single_info.title, "Simple Scenery");

        let multi = dir.path().join("orbx-airports-png-highlands-pack3");
        write(
            &multi.join("manifest.json"),
            r#"{"title":"AYNO","creator":"Ken Hall","content_type":"SCENERY"}"#,
        );
        let multi_bgl = multi.join("Scenery/AYNO.bgl");
        std::fs::create_dir_all(multi_bgl.parent().unwrap()).unwrap();
        std::fs::write(
            &multi_bgl,
            test_bgl(&[
                test_airport_record("AYNO", "Nomane Airport", -6.3218, 145.0707),
                test_airport_record("AYOZ", "Kora Airstrip", -6.4304, 145.0931),
            ]),
        )
        .unwrap();
        let multi_info = read(&multi);
        assert_eq!(
            multi_info.airports.len(),
            2,
            "each BGL airport record remains individual"
        );
        assert_eq!(multi_info.display_title, "ORBX – PNG Highlands");
        assert_eq!(multi_info.title, "AYNO");
        assert!(multi_info
            .airports
            .iter()
            .any(|airport| airport.icao == "AYNO" && airport.name == "Nomane Airport"));
        assert!(multi_info
            .airports
            .iter()
            .any(|airport| airport.icao == "AYOZ" && airport.name == "Kora Airstrip"));
    }

    #[test]
    fn supplied_tetiaroa_bgl_displays_its_airport_name() {
        let dir = tempfile::tempdir().unwrap();
        let pkg = dir.path().join("kohheiva-airport-ntte-tetiaroa");
        write(
            &pkg.join("manifest.json"),
            r#"{"title":"ntte","content_type":"SCENERY"}"#,
        );
        write(
            &pkg.join("ContentInfo/kohheiva-airport-ntte-tetiaroa/ContentHistory.json"),
            r#"{"items":[{"type":"Airport","content":"NTTE","revision":1}]}"#,
        );
        let bgl_path = pkg.join("Scenery/airport-ntte-tetiaroa/scenery/NTTE.bgl");
        std::fs::create_dir_all(bgl_path.parent().unwrap()).unwrap();
        std::fs::write(&bgl_path, include_bytes!("../tests/fixtures/NTTE.bgl")).unwrap();

        let info = read(&pkg);
        assert_eq!(info.airports.len(), 1);
        assert_eq!(info.airports[0].icao, "NTTE");
        assert_eq!(info.airports[0].name, "Tetiaroa");
        assert_eq!(info.airports[0].id, "icao:NTTE");
    }

    #[test]
    fn supplied_kmyv_bgl_recovers_identifier_and_keeps_bgl_name_primary() {
        let dir = tempfile::tempdir().unwrap();
        let pkg = dir.path().join("as-airport-kmyv-new");
        write(
            &pkg.join("manifest.json"),
            r#"{"title":"myv","content_type":"SCENERY"}"#,
        );
        write(
            &pkg.join("ContentInfo/as-airport-kmyv-new/ContentHistory.json"),
            r#"{"items":[{"type":"Airport","content":"KMYV","revision":1}]}"#,
        );
        let bgl_path = pkg.join("Scenery/airport-kmyv-new/scenery/KMYV.bgl");
        std::fs::create_dir_all(bgl_path.parent().unwrap()).unwrap();
        std::fs::write(&bgl_path, include_bytes!("../tests/fixtures/KMYV.bgl")).unwrap();

        let info = read(&pkg);
        assert_eq!(info.airports.len(), 1);
        assert_eq!(
            info.airports[0].icao, "KMYV",
            "ContentHistory supplies the missing BGL identifier"
        );
        assert_eq!(
            info.airports[0].name, "Yuba County",
            "retain the actual BGL Airport.Name"
        );
        assert_eq!(
            info.airports[0].city, "Marysville",
            "lookup city using the recovered identifier"
        );
        assert_eq!(info.display_title, "KMYV · Yuba County");
    }

    #[test]
    fn supplied_gb251_is_exposed_as_a_named_custom_airport() {
        let dir = tempfile::tempdir().unwrap();
        let bgl_path = dir.path().join("GB251.bgl");
        std::fs::write(&bgl_path, include_bytes!("../tests/fixtures/GB251.bgl")).unwrap();
        let airports = airport_refs(
            dir.path(),
            &[(
                "GB251.bgl".into(),
                std::fs::metadata(&bgl_path).unwrap().len(),
            )],
            "peregrinesims-airport-gb251-chirk-airfield",
            "Chirk Airfield",
            None,
        );
        assert_eq!(airports.len(), 1);
        assert!(airports[0].icao.is_empty());
        assert_eq!(airports[0].name, "Chirk Airfield");
        assert_eq!(airports[0].id, "custom:52.94704:-3.04584:chirk-airfield");
    }

    #[test]
    fn navigation_data_packages_do_not_publish_airport_records() {
        for order_hint in ["CUSTOM_NAVDATA", "CUSTOM_NAVDATA_PATCH"] {
            let dir = tempfile::tempdir().unwrap();
            let pkg = dir.path().join("navigraph-package");
            write(
                &pkg.join("manifest.json"),
                &format!(
                    r#"{{"title":"Navigraph test","content_type":"SCENERY","package_order_hint":"{order_hint}"}}"#
                ),
            );
            std::fs::create_dir_all(pkg.join("scenery")).unwrap();
            std::fs::write(
                pkg.join("scenery/airport.bgl"),
                include_bytes!("../tests/fixtures/GB251.bgl"),
            )
            .unwrap();

            let info = read(&pkg);
            assert!(
                info.airports.is_empty(),
                "{order_hint} must not expose navigation database airports as scenery"
            );
        }
    }

    #[test]
    fn custom_airport_package_hint_keeps_gb251_visible() {
        let dir = tempfile::tempdir().unwrap();
        let pkg = dir
            .path()
            .join("peregrinesims-airport-gb251-chirk-airfield");
        write(
            &pkg.join("manifest.json"),
            r#"{"title":"Chirk Airfield","content_type":"SCENERY","package_order_hint":"CUSTOM_AIRPORT"}"#,
        );
        std::fs::create_dir_all(pkg.join("scenery")).unwrap();
        std::fs::write(
            pkg.join("scenery/GB251.bgl"),
            include_bytes!("../tests/fixtures/GB251.bgl"),
        )
        .unwrap();

        let info = read(&pkg);
        assert_eq!(info.airports.len(), 1);
        assert_eq!(info.airports[0].icao, "GB251");
        assert_eq!(info.airports[0].name, "Chirk Airfield");
        assert_eq!(info.airports[0].id, "icao:GB251");
    }

    #[test]
    fn recovers_identifiers_for_all_five_supplied_airport_examples() {
        let examples = [
            (
                "p42-airport-42bc-campout",
                "42BC",
                "Bush Plane Campout",
                "scenery/42BC.bgl",
                40.189562,
                -122.023064,
                true,
            ),
            (
                "p42-airport-42bh-bluffers-hill",
                "42BH",
                "Bluffers Hill",
                "scenery/42BH.bgl",
                40.261032,
                -122.645321,
                true,
            ),
            (
                "p42-airport-42mg-mr-goodbar",
                "42MG",
                "Mr. Goodbar",
                "scenery/42MG.bgl",
                40.237417,
                -122.206577,
                true,
            ),
            (
                "orbx-airport-t42-ruth",
                "T42",
                "Ruth",
                "scenery/airport-t42-ruth/scenery/t42.bgl",
                40.211472,
                -123.297695,
                false,
            ),
            (
                "orbx-airport-o16-garberville",
                "O16",
                "Garberville",
                "scenery/airport-o16-garberville/scenery/o16.bgl",
                40.085433,
                -123.814147,
                false,
            ),
        ];

        for (package, code, airport_name, bgl_path, lat, lon, encoded) in examples {
            let dir = tempfile::tempdir().unwrap();
            let pkg = dir.path().join(package);
            write(
                &pkg.join("manifest.json"),
                &format!(
                    r#"{{"title":"{airport_name}","content_type":"SCENERY","package_order_hint":"CUSTOM_AIRPORT"}}"#
                ),
            );
            write(
                &pkg.join("ContentInfo/test/ContentHistory.json"),
                &format!(r#"{{"items":[{{"type":"Airport","content":"{code}","revision":1}}]}}"#),
            );
            let record_code = if encoded { code } else { "" };
            let bgl = test_bgl(&[test_airport_record(record_code, airport_name, lat, lon)]);
            std::fs::create_dir_all(pkg.join(Path::new(bgl_path).parent().unwrap())).unwrap();
            std::fs::write(pkg.join(bgl_path), bgl).unwrap();

            let info = read(&pkg);
            assert_eq!(info.airports.len(), 1, "{package}");
            assert_eq!(info.airports[0].icao, code, "{package}");
            assert!(info.airports[0].name.contains(airport_name), "{package}");
            assert!(info.airports[0].identifier_conflict.is_empty(), "{package}");
        }
    }

    #[test]
    fn content_history_wins_and_conflicts_are_visible() {
        let dir = tempfile::tempdir().unwrap();
        let pkg = dir.path().join("orbx-airport-t42-ruth");
        write(
            &pkg.join("manifest.json"),
            r#"{"title":"Ruth Airport","content_type":"SCENERY","airport_code":"O16"}"#,
        );
        write(
            &pkg.join("ContentInfo/test/ContentHistory.json"),
            r#"{"items":[{"type":"Airport","content":"T42","revision":1}]}"#,
        );
        let bgl = test_bgl(&[test_airport_record("", "Ruth", 40.211472, -123.297695)]);
        std::fs::create_dir_all(pkg.join("scenery")).unwrap();
        std::fs::write(pkg.join("scenery/t42.bgl"), bgl).unwrap();

        let info = read(&pkg);
        assert_eq!(info.airports.len(), 1);
        assert_eq!(info.airports[0].icao, "T42");
        assert!(info.airports[0]
            .identifier_conflict
            .contains("Manifest.json=O16"));
        assert!(info.airports[0]
            .identifier_conflict
            .contains("ContentHistory.json=T42"));
    }

    #[test]
    fn conflicting_metadata_does_not_replace_a_valid_bgl_identifier() {
        let dir = tempfile::tempdir().unwrap();
        let pkg = dir.path().join("airport-o16-example");
        write(&pkg.join("manifest.json"), r#"{"content_type":"SCENERY"}"#);
        write(
            &pkg.join("ContentInfo/test/ContentHistory.json"),
            r#"{"items":[{"type":"Airport","content":"T42","revision":1}]}"#,
        );
        let bgl = test_bgl(&[test_airport_record(
            "O16",
            "Garberville",
            40.085433,
            -123.814147,
        )]);
        std::fs::create_dir_all(pkg.join("scenery")).unwrap();
        std::fs::write(pkg.join("scenery/o16.bgl"), bgl).unwrap();

        let info = read(&pkg);
        assert_eq!(info.airports.len(), 1);
        assert_eq!(info.airports[0].icao, "O16");
        assert!(info.airports[0].identifier_conflict.contains("BGL=O16"));
        assert!(info.airports[0]
            .identifier_conflict
            .contains("ContentHistory.json=T42"));
    }

    #[test]
    fn ambiguous_content_history_match_leaves_identifier_empty() {
        let dir = tempfile::tempdir().unwrap();
        let pkg = dir.path().join("generic-airfield-package");
        write(&pkg.join("manifest.json"), r#"{"content_type":"SCENERY"}"#);
        write(
            &pkg.join("ContentInfo/test/ContentHistory.json"),
            r#"{"items":[{"type":"Airport","content":"T42","revision":1}]}"#,
        );
        let bgl = test_bgl(&[
            test_airport_record("", "Ruth", 40.211472, -123.297695),
            test_airport_record("", "Another Field", 41.0, -123.0),
        ]);
        std::fs::create_dir_all(pkg.join("scenery")).unwrap();
        std::fs::write(pkg.join("scenery/t42.bgl"), bgl).unwrap();

        let info = read(&pkg);
        assert_eq!(info.airports.len(), 2);
        assert!(info.airports.iter().all(|a| a.icao.is_empty()));
    }

    #[test]
    fn filename_and_folder_code_is_used_only_when_it_matches_the_airport_bgl() {
        let dir = tempfile::tempdir().unwrap();
        let pkg = dir.path().join("orbx-airport-t42-ruth");
        write(
            &pkg.join("manifest.json"),
            r#"{"title":"Ruth Airport","content_type":"SCENERY"}"#,
        );
        let bgl = test_bgl(&[test_airport_record("", "Ruth", 40.211472, -123.297695)]);
        let path = "scenery/airport-t42-ruth/scenery/t42.bgl";
        std::fs::create_dir_all(pkg.join(Path::new(path).parent().unwrap())).unwrap();
        std::fs::write(pkg.join(path), bgl).unwrap();

        let info = read(&pkg);
        assert_eq!(info.airports.len(), 1);
        assert_eq!(info.airports[0].icao, "T42");
    }

    #[test]
    fn livery_and_utility() {
        let files = vec![(
            "SimObjects/Airplanes/X/texture.lot/thumbnail.jpg".to_string(),
            1u64,
        )];
        assert_eq!(
            categorize(
                "AIRCRAFT",
                "inibuilds-aircraft-a350-900-lh",
                &files,
                0,
                false,
                false
            ),
            "livery"
        );
        assert_eq!(
            categorize("AIRCRAFT", "pmdg-aircraft-738", &files, 0, true, false),
            "aircraft"
        );
        assert_eq!(
            categorize("AIRCRAFT", "orbx-volanta-aerocaches", &[], 0, false, false),
            "other"
        );
        assert_eq!(
            categorize("MISC", "pms50-gtn750", &[], 0, false, false),
            "utility"
        );
        assert_eq!(
            categorize("SCENERY", "x-airport-epwa", &[], 1, false, false),
            "airport"
        );
        assert_eq!(
            categorize("SCENERY", "x-landmarks", &[], 0, false, false),
            "scenery"
        );
    }

    #[test]
    fn nested_packages() {
        let dir = tempfile::tempdir().unwrap();
        write(&dir.path().join("archive/inner-a/manifest.json"), "{}");
        write(&dir.path().join("archive/inner-a/sub/manifest.json"), "{}");
        write(
            &dir.path().join("archive/group/inner-b/manifest.json"),
            "{}",
        );
        let mut found = find_packages(dir.path(), 4);
        found.sort();
        assert_eq!(found.len(), 2);
    }
}
