//! Batch production inputs: CSV vocabulary lists and bulk image matching.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::instantiate::DataRow;
use crate::{ProjectError, Result};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CsvImport {
    /// Normalized column names (lower-case, `snake_case`).
    pub columns: Vec<String>,
    pub rows: Vec<BTreeMap<String, String>>,
    pub warnings: Vec<String>,
}

/// Normalizes a header: trims, lower-cases, spaces/dashes → underscores,
/// and maps common synonyms onto the well-known field names.
#[must_use]
pub fn normalize_header(raw: &str) -> String {
    let h: String = raw
        .trim()
        .trim_start_matches('\u{feff}')
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '_' })
        .collect();
    match h.trim_matches('_') {
        "img" | "photo" | "picture" | "file" | "image_file" | "filename" => "image".to_owned(),
        "ipa" | "phonetic" | "phonetics" | "pron" => "pronunciation".to_owned(),
        "meaning" | "description" | "desc" => "definition".to_owned(),
        "term" | "vocabulary" | "answer" => "word".to_owned(),
        other => other.to_owned(),
    }
}

/// Parses a vocabulary CSV. Rows without any value are skipped; ragged
/// rows are accepted with a warning.
pub fn parse_csv(text: &str) -> Result<CsvImport> {
    let mut reader = csv::ReaderBuilder::new().flexible(true).trim(csv::Trim::All).from_reader(text.as_bytes());
    let columns: Vec<String> =
        reader.headers().map_err(|e| ProjectError::Csv(e.to_string()))?.iter().map(normalize_header).collect();
    let mut warnings = Vec::new();
    if !columns.iter().any(|c| c == "word") {
        warnings.push("No “word” column found; scenes will show empty answers.".to_owned());
    }
    let mut rows = Vec::new();
    for (line, record) in reader.records().enumerate() {
        let record = record.map_err(|e| ProjectError::Csv(format!("row {}: {e}", line + 2)))?;
        if record.iter().all(str::is_empty) {
            continue;
        }
        if record.len() != columns.len() {
            warnings.push(format!("Row {} has {} values, expected {}", line + 2, record.len(), columns.len()));
        }
        let row: BTreeMap<String, String> =
            columns.iter().zip(record.iter()).filter(|(_, v)| !v.is_empty()).map(|(k, v)| (k.clone(), v.to_owned())).collect();
        rows.push(row);
    }
    if rows.is_empty() {
        warnings.push("The CSV file contains no data rows.".to_owned());
    }
    Ok(CsvImport { columns, rows, warnings })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum MatchMethod {
    /// File name equals the `image` value (case-insensitive).
    FileName,
    /// File stem equals the `image` value's stem.
    Stem,
    /// No `image` value; file stem matches the slugified `word`.
    Word,
    Unmatched,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ImageMatch {
    pub row: u32,
    pub requested: String,
    /// Absolute path of the matched image.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub matched: Option<String>,
    pub method: MatchMethod,
}

fn stem(s: &str) -> String {
    let name = s.rsplit(['/', '\\']).next().unwrap_or(s);
    name.rsplit_once('.').map_or(name, |(st, _)| st).to_lowercase()
}

fn slug(s: &str) -> String {
    s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect()
}

/// Matches each row to one of the `candidates` image files.
#[must_use]
pub fn match_images(rows: &[DataRow], candidates: &[PathBuf]) -> Vec<ImageMatch> {
    let name_of = |p: &Path| p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    rows.iter()
        .enumerate()
        .map(|(i, row)| {
            let requested = row.get("image").cloned().unwrap_or_default();
            let found = if requested.is_empty() {
                let word = slug(row.get("word").map_or("", String::as_str));
                (!word.is_empty())
                    .then(|| candidates.iter().find(|p| slug(&stem(&name_of(p))) == word))
                    .flatten()
                    .map(|p| (p, MatchMethod::Word))
            } else {
                let wanted_name = requested.rsplit(['/', '\\']).next().unwrap_or(&requested).to_lowercase();
                candidates
                    .iter()
                    .find(|p| name_of(p) == wanted_name)
                    .map(|p| (p, MatchMethod::FileName))
                    .or_else(|| candidates.iter().find(|p| stem(&name_of(p)) == stem(&requested)).map(|p| (p, MatchMethod::Stem)))
            };
            ImageMatch {
                row: u32::try_from(i).unwrap_or(u32::MAX),
                requested,
                matched: found.map(|(p, _)| p.to_string_lossy().into_owned()),
                method: found.map_or(MatchMethod::Unmatched, |(_, m)| m),
            }
        })
        .collect()
}

/// Builds one data row per image file: `word` = title-cased file stem.
#[must_use]
pub fn rows_from_images(images: &[PathBuf]) -> Vec<DataRow> {
    images
        .iter()
        .map(|p| {
            let st = p.file_stem().map(|s| s.to_string_lossy().replace(['_', '-'], " ")).unwrap_or_default();
            let mut chars = st.trim().chars();
            let word = chars.next().map(|c| c.to_uppercase().chain(chars).collect()).unwrap_or_default();
            BTreeMap::from([("word".to_owned(), word), ("image".to_owned(), p.to_string_lossy().into_owned())])
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\u{feff}image,word,pronunciation,definition\n\
        pencil.jpg,Pencil,/ˈpensəl/,A tool for writing\n\
        whistle.jpg,Whistle,/ˈwɪsəl/,\"A device used to make a high-pitched sound\"\n\
        ,,,\n\
        ,Suitcase,/ˈsuːtkeɪs/,A case used for carrying clothes\n";

    #[test]
    fn parses_the_documented_example() {
        let csv = parse_csv(SAMPLE).unwrap();
        assert_eq!(csv.columns, ["image", "word", "pronunciation", "definition"]);
        assert_eq!(csv.rows.len(), 3);
        assert_eq!(csv.rows[0]["pronunciation"], "/ˈpensəl/");
        assert!(!csv.rows[2].contains_key("image"));
        assert!(csv.warnings.is_empty(), "{:?}", csv.warnings);
    }

    #[test]
    fn normalizes_synonym_headers() {
        let csv = parse_csv("Photo,Term,IPA,Meaning\na.png,A,/a/,x\n").unwrap();
        assert_eq!(csv.columns, ["image", "word", "pronunciation", "definition"]);
    }

    #[test]
    fn matches_images_by_name_stem_and_word() {
        let rows = parse_csv(SAMPLE).unwrap().rows;
        let files = vec![PathBuf::from("/in/Pencil.JPG"), PathBuf::from("/in/whistle.png"), PathBuf::from("/in/suit-case.webp")];
        let m = match_images(&rows, &files);
        assert_eq!(m[0].method, MatchMethod::FileName);
        assert_eq!(m[1].method, MatchMethod::Stem);
        assert_eq!(m[2].method, MatchMethod::Word);
        assert_eq!(m[2].matched.as_deref(), Some("/in/suit-case.webp"));
    }

    #[test]
    fn derives_rows_from_image_names() {
        let rows = rows_from_images(&[PathBuf::from("/x/hot_air-balloon.png")]);
        assert_eq!(rows[0]["word"], "Hot air balloon");
    }
}
