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

    #[test]
    fn charges_nobody_for_conditional_outside_every_function_nor_nests_the_function_in_it() {
        let outline = file([if_(1).then([function("trace", 2).body([if_(3)])])]);

        let scores = score(&outline);

        assert_eq!(summary(&scores), ["trace @2: 1"]);
    }
}

mod r2_functions_and_levels {
    use super::*;

    #[test]
    fn scores_header_of_scored_function_at_depth_zero() {
        let outline = file([function("f", 1).header([if_(1)])]);

        let evidence = evidence(&outline);

        assert_eq!(evidence, ["1 R6 structural +1 if"]);
    }

    #[test]
    fn nests_code_of_function_inside_another_one_level_deeper_without_reporting_it() {
        let outline = file([function("myMethod2", 377).body([lambda(378).body([if_(379)])])]);

        let scores = score(&outline);

        assert_eq!(summary(&scores), ["myMethod2 @377: 2"]);
        assert_eq!(
            evidence(&outline),
            [
                "379 R6 structural +1 if",
                "379 R6 nesting +1 if (function body @378)",
            ]
        );
    }

    #[test]
    fn places_header_of_nested_function_at_the_level_around_it() {
        let outline = file([function("f", 1).body([lambda(2).header([if_(2)]).body([if_(3)])])]);

        let evidence = evidence(&outline);

        assert_eq!(
            evidence,
            [
                "2 R6 structural +1 if",
                "3 R6 structural +1 if",
                "3 R6 nesting +1 if (function body @2)",
            ]
        );
    }
}

mod r5_nesting_chains {
    use super::*;

    #[test]
    fn nests_conditional_in_a_condition_only_as_deep_as_the_structure_it_decides() {
        let outline = file([function("f", 1).body([if_(2).then([if_(3).header([if_(4)])])])]);

        let evidence = evidence(&outline);

        assert_eq!(
            evidence,
            [
                "2 R6 structural +1 if",
                "3 R6 structural +1 if",
                "3 R6 nesting +1 if (if branch @2)",
                "4 R6 structural +1 if",
                "4 R6 nesting +1 if (if branch @2)",
            ]
        );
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
