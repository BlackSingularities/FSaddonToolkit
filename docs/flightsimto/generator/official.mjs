// Oficjalne lotniska do atrapy: lista z official-airports-stage1.json + współrzędne z airports.tsv.gz.
import fs from 'node:fs';
import zlib from 'node:zlib';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const data = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../../src-tauri/data');
export function officialMarkers() {
  const db = new Map();
  for (const line of zlib.gunzipSync(fs.readFileSync(path.join(data, 'airports.tsv.gz'))).toString('utf8').split('\n')) {
    const [icao, , lat, lon, cc] = line.split('\t');
    if (icao) db.set(icao, [+lat, +lon, cc]);
  }
  const src = JSON.parse(fs.readFileSync(path.join(data, 'official-airports-stage1.json'), 'utf8'));
  const airports = src.airports.filter((a) => db.has(a.icao)).map((a) => {
    const [lat, lon] = db.get(a.icao);
    return { icao: a.icao, name: a.name, country: a.country, lat, lon, worldUpdates: a.worldUpdates || [] };
  });
  return { edition: 'Premium Deluxe', standardAirportReferenceCount: src.standardAirportReferenceCount, editionAirportTotal: airports.length, airports };
}
