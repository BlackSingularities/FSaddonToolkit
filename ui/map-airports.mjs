export function communityPointsWithoutOfficialDuplicates(points, officialAirports) {
  const officialCodes = new Set((officialAirports || []).map((airport) => String(airport.icao || '').toUpperCase()));
  return points.filter((point) => !point.icao || !officialCodes.has(String(point.icao).toUpperCase()));
}

export function markerFillColor(enabled, official, enabledColor, disabledColor) {
  if (official) return '#3989ff';
  return enabled ? enabledColor : disabledColor;
}
