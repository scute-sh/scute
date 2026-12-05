use super::builder::*;
use crate::code_complexity::cognitive::score::score;

mod r1_scope_and_ownership {
    use super::*;

    #[test]
    fn reports_function_without_code_at_zero_under_its_declared_name() {
        let outline = file([function("walk", 3)]);

        let scores = score(&outline);

        assert_eq!(summary(&scores), ["walk @3: 0"]);
    }
}

mod r6_structural_and_nesting_increments {
    use super::*;

    #[test]
    fn charges_conditional_at_depth_zero_one_structural_increment() {
        let outline = file([function("check", 1).body([if_(2)])]);

        let evidence = evidence(&outline);

        assert_eq!(evidence, ["2 R6 structural +1 if"]);
    }

    #[test]
    fn charges_conditional_in_a_branch_a_nesting_increment_naming_that_branch() {
        let outline = file([function("check", 1).body([if_(2).then([if_(3)])])]);

        let evidence = evidence(&outline);

        assert_eq!(
            evidence,
            [
                "2 R6 structural +1 if",
                "3 R6 structural +1 if",
                "3 R6 nesting +1 if (if branch @2)",
            ]
        );
    }
}
