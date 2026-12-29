# Compatibility

Last updated: 2026-12-28

## Version policy

Geometry Dash 2.2 is canonical. Older versions are secondary compatibility targets and must use isolated version-aware parsing/behavior layers.

## Container support matrix

| Format | Current status | Notes |
| --- | --- | --- |
| `.gmd` | initial implementation | plain shortened-tag plist; synthetic unit coverage only |
| `.gdlvl` | initial implementation | base64url+gzip plist detection; synthetic coverage incomplete |
| `.gmd2` | initial implementation | ZIP `level.data`/`level.meta`; no real fixture yet |
| `.lvl` | initial implementation | zlib/gzip auto-detection; no real fixture yet |
| malformed/incomplete input | partial robustness | safe errors for unrecognized containers; more fuzzing required |

## Level data support matrix

| Area | Status |
| --- | --- |
| Object ordering | preserved by parser |
| Unknown object properties | preserved lexically by parser |
| Unknown metadata keys | preserved lexically by parser |
| Numeric lexical text | preserved in parser representation |
| Version detection | not implemented |
| Large levels | parsed and benchmarked locally | hot large-level package loads are roughly 16-43 ms for 52k-79k-object fixtures on the VM; fixtures remain local-only |
| Writer/round-trip support | low-level serialization only, not container export |

## Geometry Dash versions

| Version | Status |
| --- | --- |
| 2.2 / 2.2091 | canonical target; partial oracle-validated runtime behavior implemented |
| 2.1 and older | compatibility target only; no behavior implemented |
| pre-2.0 | compatibility target only; no behavior implemented |

## Objects and triggers

Partial gameplay-object support exists for solid rectangles, rectangular/circular hazards, mode/speed/gravity/size portals, classic and extended jump pads/orbs, dash-stop modifiers, spider interaction objects and one oracle-validated unrotated descending floor-slope case. Triggers, rotated/ceiling slopes, teleport/toggle orbs and most advanced 2.2 objects remain unsupported. The inspection CLI can inventory object IDs and common trigger IDs in parsed level data, but inventory is not runtime compatibility.

## Required regression fixtures

Every supplied real level must become a regression fixture. Four user-supplied GMDs are present locally under `fixtures/external/` and intentionally excluded from the public repository; no redistributable real-level corpus exists yet.

- Toggle orb1594: collision import, target-group key51 and activate key56 runtime foundation implemented; dynamic grouped movement is synchronized, while oracle validation and dual-player activation remain open.

- Gravity trigger2066: key148 runtime coupling implemented; player1/player2 selector routing and oracle validation remain open.

- End trigger3600 currently implements completion gating only; target-position pull, spawn-ID routing, instant mode and end animation remain unimplemented.
- Collectible type30: foundational physical pickup coupling implemented for ordinary item collectibles; visual destruction and persistence semantics remain incomplete.
