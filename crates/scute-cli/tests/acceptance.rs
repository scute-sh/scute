mod discovery {
    use scute_test_utils::{Interface, Scute, scute_binary};
    use test_case::test_case;

    use Interface::{Cli, Mcp};

    #[test_case(Cli)]
    #[test_case(Mcp)]
    fn lists_commit_message_check(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .list_checks()
            .expect_contains("commit-message");
    }

    #[test_case(Cli)]
    #[test_case(Mcp)]
    fn lists_dependency_freshness_check(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .list_checks()
            .expect_contains("dependency-freshness");
    }

    #[test_case(Cli)]
    #[test_case(Mcp)]
    fn lists_code_similarity_check(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .list_checks()
            .expect_contains("code-similarity");
    }

    #[test_case(Cli)]
    #[test_case(Mcp)]
    fn lists_code_complexity_check(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .list_checks()
            .expect_contains("code-complexity");
    }

    const A_SUPPORTED_LANGUAGE: &str = "TypeScript";

    #[test_case(Cli, "code-complexity")]
    #[test_case(Mcp, "code-complexity")]
    #[test_case(Cli, "code-similarity")]
    #[test_case(Mcp, "code-similarity")]
    fn names_supported_languages_in_code_check_description(interface: Interface, check: &str) {
        Scute::new(scute_binary!(), interface)
            .describe_check(check)
            .expect_mentions(A_SUPPORTED_LANGUAGE);
    }
}

mod commit_message {
    use scute_test_utils::{Interface, Scute, scute_binary};
    use test_case::test_case;

    use Interface::{Cli, CliStdin, Mcp};

    #[test_case(Cli)]
    #[test_case(CliStdin)]
    #[test_case(Mcp)]
    fn valid_message_passes(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .commit_message("feat: add login")
            .run()
            .expect_pass();
    }

    #[test_case(Cli)]
    #[test_case(CliStdin)]
    #[test_case(Mcp)]
    fn invalid_message_fails(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .commit_message("not conventional")
            .run()
            .expect_fail();
    }

    #[test_case(Cli)]
    #[test_case(CliStdin)]
    #[test_case(Mcp)]
    fn invalid_message_shows_subject_line_as_target(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .commit_message("not conventional")
            .run()
            .expect_target("not conventional");
    }

    #[test_case(Cli)]
    #[test_case(CliStdin)]
    #[test_case(Mcp)]
    fn config_types_override_defaults(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .scute_config(
                r"
checks:
  commit-message:
    types: [hotfix]
",
            )
            .commit_message("hotfix: urgent patch")
            .run()
            .expect_pass();
    }

    #[test_case(Cli)]
    #[test_case(CliStdin)]
    #[test_case(Mcp)]
    fn passing_check_omits_evidence(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .commit_message("feat: add login")
            .run()
            .expect_pass()
            .expect_no_findings();
    }
}

mod dependency_freshness {
    use scute_test_utils::{Interface, PackageManager::Cargo, Scute, TestProject, scute_binary};
    use test_case::test_case;

    use Interface::{Cli, Mcp};

    #[test_case(Cli)]
    #[test_case(Mcp)]
    fn fresh_project_passes(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .package_manager(Cargo)
            .dependency_freshness()
            .run()
            .expect_pass();
    }

    #[test_case(Cli)]
    #[test_case(Mcp)]
    fn outdated_deps_fail(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .package_manager(Cargo)
            .dependency("itoa", "=0.4.8")
            .dependency_freshness()
            .run()
            .expect_fail();
    }

    #[test_case(Cli)]
    #[test_case(Mcp)]
    fn nonexistent_path_produces_error(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .dependency_freshness()
            .path("/nonexistent/path")
            .run()
            .expect_error("invalid_target");
    }

    #[test_case(Cli)]
    #[test_case(Mcp)]
    fn non_cargo_dir_produces_error(interface: Interface) {
        let dir = TestProject::empty().build();

        Scute::new(scute_binary!(), interface)
            .dependency_freshness()
            .path(dir.path().to_str().unwrap())
            .run()
            .expect_error("invalid_target");
    }

    #[test_case(Cli)]
    #[test_case(Mcp)]
    fn config_thresholds_override_defaults(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .package_manager(Cargo)
            .dependency("itoa", "=0.4.8")
            .scute_config(
                r"
checks:
  dependency-freshness:
    thresholds:
      fail: 5
",
            )
            .dependency_freshness()
            .run()
            .expect_pass();
    }

    #[test_case(Cli)]
    #[test_case(Mcp)]
    fn dependency_between_warn_and_fail_thresholds_warns(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .package_manager(Cargo)
            .dependency("itoa", "=0.4.8")
            .scute_config(
                r"
checks:
  dependency-freshness:
    thresholds:
      warn: 0
      fail: 5
",
            )
            .dependency_freshness()
            .run()
            .expect_warn();
    }
}

mod code_similarity {
    use scute_test_utils::{Interface, Scute, scute_binary};
    use test_case::test_case;

    use Interface::{Cli, CliStdin, Mcp};

    #[test_case(Cli)]
    #[test_case(CliStdin)]
    #[test_case(Mcp)]
    fn duplicated_code_reports_failure(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .source_file("a.rs", "fn foo(x: i32) -> i32 { x + 1 }")
            .source_file("b.rs", "fn bar(y: i32) -> i32 { y + 1 }")
            .scute_config(
                r"
checks:
  code-similarity:
    thresholds:
      fail: 0
    min-tokens: 5
",
            )
            .code_similarity()
            .run()
            .expect_fail();
    }

    #[test_case(Cli)]
    #[test_case(Mcp)]
    fn project_without_supported_files_reports_nothing_checked(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .source_file("pom.xml", "<project/>")
            .code_similarity()
            .run()
            .expect_nothing_checked();
    }

    #[test_case(Mcp)]
    fn empty_focus_file_list_reports_nothing_checked(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .source_file("a.rs", "fn foo(x: i32) -> i32 { x + 1 }")
            .source_file("b.rs", "fn bar(y: i32) -> i32 { y + 1 }")
            .scute_config(
                r"
checks:
  code-similarity:
    thresholds:
      fail: 0
    min-tokens: 5
",
            )
            .code_similarity()
            .files(&[])
            .run()
            .expect_nothing_checked();
    }

    #[test_case(Cli)]
    #[test_case(Mcp)]
    fn source_dir_without_supported_files_reports_nothing_checked(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .source_file("src/a.rs", "fn foo(x: i32) -> i32 { x + 1 }")
            .source_file("docs/README.md", "# Docs")
            .code_similarity()
            .source_dir("docs")
            .run()
            .expect_nothing_checked();
    }

    #[test_case(Cli)]
    #[test_case(Mcp)]
    fn exclude_patterns_skip_matching_files(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .source_file("a.rs", "fn foo(x: i32) -> i32 { x + 1 }")
            .source_file("b.rs", "fn bar(y: i32) -> i32 { y + 1 }")
            .scute_config(
                r"
checks:
  code-similarity:
    thresholds:
      fail: 0
    min-tokens: 5
    exclude:
      - 'b.rs'
",
            )
            .code_similarity()
            .run()
            .expect_pass();
    }

    #[test_case(Cli)]
    #[test_case(Mcp)]
    fn exclude_patterns_match_from_project_root_when_scanning_a_subdirectory(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .source_file("src/a.rs", "fn foo(x: i32) -> i32 { x + 1 }")
            .source_file("src/b.rs", "fn bar(y: i32) -> i32 { y + 1 }")
            .scute_config(
                r"
checks:
  code-similarity:
    thresholds:
      fail: 0
    min-tokens: 5
    exclude:
      - 'src/b.rs'
",
            )
            .code_similarity()
            .source_dir("src")
            .run()
            .expect_pass();
    }

    #[test_case(Cli)]
    #[test_case(Mcp)]
    fn nonexistent_source_dir_produces_error(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .code_similarity()
            .source_dir("/nonexistent/path")
            .run()
            .expect_error("invalid_target");
    }

    #[test_case(Cli)]
    #[test_case(CliStdin)]
    #[test_case(Mcp)]
    fn focus_file_filters_reported_clones(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .source_file("a.rs", "fn foo(x: i32) -> i32 { x + 1 }")
            .source_file("b.rs", "fn bar(y: i32) -> i32 { y + 1 }")
            .source_file("c.rs", "const A: [i32; 5] = [10, 20, 30, 40, 50];")
            .source_file("d.rs", "const B: [u32; 5] = [60, 70, 80, 90, 100];")
            .scute_config(
                r"
checks:
  code-similarity:
    thresholds:
      fail: 0
    min-tokens: 5
",
            )
            .code_similarity()
            .files(&["a.rs"])
            .run()
            .expect_fail()
            .expect_finding_count(1)
            .expect_target_contains("a.rs");
    }

    #[test_case(Cli)]
    #[test_case(CliStdin)]
    #[test_case(Mcp)]
    fn reports_only_on_supported_files_in_a_mixed_list(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .source_file("a.rs", "fn foo(x: i32) -> i32 { x + 1 }")
            .source_file("b.rs", "fn bar(y: i32) -> i32 { y + 1 }")
            .source_file("pom.xml", "<project/>")
            .scute_config(
                r"
checks:
  code-similarity:
    thresholds:
      fail: 0
    min-tokens: 5
",
            )
            .code_similarity()
            .files(&["a.rs", "pom.xml"])
            .run()
            .expect_fail()
            .expect_finding_count(1)
            .expect_target_contains("a.rs");
    }

    #[test_case(Cli)]
    #[test_case(CliStdin)]
    #[test_case(Mcp)]
    fn missing_focus_file_reports_an_error_next_to_the_other_results(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .source_file("a.rs", "fn foo(x: i32) -> i32 { x + 1 }")
            .source_file("b.rs", "fn bar(y: i32) -> i32 { y + 1 }")
            .scute_config(
                r"
checks:
  code-similarity:
    thresholds:
      fail: 0
    min-tokens: 5
",
            )
            .code_similarity()
            .files(&["a.rs", "gone.rs"])
            .run()
            .expect_finding_count(2)
            .expect_error_finding("gone.rs", "invalid_target");
    }

    #[test_case(Cli)]
    #[test_case(CliStdin)]
    #[test_case(Mcp)]
    fn list_without_supported_files_reports_nothing_checked(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .source_file("a.rs", "fn foo(x: i32) -> i32 { x + 1 }")
            .source_file("b.rs", "fn bar(y: i32) -> i32 { y + 1 }")
            .source_file("README.md", "# Hello")
            .scute_config(
                r"
checks:
  code-similarity:
    thresholds:
      fail: 0
    min-tokens: 5
",
            )
            .code_similarity()
            .files(&["README.md"])
            .run()
            .expect_nothing_checked();
    }
}

mod code_complexity {
    use scute_test_utils::{Interface, Scute, scute_binary};
    use test_case::test_case;

    use Interface::{Cli, CliStdin, Mcp};

    // for: +1, if: +2, if: +3, else: +1 → score 7, 4 contributors (1 nesting at index 1)
    const COMPLEX_SOURCE: &str = r"
fn process(items: &[i32]) -> i32 {
    let mut total = 0;
    for item in items {
        if *item > 0 {
            if *item > 10 {
                total += item;
            } else {
                total -= item;
            }
        }
    }
    total
}
";

    // for-each: +1, if: +2 → score 3, 2 contributors
    const ORDER_SERVICE_JAVA: &str = r"public class OrderService {
    public int countValid(List<Order> orders) {
        int count = 0;
        for (Order order : orders) {
            if (order.isValid()) {
                count++;
            }
        }
        return count;
    }
}
";

    fn complex_function_check(interface: Interface) -> scute_test_utils::CheckResult {
        Scute::new(scute_binary!(), interface)
            .scute_config(
                r"
checks:
  code-complexity:
    thresholds:
      warn: 1
      fail: 10
",
            )
            .source_file("src/complex.rs", COMPLEX_SOURCE)
            .code_complexity()
            .run()
    }

    #[test_case(Cli)]
    #[test_case(CliStdin)]
    #[test_case(Mcp)]
    fn flags_complex_rust_function(interface: Interface) {
        complex_function_check(interface)
            .expect_warn()
            .expect_target_contains("process");
    }

    #[test_case(Cli)]
    #[test_case(Mcp)]
    fn flagged_function_includes_evidence(interface: Interface) {
        complex_function_check(interface)
            .expect_warn()
            .expect_evidence_count(4)
            .expect_evidence_rule(1, "nesting");
    }

    #[test_case(Cli)]
    #[test_case(CliStdin)]
    #[test_case(Mcp)]
    fn simple_rust_function_passes(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .source_file("src/simple.rs", "fn add(a: i32, b: i32) -> i32 { a + b }")
            .code_complexity()
            .run()
            .expect_pass();
    }

    #[test_case(Cli)]
    #[test_case(Mcp)]
    fn project_without_supported_files_reports_nothing_checked(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .source_file("pom.xml", "<project/>")
            .code_complexity()
            .run()
            .expect_nothing_checked();
    }

    #[test_case(Mcp)]
    fn empty_path_list_reports_nothing_checked(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .source_file("src/complex.rs", COMPLEX_SOURCE)
            .code_complexity()
            .paths(&[])
            .run()
            .expect_nothing_checked();
    }

    #[test_case(Cli)]
    #[test_case(CliStdin)]
    #[test_case(Mcp)]
    fn directory_without_supported_files_reports_nothing_checked(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .source_file("src/complex.rs", COMPLEX_SOURCE)
            .source_file("docs/README.md", "# Docs")
            .code_complexity()
            .paths(&["docs"])
            .run()
            .expect_nothing_checked();
    }

    #[test_case(Cli)]
    #[test_case(Mcp)]
    fn config_thresholds_override_defaults(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .source_file("src/complex.rs", COMPLEX_SOURCE)
            .scute_config(
                r"
checks:
  code-complexity:
    thresholds:
      warn: 20
      fail: 30
",
            )
            .code_complexity()
            .run()
            .expect_pass();
    }

    #[test_case(Cli)]
    #[test_case(Mcp)]
    fn exclude_patterns_skip_matching_files(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .source_file("src/complex.rs", COMPLEX_SOURCE)
            .scute_config(
                r"
checks:
  code-complexity:
    thresholds:
      warn: 1
    exclude:
      - 'src/complex.rs'
",
            )
            .code_complexity()
            .run()
            .expect_nothing_checked();
    }

    #[test_case(Cli)]
    #[test_case(Mcp)]
    fn exclude_patterns_match_from_project_root_when_checking_a_directory(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .source_file("src/complex.rs", COMPLEX_SOURCE)
            .scute_config(
                r"
checks:
  code-complexity:
    thresholds:
      warn: 1
    exclude:
      - 'src/complex.rs'
",
            )
            .code_complexity()
            .paths(&["src"])
            .run()
            .expect_nothing_checked();
    }

    #[test_case(Cli)]
    #[test_case(Mcp)]
    fn exclude_patterns_skip_a_file_given_explicitly(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .source_file("src/complex.rs", COMPLEX_SOURCE)
            .scute_config(
                r"
checks:
  code-complexity:
    thresholds:
      warn: 1
    exclude:
      - 'src/complex.rs'
",
            )
            .code_complexity()
            .paths(&["src/complex.rs"])
            .run()
            .expect_nothing_checked();
    }

    #[test_case(Cli)]
    #[test_case(Mcp)]
    fn flags_complex_typescript_function(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .scute_config(
                r"
checks:
  code-complexity:
    thresholds:
      warn: 1
      fail: 10
",
            )
            .source_file(
                "src/complex.ts",
                r"
function process(items: number[]): number {
    let total = 0;
    for (const item of items) {
        if (item > 0) {
            if (item > 10) {
                total += item;
            } else {
                total -= item;
            }
        }
    }
    return total;
}
",
            )
            .code_complexity()
            .run()
            .expect_warn()
            .expect_target_contains("process");
    }

    #[test_case(Cli)]
    #[test_case(CliStdin)]
    #[test_case(Mcp)]
    #[ignore = "Java scoring ships once code-complexity scores every Java construct"]
    fn flags_complex_java_method_in_maven_layout(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .scute_config(
                r"
checks:
  code-complexity:
    thresholds:
      warn: 2
",
            )
            .source_file("src/main/java/shop/OrderService.java", ORDER_SERVICE_JAVA)
            .code_complexity()
            .run()
            .expect_warn()
            .expect_target_contains("src/main/java/shop/OrderService.java:2:countValid")
            .expect_observed(3)
            .expect_evidence_count(2);
    }

    #[test_case(Cli)]
    #[test_case(CliStdin)]
    #[test_case(Mcp)]
    fn skips_java_sources_until_java_scoring_ships(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .source_file("pom.xml", "<project/>")
            .source_file("src/main/java/shop/OrderService.java", ORDER_SERVICE_JAVA)
            .code_complexity()
            .run()
            .expect_nothing_checked();
    }

    #[test_case(Cli)]
    #[test_case(Mcp)]
    fn nonexistent_path_reports_an_error_naming_it(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .code_complexity()
            .paths(&["/nonexistent/path"])
            .run()
            .expect_finding_count(1)
            .expect_error_finding("/nonexistent/path", "invalid_target");
    }

    #[test_case(Cli)]
    #[test_case(CliStdin)]
    #[test_case(Mcp)]
    fn missing_path_reports_an_error_next_to_the_other_results(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .source_file("src/complex.rs", COMPLEX_SOURCE)
            .code_complexity()
            .paths(&["src/complex.rs", "src/gone.rs"])
            .run()
            .expect_finding_count(2)
            .expect_error_finding("gone.rs", "invalid_target");
    }

    #[test_case(Cli)]
    #[test_case(CliStdin)]
    #[test_case(Mcp)]
    fn scores_only_specified_file(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .source_file("src/complex.rs", COMPLEX_SOURCE)
            .source_file("src/simple.rs", "fn add(a: i32, b: i32) -> i32 { a + b }")
            .scute_config(
                r"
checks:
  code-complexity:
    thresholds:
      warn: 1
",
            )
            .code_complexity()
            .paths(&["src/simple.rs"])
            .run()
            .expect_pass();
    }

    #[test_case(Cli)]
    #[test_case(CliStdin)]
    #[test_case(Mcp)]
    fn reports_only_on_supported_files_in_a_mixed_list(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .source_file("src/complex.rs", COMPLEX_SOURCE)
            .source_file("pom.xml", "<project/>")
            .code_complexity()
            .paths(&["src/complex.rs", "pom.xml"])
            .run()
            .expect_warn()
            .expect_finding_count(1)
            .expect_target_contains("complex.rs");
    }

    #[test_case(Cli)]
    #[test_case(CliStdin)]
    #[test_case(Mcp)]
    fn list_without_supported_files_reports_nothing_checked(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .source_file("src/complex.rs", COMPLEX_SOURCE)
            .source_file("README.md", "# Hello")
            .code_complexity()
            .paths(&["README.md"])
            .run()
            .expect_nothing_checked();
    }

    #[test_case(Cli)]
    #[test_case(CliStdin)]
    #[test_case(Mcp)]
    fn scores_a_file_once_when_given_both_directly_and_through_its_directory(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .source_file("src/complex.rs", COMPLEX_SOURCE)
            .code_complexity()
            .paths(&["src", "src/complex.rs"])
            .run()
            .expect_finding_count(1);
    }
}

mod config {
    use scute_test_utils::{Interface, Scute, scute_binary};
    use test_case::test_case;

    use Interface::{Cli, Mcp};

    #[test_case(Cli)]
    #[test_case(Mcp)]
    fn malformed_config_produces_error(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .scute_config("not: valid: yaml: [")
            .commit_message("feat: add login")
            .run()
            .expect_error("invalid_config");
    }

    #[test_case(Cli)]
    #[test_case(Mcp)]
    fn empty_config_uses_defaults(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .scute_config("")
            .commit_message("feat: add login")
            .run()
            .expect_pass();
    }

    #[test_case(Cli)]
    #[test_case(Mcp)]
    fn invalid_check_config_produces_error(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .scute_config(
                r"
checks:
  commit-message:
    config:
      types: [hotfix]
",
            )
            .commit_message("hotfix: urgent patch")
            .run()
            .expect_error("invalid_config");
    }

    #[test_case(Cli)]
    #[test_case(Mcp)]
    fn picks_up_config_from_parent_directory(interface: Interface) {
        Scute::new(scute_binary!(), interface)
            .scute_config(
                r"
checks:
  commit-message:
    types: [hotfix]
",
            )
            .cwd("nested")
            .commit_message("hotfix: urgent patch")
            .run()
            .expect_pass();
    }
}
