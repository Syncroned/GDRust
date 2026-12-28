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
| Large levels | not benchmarked |
| Writer/round-trip support | low-level serialization only, not container export |

## Geometry Dash versions

| Version | Status |
| --- | --- |
| 2.2 / 2.2091 | canonical target; runtime behavior not yet implemented |
| 2.1 and older | compatibility target only; no behavior implemented |
| pre-2.0 | compatibility target only; no behavior implemented |

## Objects and triggers

Partial gameplay-object support exists for solid rectangles, rectangular/circular hazards, mode/speed/gravity/size portals, classic and extended jump pads/orbs, dash-stop modifiers, spider interaction objects and one oracle-validated unrotated descending floor-slope case. Triggers, rotated/ceiling slopes, teleport/toggle orbs and most advanced 2.2 objects remain unsupported. The inspection CLI can inventory object IDs and common trigger IDs in parsed level data, but inventory is not runtime compatibility.

## Required regression fixtures

Every supplied real level must become a regression fixture. No real user-supplied fixtures are currently present on the VM.
