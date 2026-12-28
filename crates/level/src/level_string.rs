use base64::Engine as _;
use compact_str::CompactString;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LevelData {
    pub header: LevelHeader,
    pub objects: Vec<LevelObject>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LevelHeader {
    pub raw: String,
    pub fields: Vec<KeyValue>,
    pub dangling_key: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KeyValue {
    pub key: CompactString,
    pub value: CompactString,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LevelObject {
    pub ordinal: usize,
    pub properties: Vec<KeyValue>,
}

impl LevelObject {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.properties
            .iter()
            .find(|property| property.key == key)
            .map(|property| property.value.as_str())
    }

    pub fn id(&self) -> Option<i32> {
        self.get("1").and_then(|value| value.parse().ok())
    }

    pub fn x(&self) -> Option<f32> {
        self.get("2").and_then(|value| value.parse().ok())
    }

    pub fn y(&self) -> Option<f32> {
        self.get("3").and_then(|value| value.parse().ok())
    }

    fn numeric(&self, key: &str) -> Option<f32> {
        self.get(key).and_then(|value| value.parse().ok())
    }

    /// X-axis visual rotation. Geometry Dash 2.2 objects may carry warp rotation keys
    /// 131/132; when either is present, key 131 is the x-axis angle and key 6 is only
    /// the fallback for objects that specify only a y-axis angle in key 132.
    pub fn rotation_degrees(&self) -> f32 {
        let split_rotation = self.get("131").is_some() || self.get("132").is_some();
        if split_rotation {
            self.numeric("131")
                .or_else(|| self.numeric("6"))
                .unwrap_or(0.0)
        } else {
            self.numeric("6").unwrap_or(0.0)
        }
    }

    /// Difference between the y-axis angle key 132 and x-axis angle key 131. Zero is
    /// ordinary rotation; a nonzero value is the 2.2 warp/shear angle. Objects without
    /// split rotation keys have no delta.
    pub fn rotation_delta_degrees(&self) -> f32 {
        if self.get("131").is_none() && self.get("132").is_none() {
            return 0.0;
        }
        let initial = self
            .numeric("131")
            .or_else(|| self.numeric("6"))
            .unwrap_or(0.0);
        let y_axis = self
            .numeric("132")
            .or_else(|| self.numeric("6"))
            .unwrap_or(0.0);
        y_axis - initial
    }

    /// Decode a text object's key31 payload. Geometry Dash stores it as base64url UTF-8.
    pub fn text_content(&self) -> Option<String> {
        let encoded = self.get("31")?;
        let decoded = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .decode(encoded)
            .or_else(|_| base64::engine::general_purpose::URL_SAFE.decode(encoded))
            .ok()?;
        String::from_utf8(decoded).ok()
    }

    pub fn serialize(&self) -> String {
        let mut out = String::new();
        for property in &self.properties {
            if !out.is_empty() {
                out.push(',');
            }
            out.push_str(&property.key);
            out.push(',');
            out.push_str(&property.value);
        }
        out
    }
}

impl LevelHeader {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|field| field.key == key)
            .map(|field| field.value.as_str())
    }

    pub fn serialize(&self) -> String {
        let mut out = String::new();
        for field in &self.fields {
            if !out.is_empty() {
                out.push(',');
            }
            out.push_str(&field.key);
            out.push(',');
            out.push_str(&field.value);
        }
        if let Some(dangling) = &self.dangling_key {
            if !out.is_empty() {
                out.push(',');
            }
            out.push_str(dangling);
        }
        out
    }
}

pub fn parse_key_value_list(text: &str) -> (Vec<KeyValue>, Option<String>) {
    let mut parts = text.split(',');
    let mut fields = Vec::with_capacity(text.bytes().filter(|byte| *byte == b',').count() / 2 + 1);
    while let Some(key) = parts.next() {
        let Some(value) = parts.next() else {
            return (fields, (!key.is_empty()).then(|| key.to_owned()));
        };
        fields.push(KeyValue {
            key: CompactString::from(key),
            value: CompactString::from(value),
        });
    }
    (fields, None)
}

pub fn parse_level_data(raw: &str) -> LevelData {
    let mut segments = raw.split(';');
    let raw_header = segments.next().unwrap_or_default().to_owned();
    let (fields, dangling_key) = parse_key_value_list(&raw_header);
    let header = LevelHeader {
        raw: raw_header,
        fields,
        dangling_key,
    };

    let object_segments: Vec<&str> = segments.filter(|segment| !segment.is_empty()).collect();
    let parse_object = |(ordinal, segment): (usize, &str)| {
        let (properties, dangling_key) = parse_key_value_list(segment);
        let mut properties = properties;
        if let Some(dangling) = dangling_key {
            properties.push(KeyValue {
                key: dangling.into(),
                value: CompactString::new(""),
            });
        }
        LevelObject {
            ordinal,
            properties,
        }
    };
    let objects = if object_segments.len() >= 4096 {
        object_segments
            .par_iter()
            .copied()
            .enumerate()
            .map(parse_object)
            .collect()
    } else {
        object_segments
            .iter()
            .copied()
            .enumerate()
            .map(parse_object)
            .collect()
    };

    LevelData { header, objects }
}

pub fn serialize_level_data(data: &LevelData) -> String {
    let mut out = data.header.serialize();
    for object in &data.objects {
        out.push(';');
        out.push_str(&object.serialize());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_objects_in_order_and_preserves_unknown_properties() {
        let data = parse_level_data("kA6,0,kA7,1;1,1,2,15,3,30,9999,strange;1,8,2,45,3,60");
        assert_eq!(data.header.get("kA7"), Some("1"));
        assert_eq!(data.objects.len(), 2);
        assert_eq!(data.objects[0].id(), Some(1));
        assert_eq!(data.objects[0].get("9999"), Some("strange"));
        assert_eq!(data.objects[1].id(), Some(8));
    }

    #[test]
    fn round_trips_lexical_property_order() {
        let raw = "kA6,0;1,1,2,15.50,3,30.25,57,1.2.3";
        let data = parse_level_data(raw);
        assert_eq!(serialize_level_data(&data), raw);
    }
    #[test]
    fn split_rotation_keys_select_initial_rotation_and_delta() {
        let data = parse_level_data("kA6,0;1,1,2,0,3,0,6,20,131,45,132,90;1,1,2,0,3,0,6,20,132,90;1,1,2,0,3,0,6,20");
        assert_eq!(data.objects[0].rotation_degrees(), 45.0);
        assert_eq!(data.objects[0].rotation_delta_degrees(), 45.0);
        assert_eq!(data.objects[1].rotation_degrees(), 20.0);
        assert_eq!(data.objects[1].rotation_delta_degrees(), 70.0);
        assert_eq!(data.objects[2].rotation_degrees(), 20.0);
        assert_eq!(data.objects[2].rotation_delta_degrees(), 0.0);
    }

    #[test]
    fn decodes_text_object_payload() {
        let data = parse_level_data("kA6,0;1,914,2,0,3,0,31,SGVsbG8");
        assert_eq!(data.objects[0].text_content(), Some("Hello".to_owned()));
    }

    #[test]
    fn parallel_large_parse_preserves_object_order_and_properties() {
        let mut raw = String::from("kA6,0");
        for index in 0..5000 {
            raw.push_str(&format!(";1,{},2,{},3,30", index + 1, index));
        }
        let data = parse_level_data(&raw);
        assert_eq!(data.objects.len(), 5000);
        assert_eq!(data.objects[0].id(), Some(1));
        assert_eq!(data.objects[2500].id(), Some(2501));
        assert_eq!(data.objects[2500].x(), Some(2500.0));
        assert_eq!(data.objects[4999].ordinal, 4999);
    }

}
