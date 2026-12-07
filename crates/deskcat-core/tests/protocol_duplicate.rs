//! `tests/fixtures/duplicate.json`に対するtest。
//!
//! §12が要求するDuplicate replay群を担う。期待値はRust側へ埋め込まず、言語に依存しない
//! JSON fileへ置く。[`DuplicateHistory`]はhostとfirmwareが同じ実装を使うため、
//! firmware側も同じfileで検証できる。
//!
//! 保持件数と保持期間はcaseごとにfixtureが持つ。`PROTO-TBD-005`の値を先取りしない。

use std::time::Duration;

use deskcat_core::protocol::{DuplicateHistory, DuplicatePolicy, Lookup};
use serde::Deserialize;

const DUPLICATE: &str = include_str!("fixtures/duplicate.json");

/// このtestが解釈できるfixture file形式のversion。
const SUPPORTED_FIXTURE_SCHEMA: u32 = 1;

#[derive(Deserialize)]
struct DuplicateDoc {
    fixture_schema: u32,
    cases: Vec<DuplicateCase>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DuplicateCase {
    name: String,
    #[allow(dead_code, reason = "fixtureの意図を人が読むためのfieldである")]
    note: String,
    capacity: usize,
    retention_ms: u64,
    steps: Vec<Step>,
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Step {
    Record {
        id: u32,
        now_ms: u64,
        result: String,
    },
    Lookup {
        id: u32,
        now_ms: u64,
        expect: Expected,
        /// `expect`が`replay`のときだけ持つ。
        result: Option<String>,
    },
    Len {
        expect: usize,
    },
    Clear,
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Expected {
    New,
    Replay,
    Expired,
}

fn duplicate_doc() -> DuplicateDoc {
    let doc: DuplicateDoc = serde_json::from_str(DUPLICATE).expect("duplicate.json parses");
    assert_eq!(
        doc.fixture_schema, SUPPORTED_FIXTURE_SCHEMA,
        "unsupported fixture_schema in duplicate.json"
    );
    doc
}

/// fixtureが空でも成功してしまうtestにしない。
///
/// 下限は、今あるcaseを数えたものである。caseは増えるため上限は設けない。
#[test]
fn duplicate_fixtures_are_not_empty() {
    assert!(
        duplicate_doc().cases.len() >= 8,
        "duplicate fixture cases were removed"
    );
}

#[test]
fn duplicate_fixture_case_names_are_unique() {
    let mut names: Vec<String> = duplicate_doc()
        .cases
        .into_iter()
        .map(|case| case.name)
        .collect();
    names.sort_unstable();
    let before = names.len();
    names.dedup();
    assert_eq!(before, names.len(), "duplicate fixture case name");
}

/// `result`は`replay`の期待にだけ置く。他の期待に置くと、読み手が確かめていない値を
/// 確かめたと誤読するためである。
#[test]
fn duplicate_fixture_lookup_result_is_present_only_for_replay() {
    for case in duplicate_doc().cases {
        for (index, step) in case.steps.iter().enumerate() {
            if let Step::Lookup { expect, result, .. } = step {
                assert_eq!(
                    *expect == Expected::Replay,
                    result.is_some(),
                    "{} step {index}: result must be present exactly when expect is replay",
                    case.name
                );
            }
        }
    }
}

#[test]
fn duplicate_fixtures_hold() {
    for case in duplicate_doc().cases {
        let policy = DuplicatePolicy::new(case.capacity, Duration::from_millis(case.retention_ms))
            .unwrap_or_else(|err| panic!("{}: invalid policy: {err}", case.name));
        let mut history: DuplicateHistory<String> = DuplicateHistory::new(policy);

        for (index, step) in case.steps.into_iter().enumerate() {
            let at = format!("{} step {index}", case.name);
            match step {
                Step::Record { id, now_ms, result } => history.record(id, result, now_ms),
                Step::Lookup {
                    id,
                    now_ms,
                    expect,
                    result,
                } => match (history.lookup(id, now_ms), expect) {
                    (Lookup::New, Expected::New) | (Lookup::Expired, Expected::Expired) => {}
                    (Lookup::Replay(actual), Expected::Replay) => {
                        assert_eq!(Some(actual), result.as_ref(), "{at}: replayed result");
                    }
                    (actual, expected) => {
                        panic!("{at}: expected {expected:?}, got {actual:?}");
                    }
                },
                Step::Len { expect } => assert_eq!(history.len(), expect, "{at}: len"),
                Step::Clear => history.clear(),
            }
        }
    }
}
