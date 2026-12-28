use std::io::{Cursor, Read};
use std::path::Path;

use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD, URL_SAFE, URL_SAFE_NO_PAD};
use flate2::read::{DeflateDecoder, GzDecoder, ZlibDecoder};

use crate::error::{LevelError, Result};
use crate::level_string::{LevelData, parse_level_data};
use crate::plist::{self, PlistEntry, PlistValue};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContainerFormat {
    /// Plain XML plist, traditionally `.gmd`.
    Gmd,
    /// zlib/gzip-compressed XML plist, historically `.lvl`.
    Lvl,
    /// ZIP package containing `level.data` and `level.meta`.
    Gmd2,
    /// Official 2.209+ export: base64url(gzip(plist XML)).
    Gdlvl,
    /// XML input whose exact container extension is unknown.
    Xml,
}

#[derive(Debug, Clone)]
pub struct LevelPackage {
    pub format: ContainerFormat,
    pub plist_version: Option<String>,
    pub gj_version: Option<String>,
    pub xml: String,
    pub entries: Vec<PlistEntry>,
    pub encoded_level_data: String,
    pub decoded_level_data: String,
    pub level: LevelData,
    pub gmd2_meta: Option<String>,
}

impl LevelPackage {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let bytes = std::fs::read(path)?;
        let extension = path
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or_default();
        Self::from_bytes(&bytes, extension)
    }

    pub fn from_bytes(bytes: &[u8], extension: &str) -> Result<Self> {
        let (format, xml, gmd2_meta) = decode_container(bytes, extension)?;
        let plist_version = xml_attribute(&xml, "version");
        let gj_version = xml_attribute(&xml, "gjver");
        let entries = plist::parse_plist(&xml)?;
        let level_entries = level_entries(&entries);
        let encoded_level_data = plist::entries_get(level_entries, "k4")
            .and_then(PlistValue::text)
            .ok_or(LevelError::MissingLevelData)?
            .to_owned();
        let decoded_level_data = decode_embedded_level_string(&encoded_level_data)?;
        let level = parse_level_data(&decoded_level_data);

        Ok(Self {
            format,
            plist_version,
            gj_version,
            xml,
            entries,
            encoded_level_data,
            decoded_level_data,
            level,
            gmd2_meta,
        })
    }

    pub fn level_entries(&self) -> &[PlistEntry] {
        level_entries(&self.entries)
    }

    pub fn metadata_text(&self, key: &str) -> Option<&str> {
        plist::entries_get(self.level_entries(), key).and_then(PlistValue::text)
    }
}

fn xml_attribute(xml: &str, attribute: &str) -> Option<String> {
    let start = xml.find("<plist")?;
    let end = xml[start..].find('>')? + start;
    let tag = &xml[start..end];
    let needle = format!("{attribute}=\"");
    let value_start = tag.find(&needle)? + needle.len();
    let value_end = tag[value_start..].find('"')? + value_start;
    Some(tag[value_start..value_end].to_owned())
}

pub fn level_entries(entries: &[PlistEntry]) -> &[PlistEntry] {
    if entries.len() == 1
        && entries[0].key == "root"
        && let PlistValue::Dict(inner) = &entries[0].value
    {
        return inner;
    }
    entries
}

fn decode_container(
    bytes: &[u8],
    extension: &str,
) -> Result<(ContainerFormat, String, Option<String>)> {
    if bytes.starts_with(b"PK\x03\x04") || bytes.starts_with(b"PK\x05\x06") {
        return decode_gmd2(bytes);
    }

    if looks_like_compressed(bytes)
        && let Some(xml) = decompress_auto(bytes)
    {
        return Ok((
            if extension.eq_ignore_ascii_case("lvl") {
                ContainerFormat::Lvl
            } else {
                ContainerFormat::Xml
            },
            normalize_xml_bytes(xml)?,
            None,
        ));
    }

    let text = String::from_utf8_lossy(bytes).trim().to_owned();
    if text.starts_with('<') {
        let xml = plist::normalize_gd_xml(text);
        return Ok((
            if extension.eq_ignore_ascii_case("gmd") {
                ContainerFormat::Gmd
            } else {
                ContainerFormat::Xml
            },
            xml,
            None,
        ));
    }

    if let Some(decoded) = decode_base64_text(&text) {
        if let Some(xml_bytes) = decompress_auto(&decoded) {
            return Ok((
                ContainerFormat::Gdlvl,
                normalize_xml_bytes(xml_bytes)?,
                None,
            ));
        }
        if let Ok(xml) = String::from_utf8(decoded)
            && xml.trim_start().starts_with('<')
        {
            return Ok((ContainerFormat::Gdlvl, plist::normalize_gd_xml(xml), None));
        }
    }

    Err(LevelError::UnrecognizedContainer)
}

fn decode_gmd2(bytes: &[u8]) -> Result<(ContainerFormat, String, Option<String>)> {
    let cursor = Cursor::new(bytes);
    let mut archive = zip::ZipArchive::new(cursor)?;

    let mut level_data = Vec::new();
    archive
        .by_name("level.data")
        .map_err(|_| LevelError::MissingGmd2LevelData)?
        .read_to_end(&mut level_data)?;

    let meta = match archive.by_name("level.meta") {
        Ok(mut file) => {
            let mut bytes = Vec::new();
            file.read_to_end(&mut bytes)?;
            Some(String::from_utf8_lossy(&bytes).into_owned())
        }
        Err(_) => None,
    };

    Ok((
        ContainerFormat::Gmd2,
        normalize_xml_bytes(level_data)?,
        meta,
    ))
}

fn normalize_xml_bytes(bytes: Vec<u8>) -> Result<String> {
    Ok(plist::normalize_gd_xml(
        String::from_utf8_lossy(&bytes).into_owned(),
    ))
}

fn looks_like_compressed(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0x1f, 0x8b]) || (bytes.len() > 2 && bytes[0] == 0x78)
}

fn read_decoder(mut decoder: impl Read, capacity: usize) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(capacity);
    decoder.read_to_end(&mut out).ok()?;
    Some(out)
}

fn gzip_output_capacity(bytes: &[u8]) -> usize {
    if bytes.len() < 18 {
        return 0;
    }
    u32::from_le_bytes(bytes[bytes.len() - 4..].try_into().unwrap()) as usize
}

pub fn decompress_auto(bytes: &[u8]) -> Option<Vec<u8>> {
    read_decoder(GzDecoder::new(bytes), gzip_output_capacity(bytes))
        .or_else(|| read_decoder(ZlibDecoder::new(bytes), bytes.len().saturating_mul(4)))
        .or_else(|| read_decoder(DeflateDecoder::new(bytes), bytes.len().saturating_mul(4)))
}

pub fn decode_base64_text(text: &str) -> Option<Vec<u8>> {
    let trimmed = text.trim();
    URL_SAFE_NO_PAD
        .decode(trimmed)
        .or_else(|_| URL_SAFE.decode(trimmed))
        .or_else(|_| STANDARD.decode(trimmed))
        .ok()
}

pub fn decode_embedded_level_string(encoded: &str) -> Result<String> {
    let trimmed = encoded.trim();
    if trimmed.contains(';') && trimmed.contains(',') {
        return Ok(trimmed.to_owned());
    }
    let compressed = decode_base64_text(trimmed).ok_or(LevelError::DecompressionFailed)?;
    let decoded = decompress_auto(&compressed).ok_or(LevelError::DecompressionFailed)?;
    Ok(match String::from_utf8(decoded) {
        Ok(text) => text,
        Err(error) => String::from_utf8_lossy(error.as_bytes()).into_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::Compression;
    use flate2::write::GzEncoder;
    use std::io::Write;

    fn gzip(text: &str) -> Vec<u8> {
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(text.as_bytes()).unwrap();
        encoder.finish().unwrap()
    }

    #[test]
    fn decodes_plain_gmd_and_embedded_level_string() {
        let inner = URL_SAFE_NO_PAD.encode(gzip("kA6,0;1,1,2,15,3,30"));
        let xml = format!(
            r#"<?xml version="1.0"?><plist version="1.0" gjver="2.0"><d><k>k2</k><s>x</s><k>k4</k><s>{inner}</s></d></plist>"#
        );
        let package = LevelPackage::from_bytes(xml.as_bytes(), "gmd").unwrap();
        assert_eq!(package.format, ContainerFormat::Gmd);
        assert_eq!(package.plist_version.as_deref(), Some("1.0"));
        assert_eq!(package.gj_version.as_deref(), Some("2.0"));
        assert_eq!(package.metadata_text("k2"), Some("x"));
        assert_eq!(package.level.objects.len(), 1);
        assert_eq!(package.level.objects[0].x(), Some(15.0));
    }
}
