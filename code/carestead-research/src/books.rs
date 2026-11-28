// SPDX-License-Identifier: Apache-2.0
//! USFM book ids to OSIS book codes, for the 66-book Protestant canon,
//! as the Carestead product stores them.

/// `(USFM id, OSIS code)` in canonical order.
#[rustfmt::skip]
pub const BOOKS: [(&str, &str); 66] = [
    ("GEN", "Gen"),    ("EXO", "Exod"),   ("LEV", "Lev"),    ("NUM", "Num"),
    ("DEU", "Deut"),   ("JOS", "Josh"),   ("JDG", "Judg"),   ("RUT", "Ruth"),
    ("1SA", "1Sam"),   ("2SA", "2Sam"),   ("1KI", "1Kgs"),   ("2KI", "2Kgs"),
    ("1CH", "1Chr"),   ("2CH", "2Chr"),   ("EZR", "Ezra"),   ("NEH", "Neh"),
    ("EST", "Esth"),   ("JOB", "Job"),    ("PSA", "Ps"),     ("PRO", "Prov"),
    ("ECC", "Eccl"),   ("SNG", "Song"),   ("ISA", "Isa"),    ("JER", "Jer"),
    ("LAM", "Lam"),    ("EZK", "Ezek"),   ("DAN", "Dan"),    ("HOS", "Hos"),
    ("JOL", "Joel"),   ("AMO", "Amos"),   ("OBA", "Obad"),   ("JON", "Jonah"),
    ("MIC", "Mic"),    ("NAM", "Nah"),    ("HAB", "Hab"),    ("ZEP", "Zeph"),
    ("HAG", "Hag"),    ("ZEC", "Zech"),   ("MAL", "Mal"),    ("MAT", "Matt"),
    ("MRK", "Mark"),   ("LUK", "Luke"),   ("JHN", "John"),   ("ACT", "Acts"),
    ("ROM", "Rom"),    ("1CO", "1Cor"),   ("2CO", "2Cor"),   ("GAL", "Gal"),
    ("EPH", "Eph"),    ("PHP", "Phil"),   ("COL", "Col"),    ("1TH", "1Thess"),
    ("2TH", "2Thess"), ("1TI", "1Tim"),   ("2TI", "2Tim"),   ("TIT", "Titus"),
    ("PHM", "Phlm"),   ("HEB", "Heb"),    ("JAS", "Jas"),    ("1PE", "1Pet"),
    ("2PE", "2Pet"),   ("1JN", "1John"),  ("2JN", "2John"),  ("3JN", "3John"),
    ("JUD", "Jude"),   ("REV", "Rev"),
];

/// The OSIS code for a USFM book id, or `None` for anything outside the
/// 66-book canon (front matter, glossary, deuterocanon).
pub fn osis_for_usfm(id: &str) -> Option<&'static str> {
    BOOKS.iter().find(|(u, _)| *u == id).map(|(_, o)| *o)
}

/// Position of an OSIS book in canonical order, for sorting.
pub fn canon_index(osis: &str) -> Option<usize> {
    BOOKS.iter().position(|(_, o)| *o == osis)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookups() {
        assert_eq!(osis_for_usfm("JHN"), Some("John"));
        assert_eq!(osis_for_usfm("FRT"), None);
        assert_eq!(canon_index("Gen"), Some(0));
        assert_eq!(canon_index("Rev"), Some(65));
    }
}
