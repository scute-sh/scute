use super::builder::*;

mod r1_scope_and_ownership {
    use super::*;

    #[test]
    fn reports_function_without_code_at_zero_under_its_declared_name() {
        let outline = file([function("walk", 3)]);

        assert_scores(&outline, ["walk @3: 0"]);
    }

    #[test]
    fn charges_nobody_for_conditional_outside_every_function_nor_nests_the_function_in_it() {
        let outline = file([if_(1).then([function("trace", 2).body([if_(3)])])]);

        assert_scores(&outline, ["trace @2: 1"]);
    }
}

mod r2_functions_and_levels {
    use super::*;

    #[test]
    fn scores_header_of_scored_function_at_depth_zero() {
        let outline = file([function("f", 1).header([if_(1)])]);

        assert_evidence(&outline, ["1 R6 structural +1 if"]);
    }

    #[test]
    fn nests_code_of_function_inside_another_one_level_deeper_without_reporting_it() {
        let outline = file([function("myMethod2", 377).body([lambda(378).body([if_(379)])])]);

        assert_scores(&outline, ["myMethod2 @377: 2"]);
        assert_evidence(
            &outline,
            [
                "379 R6 structural +1 if",
                "379 R6 nesting +1 if (function body @378)",
            ],
        );
    }

    #[test]
    fn places_header_of_nested_function_at_the_level_around_it() {
        let outline = file([function("f", 1).body([lambda(2).header([if_(2)]).body([if_(3)])])]);

        assert_evidence(
            &outline,
            [
                "2 R6 structural +1 if",
                "3 R6 structural +1 if",
                "3 R6 nesting +1 if (function body @2)",
            ],
        );
    }
}

mod r3_conditional_chains {
    use super::*;

    #[test]
    fn joins_lone_conditional_of_an_else_without_block_to_the_chain_as_else_if() {
        let outline = file([function("f", 1)
            .body([if_(2).else_if(3, if_(3).then([if_(4)]).else_block(5, [if_(6)]))])]);

        assert_evidence(
            &outline,
            [
                "2 R6 structural +1 if",
                "3 R7 hybrid +1 else if",
                "4 R6 structural +1 if",
                "4 R6 nesting +1 if (else-if branch @3)",
                "5 R7 hybrid +1 else",
                "6 R6 structural +1 if",
                "6 R6 nesting +1 if (else branch @5)",
            ],
        );
    }

    #[test]
    fn keeps_conditional_alone_in_an_else_block_nested_in_the_else() {
        let outline = file([function("f", 1).body([if_(2).else_block(3, [if_(4)])])]);

        assert_evidence(
            &outline,
            [
                "2 R6 structural +1 if",
                "3 R7 hybrid +1 else",
                "4 R6 structural +1 if",
                "4 R6 nesting +1 if (else branch @3)",
            ],
        );
    }

    #[test]
    fn labels_else_if_spelled_with_one_keyword_by_that_keyword() {
        let outline = file([function("f", 1).body([if_(2).elif(conditional(3, "elif"))])]);

        assert_evidence(&outline, ["2 R6 structural +1 if", "3 R7 hybrid +1 elif"]);
    }

    #[test]
    fn closes_chain_with_else_clause_when_else_holds_one_element_that_is_no_conditional() {
        let outline = file([function("f", 1).body([if_(2).else_(3, [lambda(3).body([if_(4)])])])]);

        assert_evidence(
            &outline,
            [
                "2 R6 structural +1 if",
                "3 R7 hybrid +1 else",
                "4 R6 structural +1 if",
                "4 R6 nesting +2 if (else branch @3 › function body @3)",
            ],
        );
    }
}

mod r5_nesting_chains {
    use super::*;

    #[test]
    fn nests_conditional_in_a_condition_only_as_deep_as_the_structure_it_decides() {
        let outline = file([function("f", 1).body([if_(2).then([if_(3).header([if_(4)])])])]);

        assert_evidence(
            &outline,
            [
                "2 R6 structural +1 if",
                "3 R6 structural +1 if",
                "3 R6 nesting +1 if (if branch @2)",
                "4 R6 structural +1 if",
                "4 R6 nesting +1 if (if branch @2)",
            ],
        );
    }
}

mod r6_structural_and_nesting_increments {
    use super::*;

    #[test]
    fn charges_conditional_at_depth_zero_one_structural_increment() {
        let outline = file([function("check", 1).body([if_(2)])]);

        assert_evidence(&outline, ["2 R6 structural +1 if"]);
    }

    #[test]
    fn charges_conditional_in_a_branch_a_nesting_increment_naming_that_branch() {
        let outline = file([function("check", 1).body([if_(2).then([if_(3)])])]);

        assert_evidence(
            &outline,
            [
                "2 R6 structural +1 if",
                "3 R6 structural +1 if",
                "3 R6 nesting +1 if (if branch @2)",
            ],
        );
    }
}

mod r7_hybrid_increments {
    use super::*;

    #[test]
    fn charges_else_clause_one_hybrid_increment_without_nesting_and_nests_its_branch() {
        let outline =
            file([function("f", 1).body([if_(2).then([if_(3).else_block(4, [if_(5)])])])]);

        assert_evidence(
            &outline,
            [
                "2 R6 structural +1 if",
                "3 R6 structural +1 if",
                "3 R6 nesting +1 if (if branch @2)",
                "4 R7 hybrid +1 else",
                "5 R6 structural +1 if",
                "5 R6 nesting +2 if (if branch @2 › else branch @4)",
            ],
        );
    }
}
