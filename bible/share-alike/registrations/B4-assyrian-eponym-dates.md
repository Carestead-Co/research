# Track B4: the years the Assyrian sources give for Israel's and Judah's contacts with Assyria (assyrian-eponym-dates)

Pre-registered 2026-12-05. After the merge, any change is a dated pre-run
amendment, written before the first run. No amendment may change a rule, a
bar or a claim.

Tier B track 4. The registration, code, run and result note live in this
repository only, under the share-alike tier's firewall: no byte, figure or
fitted value from these sources goes into any Carestead product.

## Why this track

A background answer on the book of Jonah gave these years as background
knowledge, unverified:

* Jeroboam II c. 793-753 or 789-748 BC;
* Samaria taken in 722/721;
* Sennacherib on the throne from 705 and at Nineveh after it;
* Shalmaneser III's battle at Qarqar (853) and Jehu's tribute (841).

Carestead held no Assyrian chronology. Track 3s (in Carestead's own research
catalogue, a lens of track 3; this repository's open reports hold its
predecessor, 3a), the text-internal chronology
solver, takes 853, 841 and 701 BC as fixed anchors and does not measure them.

On 2026-12-05 the owner admitted ORACC's SAAo (including SAAS 2, Millard's
*The Eponyms of the Assyrian Empire 910-612 B.C.*), RIAo and RINAP to this
tier, and ordered the fetch and this track.

## What it would take

**What must be shown.** Each year needs four things:

1. **A continuous year count.** One eponym per year, with no gap and no
   doubled year over the span read.
2. **One external anchor tying the count to the BC calendar.** Here that is
   the solar eclipse in the month Simanu, which the Eponym Chronicle records
   in Bur-Sagale's year and which is identified with 15 June 763 BC.
3. **For each event, a date formula in an Assyrian source**, read by a rule
   fixed in advance:
   * an eponym named with the event;
   * a regnal year (palû) that the king's own sources tie to an eponym;
   * or, failing both, the reign it falls in.
4. **For Kings' own years, Kings' reign lengths.** The Assyrian sources never
   name Jeroboam II. His dates can only come from Kings, held between the
   Assyrian dates of Joash's tribute and Menahem's tribute.

**The counter-readings to account for.**

* **The eclipse anchor.** The identification of the eclipse with 763 BC is
  astronomy this track does not redo. Every year it prints is conditional on
  it. This track leaves that open, and says so in every claim.
* **The edition is not raw data.** The composite list and chronicle are
  Millard's (1994) reconstruction from manuscripts, lemmatised by ORACC.
  ORACC's glosses print his BC years. A count that only re-reads his labels
  proves nothing. So the count ignores every label and gloss year, rebuilds
  the years by counting lines from the eclipse, and checks the edition's own
  manuscripts against the composite (V2). It still cannot catch an error
  shared by Millard and every manuscript.
* **A palû is not an eponym year.** Assyrian scribes counted regnal years and
  campaigns differently from king to king, and the offset of palû 1 from the
  accession year varies. So a palû-dated event is dated only through a
  calibration from that king's own sources (V3). Otherwise it gets the reign
  bracket.
* **Summary inscriptions are not chronological.** A tribute list in a summary
  or stele text may gather several years. Such a list is never dated by its
  position in the text, only by its reign.

**Which obligations this track meets, and which it leaves.**

* **Meets:** 1 (V1, V2) and 3, plus a bracket under 4.
* **Leaves:** 2. The eclipse identification is named, not tested.
* **Also leaves:** the fall of Nineveh in 612. That rests on a Babylonian
  chronicle and on a source held only for private use (Gadd 1923), not on
  this tier's data.

## The data

These five ORACC JSON bundles were fetched 2026-12-05 from
`https://oracc.museum.upenn.edu/json/`. They are pinned in
[`../manifest.toml`](../manifest.toml) by sha256, and each extracted file the
track reads is pinned in `b4-files.tsv` beside the code.

| id | bundle | bytes | sha256 |
|---|---|---|---|
| `oracc-saao-saas2-json` | `saao-saas2.zip` (eponym list, eponym chronicle, 21 manuscripts) | 1540914 | `ed724a8fd80dcb8d1691e4af6df10d5077360a5df6dffbc51de4adde88d31547` |
| `oracc-riao-ria5-json` | `riao-ria5.zip` (Shalmaneser III to Aššur-nerari V) | 5797230 | `360910d056d94b49c6d37fdbe8e06b8593b9d2011a892e36503c29e7449e933f` |
| `oracc-rinap-rinap1-json` | `rinap-rinap1.zip` (Tiglath-pileser III, Shalmaneser V) | 3331378 | `0c3c9f23002e0fed22b6498a898bb1199968be30760d244fdb8e0c3ed877c124` |
| `oracc-rinap-rinap2-json` | `rinap-rinap2.zip` (Sargon II) | 10716938 | `fc753e90bb736479354bdc80ccf013053585786cd5755e6fc6ef8fd6838cf2b1` |
| `oracc-rinap-rinap3-json` | `rinap-rinap3.zip` (Sennacherib) | 12192081 | `d8041d9c9fdef51402d7470b0b64993545dda65a1838f3a389620d9e548fc98c` |

**Licence, as the publisher states it, in two places that differ.**

* The project web pages say "Content released under a CC BY-SA 3.0 license".
* Each JSON file's own `license` field says "This data is released under the
  CC0 license".

This tier takes the stricter of the two, as the owner's ruling did. The
difference is reported to the owner. Nothing here assumes the CC0 reading.

## Rules, fixed now

**Lines.** A text's lines are its `line-start` nodes in document order. A
line's words are its lemmatised forms, read as citation form (`cf`) and
guide word (`gw`). An unlemmatised sign group counts as a word with no `cf`.

* **No label or gloss year is read anywhere by the count.** That means a line
  label's digits, and any year inside a `gw` (`eponym of the year 853`).
* Labels are used only to tell a sub-line from a line. A label ending in a
  lower-case letter (`744a`) is a sub-line, never a year.
* V1 compares the labels with the count after the count is made.

**R1, the year count.**

* In the composite Eponym List (`Q004243`), a **year line** is a line whose
  label has no letter suffix.
* The anchor is the composite Eponym Chronicle's (`Q007771`) year line that
  holds the lemma `antalû` (eclipse) together with `Šamaš`. Its first
  personal name is the anchor eponym.
* The anchor eponym's line in the List is year 763. Only year lines are
  counted: the n-th year line above the anchor is 763 + n, and the n-th
  below it is 763 - n. A sub-line between two year lines is not counted.
* A name that is eponym more than once takes the occurrence the rule in use
  names; otherwise the one nearest the event's reign.

**R2, eponym-dated events.**

* A line holding `līmu` followed by a personal or royal name dates that line.
* An event line is dated by the **nearest** such line at or before it, if
  that line is at most 25 lines before it. A farther `līmu` line never dates
  it.
* If the name occurs twice in the List, take the earliest occurrence that is
  inside the reign (R4) and not earlier than the text's previous R2 date.

**R3, palû-dated events.**

* An event is in palû n when its own line, or one of the 10 lines before it
  with no other palû numeral in between, carries a numeral just before
  `palû`.
* A numeral is a digit form (`4`, `3-ši` read as 3) or an ordinal citation
  form: `mahrû` 1, `šanû` 2, `šalšu` 3, `rebû` 4, `hamšu` 5, `šeššu` 6, `sebû`
  7, `samānû` 8, `tišû` 9, `ešrû` 10, `ištēnšeret` 11, `šinšeret` 12,
  `šalāšeret` 13, `erbēšeret` 14, `hamiššeret` 15, `šeššeret` 16,
  `sebēšeret` 17, `samānēšret` 18 (the form ORACC's lemmatisation uses; `samānēšeret` is also accepted), `tišēšeret` 19, `ešrā` 20.
* The event is dated only when its king has a calibration.

A **campaign's place** is the first `GN` or `SN` lemma after its date word,
in the same line or the next 10. A place right after `ištu` ("from") is the
starting point, not the target, and is skipped.

A **calibration pair** (n, y) is a campaign that carries palû n in one of the
king's texts and year y in another, matched on its place. The year comes
either:

* by R2, from a line of the king's that holds `līmu` + a name; or
* from a Chronicle year line (with its sub-lines) in the king's reign, whose
  place is the first `GN`/`SN` right after `ana` or `ina`.

Each pair gives the offset y + n. V3 requires every pair of the king to give
the same offset, and then palû n is year offset - n.

**R4, reigns.** Years are BC, so they count down: a larger number is earlier.
The year the throne changes hands belongs to **both** reigns. A king's reign
runs from his accession year down to his successor's accession year,
inclusive at both ends:

* the accession is a Chronicle line, a year line or any sub-line under it,
  with `kussû` + `ašābu` (sat on the throne) naming him. It gives the year
  of its year line;
* or a Chronicle line, again a year line or a sub-line, holds
  `N šattu <king>` (N years) under the year line for year E. The note may
  close his last year or open his successor's first, so it gives the reign
  E + N down to E, which covers both readings;
* a bound neither gives comes from the neighbouring king, in this order:
  * the upper bound is the last year of the previous king's reign by his own
    `N šattu` note;
  * failing that, it is the previous king's last eponym year (he was king
    then, and the throne can have changed hands that year);
  * the lower bound is taken the same way from the next king: his accession
    or the latest reading of the start of his `N šattu` span (E + N - 1,
    which keeps the shared succession year inside this king's bracket), then
    his first eponym year.

* **When more than one of these gives a bound, the widest wins.** The upper
  bound is the largest (earliest) year that any of the king's own accession
  note, his own `N šattu` note, or the previous king's `N šattu` note gives.
  The lower bound is the smallest (latest) year that any of his own
  `N šattu` note, the next king's accession note, or the next king's
  `N šattu` note gives. The eponym-year fallback applies only when none of
  them gives that bound. So a succession year that two notes place a year
  apart is inside both reigns.

  A king's eponym year is a List year line whose name is his RN. A king is
  identified by his RN citation form, which carries his regnal numeral:
  `Salmanu-ašared_III`, `_IV` and `_V` are three kings, never one. Kings are
  ordered by their eponym years.
* Sharing the succession year, and the eponym-year fallback, only ever widen
  a bracket. A fallback bound can sit years inside the true reign. The report
  names, for each event placed by R4, which kind of bound each end came from.
  A claim that is consistent only because of a fallback bound says so.

An event with no R2 or R3 date is placed in its king's reign. A summary
inscription or tribute list is placed by R4 only (see the counter-readings).
**Which events count as one is fixed by the events table below:** E3 and E4
are placed by R4 only. E2 (Jehu) and E5 (Samaria) may use R3, because their
texts include annals that narrate the event under a palû heading. R3's
10-line window can still attach the wrong heading; see the strongest case
against the design.

**R5, an event in several texts.**

* Each text is dated by R2-R4 on its first line naming the event.
* The event's year or range is the span that covers every text's result.
* It is a single year only when every text gives the same year. This can
  only widen a result.

## The events (units)

| # | Event | Source texts (ORACC ids) | Rule |
|---|---|---|---|
| E1 | Ahab of Israel at Qarqar (Ah-abi Sirʾalayu) | RIAo Shalmaneser III 002 (Kurkh), `Q004607` | R2 |
| E2 | Jehu's tribute (Iaua) | every Shalmaneser III text naming him: 008, 010, 012, 016, 088 | R3, else R4 |
| E3 | Joash of Samaria's tribute (Iuʾasu Samerinayu) | Adad-nerari III 07 (Tell al-Rimah) | R4 |
| E4 | Menahem of Samaria's tribute (Menaheme, king of Israel) | every Tiglath-pileser III text naming him: 14, 27, 32, 35, and two without a RINAP number (`Q006329`, `Q006330`), six in all | R4 (summary lists) |
| E5 | Samaria taken (Samerina), as Sargon II claims it | Sargon II 001, 007, 008, 009 | R3 if the text gives a palû and Sargon calibrates, else R4 |
| E6 | Sennacherib's accession | the Chronicle | every line naming Sennacherib with `kussû` + `ašābu` or with `māru` + `šarru` (the son of the king), within 3 lines after a line with `dâku`/`dīku` (killed). E6 is its year line's year when one line matches, and the span covering every match when more than one does (as R5) |
| E7 | Sennacherib's campaign against Hezekiah (Hazaqi-Yau, Ursalimmu) | RINAP 3, every text with a `līmu` date | Sennacherib's accession down to Y1, both included (below) |

**E7's bracket** (BC, so later in time is a smaller number).

* Y1 is the largest R2 year (the earliest in time) of any text naming
  Hazaqi-Yau or Ursalimmu. The campaign happened in Y1 or before it, so its
  year is at least Y1.
* The other end is Sennacherib's accession: R4's upper bound for his reign.
  An earlier campaign text that names neither Hezekiah nor Jerusalem is
  **not** used as a bound: it may report only its own year's campaign, so it
  cannot show the Judah campaign had not happened yet.
* E7 is Sennacherib's accession year down to Y1. It is not dated when no
  text naming Hazaqi-Yau or Ursalimmu carries an R2 date.

## V: validation, read first. If V1 or V2 fails, no claim is read.

* **V1 (continuity and anchor):**
  * the anchor line exists in both the Chronicle and the List;
  * R1's count, made without labels, equals the edition's own label on
    **every** year line of the List;
  * there are no two year lines with one label.

  Bar: 100%.
* **V2 (the manuscripts agree with the composite):** of the 746 candidate
  pairs counted below, the pairs whose two names are both found in the
  composite must be adjacent there, in the same order, for at least 95% of
  them.
* **V3 (calibration, per king):** all of a king's calibration pairs give one
  offset. A king that fails V3, or has no pair, gets R4 for every R3 event.
  That changes no claim's reading rule.

## The claims

Each claim is read only if V1 and V2 pass. Each gets one of four outcomes:

* **confirmed:** the rule gives one year and it is the year below;
* **consistent, not pinned:** the rule gives a range that contains the year;
* **contradicted:** the rule gives a year or range, and the year is outside
  it;
* **not dated:** the rule gives no year and no range (for example, E7 when
  no Judah text is dated). The claim is not read. Not dated is an abstention, never evidence
  against the year.

Every year is conditional on the 763 eclipse.

* **C1:** E1 is 853.
* **C2:** E2 is 841.
* **C3:** E5 includes 722 or 721.
* **C4:** E6 is 705.
* **C5:** E7 includes 701.
* **C6 (Jeroboam II):** Kings has him succeed Joash, after Joash's tribute,
  and die before Menahem's reign. So a reference span S..T (S the earlier
  year, larger in BC) is consistent when S is smaller than E3's largest year
  (his accession can follow some tribute year of Joash) and T is larger than
  E4's smallest year (his death can precede some tribute year of Menahem).
  Both 793-753 and 789-748 are tested. This is a bracket test only: the
  Assyrian sources never name him, so C6 is never "confirmed".

## Descriptive (decides nothing)

* **D1:** Jeroboam II's span from Kings' reign lengths alone (Jehoash 16,
  Jeroboam 41, Zechariah 6 months, Shallum 1 month, Menahem 10; 2 Kings
  13-15), set between E3 and E4 with no co-regency and no accession-year
  rule. It is printed beside both reference spans.
* **D2:** Sennacherib's eponym-dated texts by provenance, earliest and latest
  year per site, and Sargon II's texts by provenance (counts). This is the
  data behind the Jonah answer's "Nineveh became capital under Sennacherib";
  "capital" is not a field these sources code.
* **D3:** each calibration pair, each R2 match, and the list and chronicle
  lines read, printed so a reader can check every rule application.

## Unit count

Counted on the extracted bundles by a script outside this repository. Its
output has sha256
`e17fb2e191c37aa1589c4be1430a1e5146ca4c6f1c9c2b51503d59ffde545a14`; it is saved as
`~/research-assets-tier-b/oracc/b4-unit-count-2026-12-05.txt`.

* **List:** 270 lines in the composite Eponym List, 216 of them beginning
  with a name (the rest broken or sub-lines). **Chronicle:** 194 lines.
* **V2:** 746 candidate adjacent name pairs across the 21 manuscripts, from
  0 to 157 a manuscript. The 95% bar is a share of the pairs whose two
  names are both found in the composite, not of all 746.
* **E1-E7:** 7 events, each with at least one source text:
  * Ahab 1;
  * Jehu 5;
  * Joash 1;
  * Menahem 6;
  * Samaria under Sargon 4;
  * the Chronicle line for E6;
  * Hezekiah 17, of which some carry a `līmu` date.
* **RINAP 3:** 23 of Sennacherib's 261 texts carry a `līmu` line, so E7's
  lower end (Y1) has up to 23 candidate dates.
* **Shalmaneser III:** 12 of 131 texts carry a `līmu` line and 18 a palû
  numeral, the candidates for V3's calibration pairs.

There is no power gate: no claim is a statistical test. Each is a derivation
that either yields a year or range or fails a stated rule.

## Already seen, before this was written

Disclosed in full, because this track was designed after reading the data.

* **ORACC's glosses print Millard's BC years.** While surveying, I saw the
  list labels and glosses for 910-899, 763-744 and the king lines.
* **Chronicle lines seen** for 853, 841 (broken), 763 (the eclipse),
  746-743, 738, 734-732, 727-720 (mostly broken), 719, 709, 705-699, and the
  reign notes 858a, 782a and 823a.
* **The Kurkh lines that date campaigns by eponym**, the palû markers of
  Shalmaneser III 008 and 010, and the Iran Stele's palû markers and Menahem
  lines.
* **Shalmaneser III's campaign lines begin "from Nineveh" (`ištu Ninua`).**
  R3's rule that skips a place after `ištu` was written after seeing that,
  and so was the rule that takes the Chronicle's destination after `ana` or
  `ina` (its lines open with the eponym's own province).
* **Sargon II 001's "rēš šarrūti … Samerinayu" passage**, and that the
  Sargon II 007 display text joins Samaria to his reign's beginning.

So the outcome is largely foreseeable for C1 and C4. The track's value is
that each year is now derived by a stated rule, from a count that does not
read the labels, with the edition's continuity (V1) and manuscript support
(V2) checked. The rules for summary lists (R4) and palû calibration (R3)
were set to the conservative side after seeing the Iran Stele's layout, so
they can only widen a result, never narrow it.

## The strongest case against the design

* **V1 and V2 are close to true by construction.** Millard built the
  composite from these manuscripts and numbered it by years. A pass shows the
  edition is internally consistent and that this track's count reproduces
  it, not that the edition is right.
* **The eclipse identification is the whole of the BC calendar here**, and
  it is untested.
* **R2's 25-line window and R3's 10-line window are guesses.** For E2, a
  palû heading within 10 lines of a Jehu line that belongs to another
  campaign would date it wrongly. R5 then reports a range if the texts
  disagree, and a single year only if every text agrees.
  More generally, both windows are guesses at how far a date formula
  governs a narrative. A different window could change which eponym an event
  gets.
* **The rules are lemma-based.** ORACC's lemmatisation of a broken name could
  be wrong.

## Not shown, whatever happens

* The fall of Nineveh (612).
* Any year before 910 or after the list's last year line.
* Any reading of Kings' theology or of the book of Jonah.

## Pre-run amendment 1 (2026-12-05, written before the first run)

This records how the track is run. It changes no rule, bar or claim.

* **The code:** `code/carestead-research/src/oracc.rs` (reads ORACC's JSON
  as lines of lemmas), `src/b4.rs` (R1-R5, V1-V3, E1-E7, C1-C6, D1-D3) and
  `src/bin/b4.rs`. Its unit tests use synthetic lines only.
* **The command:** `b4 ~/research-assets-tier-b/oracc/2026-12-05`. It checks
  the five bundles against the manifest's sha256, and each of the 802 files
  it reads against `b4-files.tsv`, before reading anything.
* **No rule had been applied to the real data** when this was written.

## Completion (2026-12-05)

**No-answer: the answer was not computed.** The run passed V1 (262 of 262
year lines), then failed V2: 693 of 730 found pairs agreed (94.9%), under
the 95% bar, on the registered 746 candidates. So no claim is read. A first
run's code diverged from the registration in eight places; it was corrected
and re-run with the same outcome (see the result). Result:
[`../results/B4-assyrian-eponym-dates-2026-12-05.md`](../results/B4-assyrian-eponym-dates-2026-12-05.md).
