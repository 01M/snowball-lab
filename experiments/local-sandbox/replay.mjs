// Local, deterministic test fixture. No Discord client, network, timers or account.
"use strict";
function check(condition, message) {
  if (!condition) throw new Error(message);
}

// Synthetic game state. Timestamps are virtual; outcomes are fixture inputs.
function replay(initial, actions) {
  const s = { ...initial, lastThrow: null, lastCollect: null };
  let previous = -1;
  const rows = [];
  for (const a of actions) {
    check(Number.isSafeInteger(a.at) && a.at >= 0 && a.at >= previous, "Invalid virtual time");
    previous = a.at;
    let result;
    if (a.kind === "collect") {
      if (s.lastCollect !== null && a.at - s.lastCollect < s.collectCooldown) {
        result = "collect cooldown";
      } else if (s.balls === s.capacity) {
        result = "full";
      } else {
        const gained = Math.min(s.scoop, s.capacity - s.balls);
        s.balls += gained;
        s.collected += gained;
        s.lastCollect = a.at;
        result = "collect +" + gained;
      }
    } else if (a.kind === "throw") {
      if (s.lastThrow !== null && a.at - s.lastThrow < s.throwCooldown) {
        result = "throw cooldown";
      } else if (s.balls === 0) {
        result = "empty";
      } else {
        check(typeof a.hit === "boolean", "Fixture must supply hit or miss");
        s.balls--;
        s.lastThrow = a.at;
        if (a.hit) { s.hits++; s.coins += 10; result = "hit"; }
        else { s.misses++; s.coins += 3; result = "miss"; }
      }
    } else {
      throw new Error("Unknown fixture action");
    }
    check(s.balls >= 0 && s.balls <= s.capacity, "Inventory bounds");
    rows.push({ at: a.at, result, balls: s.balls, coins: s.coins });
  }
  check(s.balls === initial.balls + s.collected - initial.collected
    - (s.hits - initial.hits) - (s.misses - initial.misses), "Inventory conservation");
  check(s.coins === initial.coins + 10 * (s.hits - initial.hits)
    + 3 * (s.misses - initial.misses), "Coin conservation");
  return { state: s, rows };
}

const start = { balls: 2, capacity: 5, scoop: 4, coins: 0, hits: 0,
  misses: 0, collected: 0, throwCooldown: 3, collectCooldown: 18 };
const fixtures = [
  {
    name: "independent cooldowns and boundary conditions",
    initial: start,
    actions: [
      { at: 0, kind: "collect" },
      { at: 1, kind: "throw", hit: true },
      { at: 2, kind: "throw", hit: false },
      { at: 4, kind: "throw", hit: false },
      { at: 17, kind: "collect" },
      { at: 18, kind: "collect" },
    ],
    expected: ["collect +3", "hit", "throw cooldown", "miss", "collect cooldown", "collect +2"],
    final: { balls: 5, coins: 13, hits: 1, misses: 1, collected: 5 },
  },
  {
    name: "empty and full inventory",
    initial: { ...start, balls: 0 },
    actions: [
      { at: 0, kind: "throw", hit: true },
      { at: 5, kind: "collect" },
      { at: 50, kind: "collect" },
      { at: 100, kind: "collect" },
    ],
    expected: ["empty", "collect +4", "collect +1", "full"],
    final: { balls: 5, coins: 0, hits: 0, misses: 0, collected: 5 },
  },
  {
    name: "synthetic replay matching reported totals before upgrades",
    initial: { ...start, balls: 18, capacity: 20, coins: 486, hits: 74,
      misses: 72, collected: 161, collectCooldown: 30 },
    actions: [
      { at: 0, kind: "throw", hit: true },
      { at: 10, kind: "throw", hit: true },
      { at: 20, kind: "collect" },
    ],
    expected: ["hit", "hit", "collect +4"],
    final: { balls: 20, coins: 506, hits: 76, misses: 72, collected: 165 },
  },
];

for (const fixture of fixtures) {
  const result = replay(fixture.initial, fixture.actions);
  check(JSON.stringify(result.rows.map(r => r.result)) === JSON.stringify(fixture.expected),
    fixture.name + ": unexpected responses");
  for (const [k,v] of Object.entries(fixture.final)) {
    check(result.state[k] === v, fixture.name + ": " + k);
  }
  console.log("PASS: " + fixture.name);
}
console.log("PASS: " + fixtures.length + "/" + fixtures.length + " local scenarios");
