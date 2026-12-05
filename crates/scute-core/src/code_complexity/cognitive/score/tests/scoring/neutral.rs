//! Neutral code: what earns nothing and opens no level.

use super::super::builder::*;
use super::super::expect::*;

#[test]
fn charges_nothing_for_neutral_code_and_opens_no_level_for_it() {
    let outline = file([function(1, "f").body([try_([block([block([if_(4)])])])])]);

    assert_evidence(&outline, ["4 structural +1 if"]);
}

#[test]
fn scores_parts_a_neutral_construct_claims_as_plain_code() {
    let outline = file([function(1, "f").body([neutral_claiming([if_(2)])])]);

    assert_evidence(&outline, ["2 structural +1 if"]);
}
