//! Generated from frozen P0 snapshot category outputs; do not edit by hand.
//! Source SHA-256: b76bad280f4653241a3d563223832c4d28f1ffbd4f1978160cfabeeb924fb550

use std::fmt::Write as _;

use sha2::{Digest, Sha256};

// Match Python json.dumps(..., ensure_ascii=false, separators=(",", ":")):
// no BOM, trailing newline, whitespace, slash escaping, or normalization.
fn canonical_list(words: &[String]) -> String {
    let mut json = String::from("[");
    for (index, word) in words.iter().enumerate() {
        if index != 0 {
            json.push(',');
        }
        json.push('"');
        for character in word.chars() {
            match character {
                '"' => json.push_str("\\\""),
                '\\' => json.push_str("\\\\"),
                '\u{8}' => json.push_str("\\b"),
                '\u{c}' => json.push_str("\\f"),
                '\n' => json.push_str("\\n"),
                '\r' => json.push_str("\\r"),
                '\t' => json.push_str("\\t"),
                '\0'..='\u{1f}' => write!(&mut json, "\\u{:04x}", u32::from(character)).unwrap(),
                _ => json.push(character),
            }
        }
        json.push('"');
    }
    json.push(']');
    json
}

fn assert_complete_list(
    label: &str,
    actual: Vec<String>,
    length: usize,
    sha256: &str,
    head: &[&str],
    tail: &[&str],
) {
    assert_eq!(actual.len(), length, "{label} complete list length");
    assert_eq!(
        format!("{:x}", Sha256::digest(canonical_list(&actual).as_bytes())),
        sha256,
        "{label} complete ordered list digest"
    );
    assert_eq!(
        actual
            .iter()
            .take(head.len())
            .map(String::as_str)
            .collect::<Vec<_>>(),
        head,
        "{label} list head"
    );
    assert_eq!(
        actual
            .iter()
            .skip(actual.len() - tail.len())
            .map(String::as_str)
            .collect::<Vec<_>>(),
        tail,
        "{label} list tail"
    );
    for word in &actual {
        assert!(
            lingose::kind_with_label(word, label).unwrap(),
            "{word}/{label} list member"
        );
    }
}

#[test]
fn p0_snapshot_labels_match_python_configuration_order() {
    assert_eq!(
        lingose::labels().unwrap(),
        &[
            "OXFORD_3000",
            "OXFORD_5000",
            "CET4",
            "CET6",
            "CET4_CET6",
            "IELTS",
            "TEM-4",
            "TEM-8",
            "TOEFL",
            "SAT",
            "GMAT",
            "GRE",
            "BEC",
            "Primary",
            "Junior",
            "Senior",
            "College",
            "COCA_20000",
            "White",
            "Yellow",
            "Green",
            "Blue",
            "Red",
            "Black"
        ]
    );
}

#[test]
fn p0_snapshot_membership_values_and_errors_match_python() {
    assert!(lingose::kind("apple").unwrap(), "snapshot-0007");
    assert!(!lingose::kind("running").unwrap(), "snapshot-0014");
    assert!(lingose::kind("Apple").unwrap(), "snapshot-0021");
    assert!(!lingose::kind("APPLE").unwrap(), "snapshot-0028");
    assert!(lingose::kind("May").unwrap(), "snapshot-0035");
    assert!(lingose::kind("may").unwrap(), "snapshot-0042");
    assert!(!lingose::kind("US").unwrap(), "snapshot-0049");
    assert!(lingose::kind("us").unwrap(), "snapshot-0056");
    assert!(!lingose::kind("iPhone").unwrap(), "snapshot-0063");
    assert!(!lingose::kind("McDonald").unwrap(), "snapshot-0070");
    assert!(lingose::kind("present").unwrap(), "snapshot-0077");
    assert!(lingose::kind("largely").unwrap(), "snapshot-0084");
    assert!(lingose::kind("Marxism").unwrap(), "snapshot-0091");
    assert!(!lingose::kind("has").unwrap(), "snapshot-0098");
    assert!(!lingose::kind("sh").unwrap(), "snapshot-0105");
    assert!(!lingose::kind("unknownwordzz").unwrap(), "snapshot-0112");
    assert!(
        matches!(
            lingose::kind(""),
            Err(lingose::Error::InvalidArgument {
                parameter: "word",
                ..
            })
        ),
        "snapshot-0191"
    );
    assert!(
        matches!(
            lingose::kind(" apple"),
            Err(lingose::Error::InvalidArgument {
                parameter: "word",
                ..
            })
        ),
        "snapshot-0192"
    );
    assert!(
        matches!(
            lingose::kind("apple "),
            Err(lingose::Error::InvalidArgument {
                parameter: "word",
                ..
            })
        ),
        "snapshot-0193"
    );
    assert!(
        matches!(
            lingose::kind("ap\0ple"),
            Err(lingose::Error::InvalidArgument {
                parameter: "word",
                ..
            })
        ),
        "snapshot-0194"
    );
    assert!(
        matches!(
            lingose::kind_with_label("unknownwordzz", "cet4"),
            Err(lingose::Error::InvalidArgument {
                parameter: "label",
                ..
            })
        ),
        "snapshot-0200"
    );
    assert!(
        matches!(
            lingose::kind_with_label("unknownwordzz", "COLLINS"),
            Err(lingose::Error::InvalidArgument {
                parameter: "label",
                ..
            })
        ),
        "snapshot-0202"
    );
    assert!(
        matches!(
            lingose::kind_with_label("unknownwordzz", "Band"),
            Err(lingose::Error::InvalidArgument {
                parameter: "label",
                ..
            })
        ),
        "snapshot-0204"
    );
}

#[test]
fn p0_snapshot_complete_ordered_lists_match_python() {
    assert_complete_list(
        "CET4",
        lingose::kind_list().unwrap(),
        5225,
        "1b916fde40b4013038364c031ac7eb42fd54a230a8db8ad241236addf370b69b",
        &[
            "a", "able", "ability", "disable", "enable", "unable", "ache", "acid", "acre", "act",
        ],
        &[
            "roman",
            "saturday",
            "september",
            "soviet",
            "sunday",
            "thursday",
            "true",
            "tuesday",
            "wednesday",
            "x-ray",
        ],
    );
    assert_complete_list(
        "OXFORD_3000",
        lingose::kind_list_with_label("OXFORD_3000").unwrap(),
        3447,
        "6be66e4bd01b664e0366574cc5a07a0533997c28a0b26a83a7d8efa0675d7390",
        &[
            "a",
            "able",
            "ability",
            "disabled",
            "enable",
            "inability",
            "unable",
            "acid",
            "act",
            "action",
        ],
        &[
            "monday",
            "november",
            "october",
            "saturday",
            "september",
            "sunday",
            "thursday",
            "true",
            "tuesday",
            "wednesday",
        ],
    );
    assert_complete_list(
        "OXFORD_5000",
        lingose::kind_list_with_label("OXFORD_5000").unwrap(),
        5103,
        "49022b3d8ccc3ccf711dad634450c4e89a44d328031e21d11dc8ac47d891bdc1",
        &[
            "a",
            "able",
            "ability",
            "disabled",
            "disability",
            "enable",
            "inability",
            "unable",
            "acid",
            "acre",
        ],
        &[
            "monday",
            "november",
            "october",
            "saturday",
            "september",
            "sunday",
            "thursday",
            "true",
            "tuesday",
            "wednesday",
        ],
    );
    assert_complete_list(
        "CET4",
        lingose::kind_list_with_label("CET4").unwrap(),
        5225,
        "1b916fde40b4013038364c031ac7eb42fd54a230a8db8ad241236addf370b69b",
        &[
            "a", "able", "ability", "disable", "enable", "unable", "ache", "acid", "acre", "act",
        ],
        &[
            "roman",
            "saturday",
            "september",
            "soviet",
            "sunday",
            "thursday",
            "true",
            "tuesday",
            "wednesday",
            "x-ray",
        ],
    );
    assert_complete_list(
        "CET6",
        lingose::kind_list_with_label("CET6").unwrap(),
        7232,
        "dc12c8aea99149a247586533db41849dcb455bfbf493276c9953cdc0ec5ef78e",
        &[
            "a", "able", "ability", "disable", "enable", "unable", "ache", "acid", "acre", "act",
        ],
        &[
            "september",
            "soviet",
            "sunday",
            "thanksgiving",
            "thursday",
            "true",
            "tuesday",
            "venus",
            "wednesday",
            "x-ray",
        ],
    );
    assert_complete_list(
        "CET4_CET6",
        lingose::kind_list_with_label("CET4_CET6").unwrap(),
        7994,
        "96a999cefda731cbbdfa79a72f7e8cdf3992e5b9de2b08322eb26fea23d12226",
        &[
            "a",
            "an",
            "able",
            "ability",
            "disable",
            "disabled",
            "disability",
            "enable",
            "ace",
            "ache",
        ],
        &[
            "october",
            "saturday",
            "september",
            "sunday",
            "thanksgiving",
            "thursday",
            "true",
            "tuesday",
            "wednesday",
            "x-ray",
        ],
    );
    assert_complete_list(
        "IELTS",
        lingose::kind_list_with_label("IELTS").unwrap(),
        5254,
        "8edf346098994e2d8ae55af3017ba744b86f423801903711cadeeaee6cce0443",
        &[
            "ability",
            "disable",
            "enable",
            "exacerbate",
            "acid",
            "acoustic",
            "acrobat",
            "acrobatic",
            "activate",
            "actual",
        ],
        &[
            "beyond",
            "zeal",
            "zest",
            "zone",
            "zoology",
            "zoological",
            "enzyme",
            "catholic",
            "christian",
            "mercury",
        ],
    );
    assert_complete_list(
        "TEM-4",
        lingose::kind_list_with_label("TEM-4").unwrap(),
        8795,
        "a162fd7494a6c4766cdae28aec61219c10c6a645c8802cec3117e401c6de9fcc",
        &[
            "an",
            "abbey",
            "abdomen",
            "able",
            "ability",
            "disable",
            "disability",
            "enable",
            "inability",
            "unable",
        ],
        &[
            "september",
            "soviet",
            "sunday",
            "thanksgiving",
            "thursday",
            "true",
            "tuesday",
            "venus",
            "wednesday",
            "x-ray",
        ],
    );
    assert_complete_list(
        "TEM-8",
        lingose::kind_list_with_label("TEM-8").unwrap(),
        12952,
        "4306235be18b6614e0881e19e435b3daf06ee182548fd7d306d2c109cf7f1f56",
        &[
            "a",
            "an",
            "abacus",
            "abbey",
            "abbot",
            "abdomen",
            "abdominal",
            "able",
            "ability",
            "ably",
        ],
        &[
            "september",
            "soviet",
            "sunday",
            "thanksgiving",
            "thursday",
            "true",
            "tuesday",
            "venus",
            "wednesday",
            "x-ray",
        ],
    );
    assert_complete_list(
        "TOEFL",
        lingose::kind_list_with_label("TOEFL").unwrap(),
        11246,
        "036c96f13985afa53bab03926a57989f7ed838f13bc381e7f9905d1af3c802a9",
        &[
            "abalone",
            "abbey",
            "able",
            "ability",
            "disability",
            "enable",
            "inability",
            "unable",
            "abysmal",
            "acetate",
        ],
        &[
            "miss",
            "november",
            "october",
            "roman",
            "saturday",
            "saturn",
            "september",
            "soviet",
            "venus",
            "x-ray",
        ],
    );
    assert_complete_list(
        "SAT",
        lingose::kind_list_with_label("SAT").unwrap(),
        4437,
        "a47b684d485164ea96a0fe9cefb5b71cd926a1fa7e2ed169e82760c1ae318b04",
        &[
            "abbess",
            "abbey",
            "abdomen",
            "abdominal",
            "abyss",
            "acerbic",
            "acerbity",
            "exacerbate",
            "acid",
            "acidify",
        ],
        &[
            "zeal", "zealot", "zealous", "zenith", "zephyr", "zero", "zest", "enzyme", "august",
            "x-ray",
        ],
    );
    assert_complete_list(
        "GMAT",
        lingose::kind_list_with_label("GMAT").unwrap(),
        3300,
        "9b03a10c488b9e71cebc5460b15660415a99a3e674c51da142a5cc02d1d75022",
        &[
            "disability",
            "inability",
            "exacerbate",
            "acidity",
            "acoustic",
            "acoustical",
            "acreage",
            "activate",
            "activism",
            "activist",
        ],
        &[
            "underwrite",
            "underwriter",
            "yard",
            "yeast",
            "yen",
            "yield",
            "nonzero",
            "paleozoologist",
            "enzyme",
            "catholic",
        ],
    );
    assert_complete_list(
        "GRE",
        lingose::kind_list_with_label("GRE").unwrap(),
        10952,
        "5a9ac412b254971fccb3b61172cc6463234cfaa355209331e4d1b579283dba74",
        &[
            "abacus",
            "abdomen",
            "abecedarian",
            "absinth",
            "abyss",
            "abysmal",
            "acerbic",
            "acerbity",
            "exacerbate",
            "coacervate",
        ],
        &[
            "zone",
            "protozoan",
            "zoom",
            "zoster",
            "zygote",
            "enzyme",
            "august",
            "bible",
            "catholic",
            "n",
        ],
    );
    assert_complete_list(
        "BEC",
        lingose::kind_list_with_label("BEC").unwrap(),
        2814,
        "b5cea101609893c8052e2243dc6f1180b4588d586e199fa39710bd44bad3a10a",
        &[
            "able", "ability", "enable", "act", "acting", "action", "actual", "activity",
            "actually", "actuals",
        ],
        &[
            "wreckage",
            "wrestle",
            "writ",
            "write-off",
            "copywriter",
            "yearly",
            "yen",
            "yield",
            "zero",
            "false",
        ],
    );
    assert_complete_list(
        "Primary",
        lingose::kind_list_with_label("Primary").unwrap(),
        847,
        "020241b99d640de6d0ace26dbf93a97577a2e6a817380aa5d3b5c1bf51e9904f",
        &[
            "a",
            "an",
            "active",
            "after",
            "afternoon",
            "Alaska",
            "all",
            "also",
            "a.m.",
            "and",
        ],
        &[
            "monday",
            "november",
            "october",
            "saturday",
            "september",
            "sunday",
            "thanksgiving",
            "thursday",
            "tuesday",
            "wednesday",
        ],
    );
    assert_complete_list(
        "Junior",
        lingose::kind_list_with_label("Junior").unwrap(),
        2876,
        "70aef8cdc5bc1549b5ec65ea3d90418424498830c6483021f273df0241a218f9",
        &[
            "a", "an", "able", "ability", "disabled", "unable", "ache", "act", "action", "active",
        ],
        &[
            "october",
            "saturday",
            "september",
            "sunday",
            "thanksgiving",
            "thursday",
            "true",
            "tuesday",
            "wednesday",
            "x-ray",
        ],
    );
    assert_complete_list(
        "Senior",
        lingose::kind_list_with_label("Senior").unwrap(),
        4334,
        "4aa898793615b2372acaa1ccb72521b11c797f712f4c011cd74dc61d36a3da45",
        &[
            "a",
            "an",
            "able",
            "ability",
            "disabled",
            "disability",
            "unable",
            "ache",
            "acid",
            "acre",
        ],
        &[
            "october",
            "saturday",
            "september",
            "sunday",
            "thanksgiving",
            "thursday",
            "true",
            "tuesday",
            "wednesday",
            "x-ray",
        ],
    );
    assert_complete_list(
        "College",
        lingose::kind_list_with_label("College").unwrap(),
        7874,
        "b73bebb1ffc8691708aeccc7a9ffdfe9298be2357c9d72e636bbaf7a0cc9d08c",
        &[
            "a",
            "an",
            "abacus",
            "abdomen",
            "able",
            "ability",
            "disable",
            "disabled",
            "disability",
            "enable",
        ],
        &[
            "saturday",
            "september",
            "sunday",
            "thanksgiving",
            "thursday",
            "true",
            "tuesday",
            "venus",
            "wednesday",
            "x-ray",
        ],
    );
    assert_complete_list(
        "COCA_20000",
        lingose::kind_list_with_label("COCA_20000").unwrap(),
        16840,
        "fc4c546de18d436a5fe549aaf8ff77a83dcc84e41743055cb02d641d1b7f0c5a",
        &[
            "a",
            "abdomen",
            "abdominal",
            "able",
            "ability",
            "disable",
            "disabled",
            "disability",
            "enable",
            "inability",
        ],
        &[
            "marxist",
            "mercury",
            "miss",
            "mister",
            "negro",
            "roman",
            "soviet",
            "thanksgiving",
            "true",
            "x-ray",
        ],
    );
    assert_complete_list(
        "White",
        lingose::kind_list_with_label("White").unwrap(),
        847,
        "020241b99d640de6d0ace26dbf93a97577a2e6a817380aa5d3b5c1bf51e9904f",
        &[
            "a",
            "an",
            "active",
            "after",
            "afternoon",
            "Alaska",
            "all",
            "also",
            "a.m.",
            "and",
        ],
        &[
            "monday",
            "november",
            "october",
            "saturday",
            "september",
            "sunday",
            "thanksgiving",
            "thursday",
            "tuesday",
            "wednesday",
        ],
    );
    assert_complete_list(
        "Yellow",
        lingose::kind_list_with_label("Yellow").unwrap(),
        2876,
        "70aef8cdc5bc1549b5ec65ea3d90418424498830c6483021f273df0241a218f9",
        &[
            "a", "an", "able", "ability", "disabled", "unable", "ache", "act", "action", "active",
        ],
        &[
            "october",
            "saturday",
            "september",
            "sunday",
            "thanksgiving",
            "thursday",
            "true",
            "tuesday",
            "wednesday",
            "x-ray",
        ],
    );
    assert_complete_list(
        "Green",
        lingose::kind_list_with_label("Green").unwrap(),
        6473,
        "88ddbcdb34615cb0453a2b92349abd31db16f146bb02f6bc796404d6708837b9",
        &[
            "a",
            "an",
            "able",
            "ability",
            "disable",
            "disabled",
            "disability",
            "enable",
            "inability",
            "unable",
        ],
        &[
            "saturday",
            "september",
            "soviet",
            "sunday",
            "thanksgiving",
            "thursday",
            "true",
            "tuesday",
            "wednesday",
            "x-ray",
        ],
    );
    assert_complete_list(
        "Blue",
        lingose::kind_list_with_label("Blue").unwrap(),
        9622,
        "339e5deba542c4763ff1356002f2887c68ead44b28a49a9738259fa9f0871b40",
        &[
            "a",
            "an",
            "abacus",
            "abdomen",
            "able",
            "ability",
            "disable",
            "disabled",
            "disability",
            "enable",
        ],
        &[
            "september",
            "soviet",
            "sunday",
            "thanksgiving",
            "thursday",
            "true",
            "tuesday",
            "venus",
            "wednesday",
            "x-ray",
        ],
    );
    assert_complete_list(
        "Red",
        lingose::kind_list_with_label("Red").unwrap(),
        22999,
        "e2f8f109d058d0ecd4c6cd187227c65e2d39aaea83a80b1b4d1a7b97790c9ad2",
        &[
            "a",
            "an",
            "abacus",
            "abalone",
            "abbess",
            "abbey",
            "abbot",
            "abdomen",
            "abdominal",
            "abecedarian",
        ],
        &[
            "september",
            "soviet",
            "sunday",
            "thanksgiving",
            "thursday",
            "true",
            "tuesday",
            "venus",
            "wednesday",
            "x-ray",
        ],
    );
    assert_complete_list(
        "Black",
        lingose::kind_list_with_label("Black").unwrap(),
        45420,
        "f71afae231ee0861b1cab4d1817bccbe39fb8d7934e6ac5107beb7eec647e681",
        &[
            "a", "an", "abs", "abacus", "abalone", "abbe", "abbess", "abbey", "abbot", "abdomen",
        ],
        &[
            "september",
            "soviet",
            "sunday",
            "thanksgiving",
            "thursday",
            "true",
            "tuesday",
            "venus",
            "wednesday",
            "x-ray",
        ],
    );
}

#[test]
fn p0_snapshot_invalid_list_labels_match_python() {
    assert!(
        matches!(
            lingose::kind_list_with_label("cet4"),
            Err(lingose::Error::InvalidArgument {
                parameter: "label",
                ..
            })
        ),
        "snapshot-0201"
    );
    assert!(
        matches!(
            lingose::kind_list_with_label("COLLINS"),
            Err(lingose::Error::InvalidArgument {
                parameter: "label",
                ..
            })
        ),
        "snapshot-0203"
    );
    assert!(
        matches!(
            lingose::kind_list_with_label("Band"),
            Err(lingose::Error::InvalidArgument {
                parameter: "label",
                ..
            })
        ),
        "snapshot-0205"
    );
}

#[test]
fn canonical_list_serializer_matches_independent_python_json_fixtures() {
    assert_eq!(canonical_list(&[]), "[]");
    assert_eq!(canonical_list(&[String::from("")]), "[\"\"]");
    assert_eq!(
        canonical_list(&[
            String::from("\"\\/\u{8}\u{c}\n\r\t\0\u{1}\u{b}\u{1f}"),
            String::from("\u{7f}\u{85}\u{2028}\u{2029} \u{e9} e\u{301} \u{1f600}")
        ]),
        "[\"\\\"\\\\/\\b\\f\\n\\r\\t\\u0000\\u0001\\u000b\\u001f\",\"\u{7f}\u{85}\u{2028}\u{2029} \u{e9} e\u{301} \u{1f600}\"]"
    );
}
