# Results: track B6, what the eponym manuscripts' non-adjacent pairs are: neither claim shown (C1 gaps 52 of 64, bar 58; C2 inversions 12 of 1,064, bar at most 10) (2026-12-05)

Both validity gates passed, so both claims were read. **Neither is shown.**

* **C1 (the mismatches are gaps):** OMIT + DISPLACE are 52 of the 64
  non-adjacent pairs (81.3%). The bar was 58 (90%). **Not shown.**
* **C2 (the order holds):** INVERT is 12 of the 1,064 found pairs (1.1%). The
  bar was at most 10 (1%). **Not shown.**

A claim that misses its bar is not shown, nothing more: this does not show
that the composite's order is wrong.

Registration: [`../registrations/B6-eponym-pair-variant-audit.md`](../registrations/B6-eponym-pair-variant-audit.md)
(merged as 052b95c). Run: `b6 ~/research-assets-tier-b/oracc/2026-12-05`
at 5887916, with the code registered with B6, unchanged. The run verified all
five bundles and 802 files against their pins. `b6 --count` re-ran first and
reproduced the registered unit count's sha256 (`b2d4a0c9...`). The run's
output is saved outside the repository, with sha256
`4e93fbc25e98ef28d11bdf1d2018d7ffa7b3ac2c1ef35fe7b9ec7565709267f5`.

## The gates

| Gate | Bar | Measured | Result |
|---|---|---|---|
| V0, units equal the registered count | exact | List (830, 817, 51), Chronicle (252, 247, 13) | pass |
| V1, one class per non-adjacent pair | every pair | 64 of 64 | pass |

## The classes

| Class | List | Chronicle | Both |
|---|---|---|---|
| REPEAT | 0 | 0 | 0 |
| OMIT | 5 | 2 | 7 |
| DISPLACE | 34 | 11 | 45 |
| INVERT | 12 | 0 | 12 |
| Total | 51 | 13 | 64 |

* **Every inversion is in the List manuscripts.** The Chronicle
  manuscripts' 13 non-adjacent pairs are all skips.
* **Most skips are DISPLACE**, 45 of 52: at least one skipped name is the
  first name of some line of the same manuscript.
* **Skip sizes (D2)** run from 2 to 209 composite positions. 13 of the 52
  skips are of 2 to 5 positions; 15 are of 50 or more.

The run output lists every pair by manuscript, with its two names, its
class and its gap (D3), for checking against the edition.

## What the pairs look like (descriptive, decides nothing)

These are observations made after reading D3. They are not findings and
were not registered. Any test of them would be a new track, registered
knowing them.

* **The 12 inversions fall into three groups of four.**
  * Four have Šamaš-belu-uṣur as their second name (in A01, A02, A04 and
    A06). In each of those four manuscripts the next pair, from
    Šamaš-belu-uṣur, is a DISPLACE of 142 positions to
    Mannu-ki-Aššur-leʾi. Two readings fit: these copies name an eponym
    whose name or lemma differs from the composite's at that place, or they
    share an order different from the composite's. Neither is tested.
  * Four have a king's name as one of the two names: Adad-nerari III,
    Shalmaneser III (Salmanu-ašared III), and Sennacherib (Sin-ahhe-eriba)
    twice. Each of these kings held the eponymy himself, so the name may
    be the eponym. Whether these are reading effects, homonym or position
    effects, or a real difference of order is not tested.
  * Four have neither: Nergal-šarru-uṣur to Inurta-naṣir, Ilu-ittiya to
    Bel-tarṣi-iluma, Aššur-ilaʾi to Nergal-nirka-daʾʾin, and
    Šamaš-kenu-dugul to Aššur-belu-kaʾʾin.
* **The long DISPLACE skips repeat across manuscripts.** The same 142-, 87-
  and 56-position skips occur in several copies. That fits one reading
  problem met several times, or several copies sharing an order different
  from the composite's, which is what C2 was registered to detect. B6
  cannot tell them apart.

## What this does and does not show

* **The edition's manuscripts are not shown to follow the composite's
  order** by this track's bars. The miss on C2 is 2 pairs over the bar.
  C1 misses by 6.
* **Not shown is not refuted.** B6 reads homonyms in the composite's favour,
  so its inversion count is a lower bound; but it also counts every line's
  first name as its eponym, which may not always be so. The track cannot
  separate those effects from a real difference of order.
* **The Jonah background answer that prompted B4 to B6 is unchanged.** Its
  Assyrian-period BC years stay at the unverified tier.

## Where this leaves the eponym work

B4, B5 and B6 have now read this edition's manuscripts three ways. Each
further track on them is registered knowing every pair above. A track that
would add something new would read the manuscripts' lines by the edition's
own eponym markup, rather than by a line's first name, or test the
composite's order against an independent source (a Babylonian chronicle, or
the eclipse astronomy). That is the owner's call.
