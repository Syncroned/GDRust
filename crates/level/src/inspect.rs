use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::package::LevelPackage;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LevelInspection {
    pub format: String,
    pub plist_version: Option<String>,
    pub gj_version: Option<String>,
    pub metadata_keys: Vec<String>,
    pub header_keys: Vec<String>,
    pub object_count: usize,
    pub object_ids: BTreeMap<i32, usize>,
    pub unknown_object_property_keys: BTreeMap<String, usize>,
    pub trigger_count: usize,
    pub max_x: Option<f32>,
    pub max_y: Option<f32>,
}

pub fn inspect_package(package: &LevelPackage) -> LevelInspection {
    let mut object_ids = BTreeMap::new();
    let mut property_keys = BTreeMap::new();
    let mut max_x = None;
    let mut max_y = None;
    let mut trigger_count = 0;

    for object in &package.level.objects {
        if let Some(id) = object.id() {
            *object_ids.entry(id).or_insert(0) += 1;
            if is_trigger_id(id) {
                trigger_count += 1;
            }
        }
        if let Some(x) = object.x() {
            max_x = Some(max_x.map_or(x, |old: f32| old.max(x)));
        }
        if let Some(y) = object.y() {
            max_y = Some(max_y.map_or(y, |old: f32| old.max(y)));
        }
        for property in &object.properties {
            if !is_common_property(&property.key) {
                *property_keys.entry(property.key.to_string()).or_insert(0) += 1;
            }
        }
    }

    LevelInspection {
        format: format!("{:?}", package.format),
        plist_version: package.plist_version.clone(),
        gj_version: package.gj_version.clone(),
        metadata_keys: package
            .level_entries()
            .iter()
            .map(|entry| entry.key.clone())
            .collect(),
        header_keys: package
            .level
            .header
            .fields
            .iter()
            .map(|field| field.key.to_string())
            .collect(),
        object_count: package.level.objects.len(),
        object_ids,
        unknown_object_property_keys: property_keys,
        trigger_count,
        max_x,
        max_y,
    }
}

fn is_common_property(key: &str) -> bool {
    matches!(
        key,
        "1" | "2"
            | "3"
            | "4"
            | "5"
            | "6"
            | "7"
            | "8"
            | "9"
            | "10"
            | "11"
            | "12"
            | "13"
            | "15"
            | "16"
            | "17"
            | "20"
            | "21"
            | "22"
            | "23"
            | "24"
            | "25"
            | "28"
            | "29"
            | "30"
            | "31"
            | "32"
            | "34"
            | "35"
            | "36"
            | "41"
            | "42"
            | "43"
            | "44"
            | "45"
            | "50"
            | "51"
            | "52"
            | "54"
            | "55"
            | "56"
            | "57"
            | "58"
            | "59"
            | "60"
            | "61"
            | "62"
            | "63"
            | "64"
            | "65"
            | "66"
            | "67"
            | "68"
            | "69"
            | "70"
            | "71"
            | "72"
            | "73"
            | "74"
            | "75"
            | "76"
            | "77"
            | "78"
            | "79"
            | "80"
            | "81"
            | "82"
            | "83"
            | "84"
            | "85"
            | "86"
            | "87"
            | "88"
            | "89"
            | "90"
            | "91"
            | "92"
            | "93"
            | "94"
            | "95"
            | "96"
            | "97"
            | "98"
            | "99"
            | "100"
    )
}

pub fn is_trigger_id(id: i32) -> bool {
    matches!(
        id,
        22 | 23
            | 24
            | 25
            | 26
            | 27
            | 28
            | 29
            | 30
            | 31
            | 32
            | 33
            | 34
            | 104
            | 105
            | 221
            | 717
            | 718
            | 744
            | 899
            | 900
            | 901
            | 915
            | 1006
            | 1007
            | 1049
            | 1268
            | 1346
            | 1347
            | 1520
            | 1585
            | 1595
            | 1611
            | 1612
            | 1613
            | 1615
            | 1616
            | 1811
            | 1812
            | 1814
            | 1815
            | 1816
            | 1817
            | 1818
            | 1819
            | 1912
            | 1913
            | 1914
            | 1915
            | 1916
            | 1917
            | 1931
            | 1932
            | 1934
            | 1935
            | 2015
            | 2016
            | 2062
            | 2066
            | 2067
            | 2068
            | 2899
            | 2900
            | 2901
            | 2903
            | 2904
            | 2905
            | 2907
            | 2909
            | 2910
            | 2911
            | 2912
            | 2913
            | 2914
            | 2915
            | 2916
            | 2917
            | 2919
            | 2920
            | 2921
            | 2922
            | 2923
            | 2924
            | 2925
            | 2999
            | 3006
            | 3007
            | 3008
            | 3009
            | 3010
            | 3011
            | 3012
            | 3013
            | 3014
            | 3015
            | 3016
            | 3017
            | 3018
            | 3019
            | 3020
            | 3021
            | 3022
            | 3023
            | 3024
            | 3029
            | 3030
            | 3031
            | 3033
            | 3600
            | 3602
            | 3603
            | 3604
            | 3605
            | 3606
            | 3607
            | 3608
            | 3609
            | 3612
            | 3613
            | 3614
            | 3615
            | 3617
            | 3618
            | 3619
            | 3620
            | 3640
            | 3641
            | 3642
            | 3643
            | 3655
            | 3660
            | 3661
            | 3662
            | 3663
    )
}
