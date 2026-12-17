//! Verified official handcrafted airport markers for the Dev map.
//!
//! This is a separate, deliberately scoped data source. It does not scan BGLs
//! or Community packages; only first-party IDs matching the edition references
//! or exact World Update package IDs below can contribute markers.

use crate::airports;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::path::Path;

const REFERENCE_JSON: &str = include_str!("../data/official-airports-stage1.json");

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReferenceData {
    edition: String,
    #[serde(default)]
    published_airport_totals: std::collections::HashMap<String, usize>,
    #[serde(default)]
    standard_airports: Vec<ReferenceAirport>,
    #[serde(default)]
    deluxe_airports: Vec<ReferenceAirport>,
    #[serde(default)]
    premium_deluxe_airports: Vec<ReferenceAirport>,
    #[serde(default)]
    deluxe_indicators: Vec<String>,
    #[serde(default)]
    premium_deluxe_indicators: Vec<String>,
    airports: Vec<ReferenceAirport>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReferenceAirport {
    icao: String,
    name: String,
    country: String,
    world_updates: Vec<String>,
    package_ids: Vec<String>,
    #[serde(default)]
    lat: Option<f64>,
    #[serde(default)]
    lon: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OfficialAirportMarker {
    pub icao: String,
    pub name: String,
    pub country: String,
    pub lat: f64,
    pub lon: f64,
    pub world_updates: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OfficialAirportMap {
    pub edition: String,
    pub standard_airport_reference_count: usize,
    pub edition_airport_total: usize,
    pub airports: Vec<OfficialAirportMarker>,
}

fn reference_data() -> Result<ReferenceData, String> {
    serde_json::from_str(REFERENCE_JSON).map_err(|e| e.to_string())
}

fn community_package_names(community_dirs: &[String]) -> HashSet<String> {
    let mut names = HashSet::new();
    for root in community_dirs {
        if let Ok(entries) = std::fs::read_dir(root) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
                names.insert(name);
            }
        }
    }
    names
}

fn community_location_contains_id(package_id: &str, community_names: &HashSet<String>) -> bool {
    let id = package_id.to_ascii_lowercase();
    let without_generation = id.strip_prefix("fs24-").unwrap_or(&id);
    community_names.contains(&id)
        || community_names.contains(without_generation)
        || community_names.contains(&format!("communityfs24-{without_generation}"))
}

fn is_official_id(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.starts_with("fs24-asobo-") || lower.starts_with("fs24-microsoft-")
}

/// Match a code only inside an official 2024 handcrafted airport package ID.
/// This supports edition content not installed on this PC while excluding
/// Community and third-party Marketplace IDs.
fn official_airport_package_matches_code(package_id: &str, icao: &str) -> bool {
    let id = package_id.to_ascii_lowercase();
    if !is_official_id(&id) {
        return false;
    }
    let Some((_, airport_part)) = id.split_once("-airport-") else {
        return false;
    };
    let code = icao.to_ascii_lowercase();
    airport_part == code || airport_part.starts_with(&format!("{code}-"))
}

fn has_active_official_airport(code: &str, active: &HashSet<String>) -> bool {
    active
        .iter()
        .any(|id| official_airport_package_matches_code(id, code))
}

fn active_packages(
    content_xml: &str,
    community_names: &HashSet<String>,
) -> Result<HashSet<String>, String> {
    let doc = roxmltree::Document::parse(content_xml).map_err(|e| e.to_string())?;
    let mut active = HashSet::new();
    for package in doc
        .descendants()
        .filter(|node| node.has_tag_name("Package"))
    {
        let Some(name) = package.attribute("name") else {
            continue;
        };
        let id = name.to_ascii_lowercase();
        // Apply both provenance exclusions before comparing against airport IDs.
        if id.starts_with("communityfs20")
            || id.starts_with("communityfs24")
            || id.starts_with("community-")
            || !is_official_id(&id)
            || community_location_contains_id(&id, community_names)
        {
            continue;
        }
        // Unknown and disabled states are intentionally inactive.
        if package.attribute("active") == Some("Activated") {
            active.insert(id);
        }
    }
    Ok(active)
}

pub fn list(
    content_xml: Option<&Path>,
    community_dirs: &[String],
) -> Result<OfficialAirportMap, String> {
    let reference = reference_data()?;
    let community_names = community_package_names(community_dirs);
    let active = match content_xml {
        Some(path) => {
            let xml = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
            active_packages(&xml, &community_names)?
        }
        None => HashSet::new(),
    };
    Ok(map_from_active(reference, &active))
}

fn map_from_active(reference: ReferenceData, active: &HashSet<String>) -> OfficialAirportMap {
    let premium = reference
        .premium_deluxe_indicators
        .iter()
        .any(|code| has_active_official_airport(code, active));
    let deluxe = reference
        .deluxe_indicators
        .iter()
        .any(|code| has_active_official_airport(code, active));
    let edition = if premium {
        "Premium Deluxe".to_string()
    } else if deluxe {
        "Deluxe".to_string()
    } else {
        reference.edition.clone()
    };
    let standard_airport_reference_count = reference.standard_airports.len();
    let edition_airport_total = reference
        .published_airport_totals
        .get(&edition)
        .copied()
        .unwrap_or(0);
    let mut airports_out: BTreeMap<String, OfficialAirportMarker> = BTreeMap::new();

    let mut edition_airports = reference.standard_airports;
    if deluxe || premium {
        edition_airports.extend(reference.deluxe_airports);
    }
    if premium {
        edition_airports.extend(reference.premium_deluxe_airports);
    }
    for airport in edition_airports {
        if has_active_official_airport(&airport.icao, active) {
            add_marker(&mut airports_out, airport);
        }
    }

    for airport in reference.airports {
        if !airport.package_ids.iter().any(|package_id| {
            is_official_id(package_id) && active.contains(&package_id.to_ascii_lowercase())
        }) {
            continue;
        }
        add_marker(&mut airports_out, airport);
    }
    OfficialAirportMap {
        edition,
        standard_airport_reference_count,
        edition_airport_total,
        airports: airports_out.into_values().collect(),
    }
}

fn add_marker(
    airports_out: &mut BTreeMap<String, OfficialAirportMarker>,
    airport: ReferenceAirport,
) {
    let coordinates = airports::get(&airport.icao)
        .map(|location| (location.lat, location.lon))
        .or_else(|| Some((airport.lat?, airport.lon?)));
    let Some((lat, lon)) = coordinates else {
        // Never emit a marker with fabricated or zero coordinates.
        return;
    };
    let marker = airports_out
        .entry(airport.icao.clone())
        .or_insert(OfficialAirportMarker {
            icao: airport.icao.clone(),
            name: airport.name.clone(),
            country: airport.country.clone(),
            lat,
            lon,
            world_updates: Vec::new(),
        });
    marker.world_updates.extend(airport.world_updates);
    marker.world_updates.sort();
    marker.world_updates.dedup();
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn reference() -> ReferenceData {
        reference_data().unwrap()
    }

    #[test]
    fn stage_one_reference_contains_confirmed_airports_and_associations() {
        let data = reference();
        assert_eq!(data.edition, "Standard");
        assert_eq!(data.standard_airports.len(), 30);
        assert_eq!(data.deluxe_airports.len(), 5);
        assert_eq!(data.premium_deluxe_airports.len(), 5);
        assert_eq!(data.airports.len(), 124);
        let mucl = data.airports.iter().find(|a| a.icao == "MUCL").unwrap();
        assert_eq!(mucl.world_updates.len(), 2);
        assert!(mucl
            .world_updates
            .iter()
            .any(|u| u.starts_with("World Update 13")));
        assert!(mucl
            .world_updates
            .iter()
            .any(|u| u.starts_with("World Update 16")));
        assert!(!data
            .airports
            .iter()
            .any(|a| a.icao == "PAFR" || a.icao == "EGOU"));
        for code in [
            "KGCN", "LEBB", "EDDK", "EDNY", "KCGX", "KFFA", "TNCM", "VHHX",
        ] {
            assert!(
                data.airports.iter().any(|a| a.icao == code),
                "missing {code}"
            );
        }
        let missing: Vec<_> = data
            .airports
            .iter()
            .filter(|a| airports::get(&a.icao).is_none() && (a.lat.is_none() || a.lon.is_none()))
            .map(|a| a.icao.as_str())
            .collect();
        assert!(missing.is_empty(), "missing coordinates for {missing:?}");
    }

    #[test]
    fn only_exact_activated_official_packages_produce_markers() {
        let data = reference();
        let xml = r#"<Packages>
          <Package name="fs24-microsoft-airport-katl-atlanta" active="Activated"/>
          <Package name="fs24-asobo-airport-kdfw-dallas-fort-worth" active="SystemDisabled"/>
          <Package name="fs24-asobo-airport-kswf-stewartintl" active="UserDisabled"/>
          <Package name="fs24-asobo-airport-c53-lowerloon" active="mystery"/>
          <Package name="communityfs24-fake-airport-katl" active="Activated"/>
          <Package name="communityfs20-fake-airport-kdfw" active="Activated"/>
          <Package name="fs24-thirdparty-airport-c53-lowerloon" active="Activated"/>
        </Packages>"#;
        let active = active_packages(xml, &HashSet::new()).unwrap();
        let map = map_from_active(data, &active);
        assert_eq!(map.airports.len(), 1);
        assert_eq!(map.airports[0].icao, "KATL");
    }

    #[test]
    fn verified_reference_packages_produce_all_confirmed_blue_airports() {
        let data = reference();
        let mut xml = String::from("<Packages>");
        for package_id in data.airports.iter().flat_map(|a| &a.package_ids) {
            xml.push_str(&format!(
                "<Package name=\"{package_id}\" active=\"Activated\"/>"
            ));
        }
        xml.push_str("</Packages>");
        let active = active_packages(&xml, &HashSet::new()).unwrap();
        let map = map_from_active(data, &active);
        assert_eq!(map.airports.len(), 124);
        let world_update_memberships: usize = map
            .airports
            .iter()
            .map(|airport| airport.world_updates.len())
            .sum();
        assert_eq!(world_update_memberships, 117);
        assert!(map.airports.iter().all(|a| {
            a.lat.is_finite()
                && a.lon.is_finite()
                && (-90.0..=90.0).contains(&a.lat)
                && (-180.0..=180.0).contains(&a.lon)
        }));
    }

    #[test]
    fn official_id_in_community_location_is_excluded() {
        let data = reference();
        let community = tempdir().unwrap();
        std::fs::create_dir(community.path().join("microsoft-airport-katl-atlanta")).unwrap();
        let names = community_package_names(&[community.path().to_string_lossy().into_owned()]);
        let xml = r#"<Packages><Package name="fs24-microsoft-airport-katl-atlanta" active="Activated"/></Packages>"#;
        let active = active_packages(xml, &names).unwrap();
        let map = map_from_active(data, &active);
        assert!(map.airports.is_empty());
    }
}
