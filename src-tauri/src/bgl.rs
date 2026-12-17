//! Odczyt lotnisk z plików BGL scenerii (format FSX/P3D/MSFS).
//!
//! Czytamy tylko nagłówek, tablicę sekcji i rekordy lotnisk – bez wczytywania całego pliku,
//! bo pliki terenu potrafią mieć setki megabajtów. Każdy odczytany rekord jest sprawdzany
//! (poprawny identyfikator, współrzędne w zakresie), więc nieznane warianty formatu
//! po prostu nie dają wyników zamiast śmieci.

use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

const MAGIC: u32 = 0x1992_0201;
const SECTION_AIRPORT: u32 = 0x0003;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BglAirport {
    /// Stable internal key. Custom airports use a name/position key, not a made-up ICAO.
    pub id: String,
    pub icao: String,
    pub name: String,
    pub lat: f64,
    pub lon: f64,
}

/// Identyfikator zapisany w bazie 38 (spacja, cyfry, litery), jak w rekordach lotnisk.
pub fn decode_ident(raw: u32) -> Option<String> {
    let mut v = raw >> 5;
    let mut chars = vec![];
    while v > 0 {
        let c = v % 38;
        v /= 38;
        chars.push(match c {
            0 => ' ',
            2..=11 => (b'0' + (c - 2) as u8) as char,
            12..=37 => (b'A' + (c - 12) as u8) as char,
            _ => return None,
        });
    }
    chars.reverse();
    let s: String = chars.into_iter().collect::<String>().trim().to_string();
    let ok = (2..=8).contains(&s.len()) && s.chars().all(|c| c.is_ascii_alphanumeric());
    ok.then_some(s)
}

pub fn lon_of(raw: u32) -> f64 {
    raw as f64 * (360.0 / (3.0 * 268_435_456.0)) - 180.0
}

pub fn lat_of(raw: u32) -> f64 {
    90.0 - raw as f64 * (180.0 / (2.0 * 268_435_456.0))
}

fn u32_at(b: &[u8], o: usize) -> Option<u32> {
    b.get(o..o + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn read_at(f: &mut File, offset: u64, len: usize) -> Option<Vec<u8>> {
    f.seek(SeekFrom::Start(offset)).ok()?;
    let mut buf = vec![0u8; len];
    f.read_exact(&mut buf).ok()?;
    Some(buf)
}

/// Rekordy lotnisk z bloku danych podsekcji.
pub fn parse_airport_records(data: &[u8]) -> Vec<BglAirport> {
    let mut out = vec![];
    let mut o = 0usize;
    while o + 0x30 <= data.len() {
        let size = u32_at(data, o + 2).unwrap_or(0) as usize;
        if size < 0x30 || o + size > data.len() {
            break;
        }
        let lon = u32_at(data, o + 0x0C).map(lon_of);
        let lat = u32_at(data, o + 0x10).map(lat_of);
        let icao = u32_at(data, o + 0x28)
            .and_then(decode_ident)
            .unwrap_or_default();
        let name = airport_name(&data[o..o + size]);
        if let (Some(lon), Some(lat)) = (lon, lat) {
            if (-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon) {
                let lat = (lat * 1e5).round() / 1e5;
                let lon = (lon * 1e5).round() / 1e5;
                if !icao.is_empty() || !name.is_empty() {
                    let id = if icao.is_empty() {
                        format!("custom:{lat:.5}:{lon:.5}:{}", stable_name_part(&name))
                    } else {
                        format!("icao:{icao}")
                    };
                    let airport = BglAirport {
                        id,
                        icao,
                        name,
                        lat,
                        lon,
                    };
                    if let Some(existing) = out.iter_mut().find(|a| same_airport(a, &airport)) {
                        if existing.icao.is_empty() && !airport.icao.is_empty() {
                            *existing = airport;
                        }
                    } else {
                        out.push(airport);
                    }
                }
            }
        }
        o += size;
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}

pub fn same_airport(a: &BglAirport, b: &BglAirport) -> bool {
    a.id == b.id
        || (!a.icao.is_empty() && a.icao == b.icao)
        || (!a.name.is_empty()
            && !b.name.is_empty()
            && stable_name_part(&a.name) == stable_name_part(&b.name)
            && (a.lat - b.lat).abs() <= 1e-5
            && (a.lon - b.lon).abs() <= 1e-5)
}

fn stable_name_part(name: &str) -> String {
    let mut out = String::new();
    let mut separator = false;
    for c in name.chars().flat_map(char::to_lowercase) {
        if c.is_alphanumeric() {
            if separator && !out.is_empty() {
                out.push('-');
            }
            separator = false;
            out.push(c);
        } else {
            separator = true;
        }
    }
    out
}

/// Airport.Name is a child record. Scan for it because MSFS 2024 airport headers
/// can be longer than the legacy 0x38-byte fixed header.
fn airport_name(record: &[u8]) -> String {
    const NAME_CHILD: u16 = 0x0019;
    for offset in 0x38..record.len().saturating_sub(6) {
        if u16::from_le_bytes([record[offset], record[offset + 1]]) != NAME_CHILD {
            continue;
        }
        let Some(size) = u32_at(record, offset + 2).map(|n| n as usize) else {
            continue;
        };
        if size < 6
            || offset
                .checked_add(size)
                .map_or(true, |end| end > record.len())
        {
            continue;
        }
        let raw = record[offset + 6..offset + size]
            .split(|b| *b == 0)
            .next()
            .unwrap_or_default();
        let text = String::from_utf8_lossy(raw).trim().to_string();
        if !text.is_empty() && text.chars().all(|c| !c.is_control()) {
            return text;
        }
    }
    String::new()
}

/// Lotniska zapisane w jednym pliku BGL.
pub fn airports_in(path: &Path) -> Vec<BglAirport> {
    let Ok(mut f) = File::open(path) else {
        return vec![];
    };
    let Some(header) = read_at(&mut f, 0, 0x38) else {
        return vec![];
    };
    if u32_at(&header, 0) != Some(MAGIC) {
        return vec![];
    }
    let file_len = f.metadata().map(|m| m.len()).unwrap_or(0);
    let sections = u32_at(&header, 0x14).unwrap_or(0).min(512) as usize;
    let Some(table) = read_at(&mut f, 0x38, sections * 20) else {
        return vec![];
    };
    let mut out = vec![];
    for i in 0..sections {
        let s = &table[i * 20..i * 20 + 20];
        let (kind, flag) = (u32_at(s, 0).unwrap_or(0), u32_at(s, 4).unwrap_or(0));
        if kind != SECTION_AIRPORT {
            continue;
        }
        let count = u32_at(s, 8).unwrap_or(0).min(4096) as usize;
        let offset = u32_at(s, 12).unwrap_or(0) as u64;
        let entry = (((flag & 0x10000) | 0x40000) >> 0x0E) as usize;
        if entry != 16 && entry != 20 {
            continue;
        }
        let Some(subs) = read_at(&mut f, offset, count * entry) else {
            continue;
        };
        for j in 0..count {
            let e = &subs[j * entry..(j + 1) * entry];
            let base = entry - 12;
            let (data_offset, data_size) = (
                u32_at(e, base + 4).unwrap_or(0) as u64,
                u32_at(e, base + 8).unwrap_or(0) as usize,
            );
            if data_size == 0
                || data_size > 32 * 1024 * 1024
                || data_offset + data_size as u64 > file_len
            {
                continue;
            }
            if let Some(data) = read_at(&mut f, data_offset, data_size) {
                out.extend(parse_airport_records(&data));
            }
        }
    }
    let mut unique: Vec<BglAirport> = vec![];
    for airport in out {
        if let Some(existing) = unique.iter_mut().find(|a| same_airport(a, &airport)) {
            if existing.icao.is_empty() && !airport.icao.is_empty() {
                *existing = airport;
            }
        } else {
            unique.push(airport);
        }
    }
    unique.sort_by(|a, b| a.id.cmp(&b.id));
    unique
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode_ident(s: &str) -> u32 {
        let mut v: u32 = 0;
        for c in s.chars() {
            let d = match c {
                '0'..='9' => c as u32 - '0' as u32 + 2,
                'A'..='Z' => c as u32 - 'A' as u32 + 12,
                _ => 0,
            };
            v = v * 38 + d;
        }
        v << 5
    }

    fn record(icao: &str, lat: f64, lon: f64) -> Vec<u8> {
        let mut r = vec![0u8; 0x38];
        r[0..2].copy_from_slice(&0x003Cu16.to_le_bytes());
        r[2..6].copy_from_slice(&(0x38u32).to_le_bytes());
        let lon_raw = ((lon + 180.0) * (3.0 * 268_435_456.0) / 360.0) as u32;
        let lat_raw = ((90.0 - lat) * (2.0 * 268_435_456.0) / 180.0) as u32;
        r[0x0C..0x10].copy_from_slice(&lon_raw.to_le_bytes());
        r[0x10..0x14].copy_from_slice(&lat_raw.to_le_bytes());
        r[0x28..0x2C].copy_from_slice(&encode_ident(icao).to_le_bytes());
        r
    }

    #[test]
    fn ident_roundtrip() {
        assert_eq!(decode_ident(encode_ident("EPWA")).as_deref(), Some("EPWA"));
        assert_eq!(decode_ident(encode_ident("K00")).as_deref(), Some("K00"));
        assert_eq!(decode_ident(0), None);
    }

    #[test]
    fn full_file() {
        // Nagłówek + jedna sekcja lotnisk + jedna podsekcja (16 bajtów) + dwa rekordy.
        let mut recs = record("EPWA", 52.1657, 20.9671);
        recs.extend(record("EPKK", 50.0777, 19.7848));
        let mut f = vec![0u8; 0x38];
        f[0..4].copy_from_slice(&MAGIC.to_le_bytes());
        f[0x14..0x18].copy_from_slice(&1u32.to_le_bytes());
        let sub_offset = 0x38 + 20;
        let data_offset = sub_offset + 16;
        let mut section = vec![];
        for v in [SECTION_AIRPORT, 0, 1, sub_offset as u32, 16] {
            section.extend(v.to_le_bytes());
        }
        f.extend(section);
        for v in [0u32, 2, data_offset as u32, recs.len() as u32] {
            f.extend(v.to_le_bytes());
        }
        f.extend(recs);
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("apt.bgl");
        std::fs::write(&p, f).unwrap();
        let got = airports_in(&p);
        assert_eq!(got.len(), 2);
        let wa = got.iter().find(|a| a.icao == "EPWA").unwrap();
        assert!((wa.lat - 52.1657).abs() < 1e-3 && (wa.lon - 20.9671).abs() < 1e-3);
    }

    #[test]
    fn water_mask_and_object_bgls_without_airport_sections_are_ignored() {
        let record = record("KMYV", 39.0978, -121.57);
        for filename in ["water_mask.bgl", "modelLib.BGL"] {
            let sub_offset = 0x38 + 20;
            let data_offset = sub_offset + 16;
            let mut file = vec![0u8; 0x38];
            file[0..4].copy_from_slice(&MAGIC.to_le_bytes());
            file[0x14..0x18].copy_from_slice(&1u32.to_le_bytes());
            let mut section = vec![];
            // Valid BGL section structure with a non-airport section type.
            for value in [SECTION_AIRPORT + 1, 0, 1, sub_offset as u32, 16] {
                section.extend(value.to_le_bytes());
            }
            file.extend(section);
            for value in [0u32, 1, data_offset as u32, record.len() as u32] {
                file.extend(value.to_le_bytes());
            }
            file.extend(record.clone());

            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join(filename);
            std::fs::write(&path, file).unwrap();
            assert!(
                airports_in(&path).is_empty(),
                "{filename} has no Airport section"
            );
        }
    }

    #[test]
    fn supplied_gb251_bgl_retains_named_airport_without_icao() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("GB251.bgl");
        std::fs::write(&path, include_bytes!("../tests/fixtures/GB251.bgl")).unwrap();
        let got = airports_in(&path);
        assert_eq!(got.len(), 1);
        let airport = &got[0];
        assert_eq!(airport.icao, "");
        assert_eq!(airport.name, "Chirk Airfield");
        assert_eq!(airport.id, "custom:52.94704:-3.04584:chirk-airfield");
        assert!((airport.lat - 52.94704).abs() < 1e-5);
        assert!((airport.lon + 3.04584).abs() < 1e-5);
    }

    #[test]
    fn duplicate_custom_airports_are_deduplicated_by_stable_id() {
        let name = [
            0x19, 0, 20, 0, 0, 0, b'C', b'h', b'i', b'r', b'k', b' ', b'A', b'i', b'r', b'f', b'i',
            b'e', b'l', b'd',
        ];
        let named_record = || {
            let mut r = record("", 52.94704, -3.04584);
            let size = (r.len() + name.len()) as u32;
            r[2..6].copy_from_slice(&size.to_le_bytes());
            r.extend_from_slice(&name);
            r
        };
        let mut records = named_record();
        records.extend(named_record());
        let got = parse_airport_records(&records);
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].name, "Chirk Airfield");
        assert!(got[0].icao.is_empty());
    }
}
