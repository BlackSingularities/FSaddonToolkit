import assert from 'node:assert/strict';
import test from 'node:test';
import { communityPointsWithoutOfficialDuplicates, markerFillColor } from '../ui/map-airports.mjs';

test('official ICAO marker suppresses duplicate Community points only', () => {
  const points = [
    { icao: 'EGLL', packageId: 'community-egll' },
    { icao: 'GB251', packageId: 'community-gb251' },
    { icao: '', packageId: 'community-private-field' },
  ];
  const visible = communityPointsWithoutOfficialDuplicates(points, [{ icao: 'egll' }]);
  assert.deepEqual(visible.map((point) => point.packageId), ['community-gb251', 'community-private-field']);
});

test('official, enabled Community and disabled Community markers keep distinct colors', () => {
  assert.equal(markerFillColor(true, true, '#green', '#gray'), '#3989ff');
  assert.equal(markerFillColor(true, false, '#green', '#gray'), '#green');
  assert.equal(markerFillColor(false, false, '#green', '#gray'), '#gray');
});
