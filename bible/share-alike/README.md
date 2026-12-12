# Bible research: share-alike tier (CC BY-SA 4.0)

**Open, for three sources.** The UBS Dictionary of Biblical Hebrew (SDBH, CC BY-SA
4.0) was admitted on 2026-11-16, for research only. Its three files are
pinned in [`manifest.toml`](manifest.toml) by the sha256 measured at the first
fetch (2026-11-27), after its first track's registration merged. Registrations
live in [`registrations/`](registrations/), numbered `B1`, `B2`, ..., and
result notes in [`results/`](results/). [`catalog.toml`](catalog.toml) lists every track's question, outcome and the
Bible books its evidence is read from, with no figures; add a track's entry when it registers
and update it when its result merges. B1 (parallel lines with SDBH's
fields) ran on 2026-11-27 and failed validation: prose's join to SDBH was
88.3%, under its 90% bar, so its claims are not read. Its two follow-ups
ran the same day on held-out books and also failed validation: B2 (poetry
only) joined 88.7%, under 90%, and B3 (position and Strong's agreed) joined
poetry at 72.4%, under 75%.

ORACC's Assyrian corpora (SAAo with Millard's eponym list SAAS 2, RIAo and
RINAP) were admitted by name on 2026-12-05 and fetched the same day as their
four project JSON archives, pinned in [`manifest.toml`](manifest.toml), plus
the four subproject archives that hold the royal inscriptions' texts (RIAo
ria5, RINAP 1-3), pinned for track
[B4](registrations/B4-assyrian-eponym-dates.md), which reads SAAS 2 and those
four. RINAP 4 and 5 (Esarhaddon, Ashurbanipal) were fetched on 2026-12-11 and
pinned there too, and so were SAAo's SAA 2 (treaties and loyalty oaths),
SAA 8 and SAA 10 (the court scholars' astrological reports and letters) on
2026-12-12; no track reads any of the five yet. One subproject of a fourth
corpus, ATAE's Guzana archive, was admitted by name, fetched and pinned on
2026-12-12; no track reads it, and no other ATAE subproject is admitted. B4 ran on 2026-12-05 and failed validation (manuscript agreement
94.9%, bar 95%); its follow-up
[B5](registrations/B5-assyrian-eponym-dates-split.md) checks each
manuscript family against its own composite, and also failed validation
(List manuscripts 93.8%, Chronicle manuscripts 94.7%, bar 95% each).
[B6](registrations/B6-eponym-pair-variant-audit.md) audited B5's non-adjacent
pairs; it passed validation and showed neither claim (gaps 52 of 64, bar 58;
inversions 12 of 1,064, bar at most 10). ORACC's project web pages state
CC BY-SA 3.0 and each archive's `metadata.json` states CC0; the stricter statement governs here until the
owner rules otherwise.

Qumran-Digital (CC BY-SA 4.0), the Goettingen DFG project's transcriptions,
lemmas and parsings of the Dead Sea Scrolls, was admitted on 2026-12-05 despite
the doubt over the Abegg text it rests on, and fetched the same day as the
Text-Fabric dataset `rdtaylorjr/qumran` at one commit, pinned in
[`manifest.toml`](manifest.toml). No track reads it yet.

When a source is admitted:

* it is added to [`manifest.toml`](manifest.toml) by name, with its licence
  as the publisher states it, its URL and its sha256;
* everything built from it here is CC BY-SA 4.0 and credits it. A source
  under CC BY-SA 3.0 (ORACC's project pages) allows this: section 4(b) of
  that licence lets an adaptation be distributed under a later version with
  the same licence elements;
* a non-commercial (NC) source also needs the licensor's written permission,
  filed in this directory next to the data it covers.

Nothing in this directory is used in any Carestead product, or by anything in
[`../open/`](../open/).
