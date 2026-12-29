use std::collections::HashMap;
use std::process::Command;

use rustlox::{heap, parser, scanner, vm};

fn run_program(name: &str, source: &str) -> Vec<String> {
    let path = std::env::temp_dir().join(format!("rustlox_{name}_{}.rl", std::process::id()));
    std::fs::write(&path, source).expect("failed to write temp .rl file");

    let output = Command::new(env!("CARGO_BIN_EXE_rustlox"))
        .arg(&path)
        .output()
        .expect("failed to run rustlox binary");

    let _ = std::fs::remove_file(&path);

    assert!(
        output.status.success(),
        "rustlox exited with {:?}, stderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );

    // Filter out debug `stack ...` lines emitted by OP_CONSTANT.
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|line| !line.starts_with("stack "))
        .map(String::from)
        .collect()
}

fn parse_source(source: &str) -> Result<usize, scanner::Token> {
    let mut sc = scanner::instantiateScanner(String::from(source));
    let mut tokens = Vec::new();
    let scan_res = scanner::scanToken(&mut sc, &mut tokens);
    assert!(matches!(scan_res, Ok(_)), "scanning unexpectedly failed");

    let mut chunk_vec = Vec::new();
    let mut values = Vec::new();
    let mut heap = heap::Heap::new();
    let mut vars = HashMap::new();
    parser::parseStatement(&tokens, 0, &mut chunk_vec, &mut values, &mut heap, &mut vars)
}

fn execute_source(source: &str) -> vm::interpretResult {
    let mut sc = scanner::instantiateScanner(String::from(source));
    let mut tokens = Vec::new();
    let scan_res = scanner::scanToken(&mut sc, &mut tokens);
    assert!(matches!(scan_res, Ok(_)), "scanning unexpectedly failed");

    let mut chunk_vec = Vec::new();
    let mut values = Vec::new();
    let mut heap = heap::Heap::new();
    let mut vars = HashMap::new();
    let parse_res =
        parser::parseStatement(&tokens, 0, &mut chunk_vec, &mut values, &mut heap, &mut vars);
    assert!(parse_res.is_ok(), "parsing unexpectedly failed: {:?}", parse_res);

    let mut machine = vm::instantiateVm(chunk_vec, values, heap, vars);
    vm::run(&mut machine)
}

#[test]
fn while_counts_up_to_target() {
    let src = "\
store a = 1
while a not equal 5 do
print a
a = a + 1
end
print \"end the loop\"";

    assert_eq!(
        run_program("counts_up", src),
        vec![
            "Integer(1)",
            "Integer(2)",
            "Integer(3)",
            "Integer(4)",
            "string(\"end the loop\")",
        ]
    );
}

#[test]
fn while_counts_down_and_accumulates_sum() {
    let src = "\
store i = 5
store sum = 0
while i not equal 0 do
sum = sum + i
i = i - 1
end
print sum";

    assert_eq!(run_program("counts_down_sum", src), vec!["Integer(15)"]);
}

#[test]
fn while_zero_iterations_when_condition_initially_false() {
    let src = "\
store a = 5
while a not equal 5 do
print a
a = a + 1
end
print 99";

    assert_eq!(run_program("zero_iters", src), vec!["Integer(99)"]);
}

#[test]
fn while_false_literal_skips_body() {
    let src = "\
store a = 1
while false do
print 1
end
print 2";

    assert_eq!(run_program("false_literal", src), vec!["Integer(2)"]);
}

#[test]
fn while_single_iteration_with_equal_condition() {
    let src = "\
store a = 0
while a equal 0 do
print a
a = a + 1
end";

    assert_eq!(run_program("single_iter_equal", src), vec!["Integer(0)"]);
}

#[test]
fn while_with_unary_not_boolean_flag() {
    let src = "\
store done = false
while not done do
print 7
done = true
end
print 8";

    assert_eq!(
        run_program("unary_not_flag", src),
        vec!["Integer(7)", "Integer(8)"]
    );
}

#[test]
fn while_with_arithmetic_in_condition() {
    let src = "\
store a = 0
while a + 1 not equal 4 do
a = a + 1
print a
end";

    assert_eq!(
        run_program("arith_cond", src),
        vec!["Integer(1)", "Integer(2)", "Integer(3)"]
    );
}

#[test]
fn while_with_store_declaration_in_body() {
    let src = "\
store i = 3
while i not equal 0 do
store sq = i * i
print sq
i = i - 1
end";

    assert_eq!(
        run_program("store_in_body", src),
        vec!["Integer(9)", "Integer(4)", "Integer(1)"]
    );
}

#[test]
fn while_empty_body_and_blank_lines() {
    let src = "\
store i = 1
while i not equal 1 do

end
print 5";

    assert_eq!(run_program("empty_body", src), vec!["Integer(5)"]);
}

#[test]
fn while_string_concatenation_and_gc_survival() {
    let src = "\
store keep = \"ok\"
store s = \"a\"
store i = 0
while i not equal 4 do
s = s + \"b\"
i = i + 1
end
print keep
print s";

    assert_eq!(
        run_program("string_gc", src),
        vec!["string(\"ok\")", "string(\"abbbb\")"]
    );
}

#[test]
fn while_nested_loops() {
    let src = "\
store i = 0
while i not equal 2 do
store j = 0
while j not equal 2 do
print i * 10 + j
j = j + 1
end
i = i + 1
end";

    assert_eq!(
        run_program("nested", src),
        vec!["Integer(0)", "Integer(1)", "Integer(10)", "Integer(11)"]
    );
}

#[test]
fn while_with_if_else_inside_body() {
    let src = "\
store i = 0
while i not equal 3 do
if i equal 1 do
print 100
end
else do
print i
end
i = i + 1
end";

    assert_eq!(
        run_program("if_else_in_while", src),
        vec!["Integer(0)", "Integer(100)", "Integer(2)"]
    );
}

#[test]
fn while_sequential_loops_preserve_state() {
    let src = "\
store a = 0
while a not equal 3 do
print a
a = a + 1
end
while a not equal 5 do
print a
a = a + 1
end
print a";

    assert_eq!(
        run_program("sequential", src),
        vec![
            "Integer(0)",
            "Integer(1)",
            "Integer(2)",
            "Integer(3)",
            "Integer(4)",
            "Integer(5)",
        ]
    );
}

#[test]
fn syntax_valid_while_loop_parses_ok() {
    let src = "\
store a = 0
while a not equal 2 do
a = a + 1
end";

    assert!(parse_source(src).is_ok());
}

#[test]
fn syntax_rejects_constant_in_infix_position_in_condition() {
    let src = "\
store a = 1
while a 5 do
print a
end";

    let err = parse_source(src).expect_err("expected parse error for constant in infix position");
    assert!(matches!(
        err.tokentype,
        scanner::tokenType::TOKEN_ERROR(ref msg) if msg == "constants do not have infix rules"
    ));
}

#[test]
fn syntax_rejects_assignment_in_condition() {
    let src = "\
store a = 1
while a = 1 do
print a
end";

    let err = parse_source(src).expect_err("expected parse error for assignment in condition");
    assert!(matches!(
        err.tokentype,
        scanner::tokenType::TOKEN_ERROR(ref msg) if msg.contains("unhandled token")
    ));
}

#[test]
fn syntax_rejects_invalid_reassignment_in_body() {
    let src = "\
store a = 1
while a not equal 5 do
pri 45
a = a + 1
end";

    let err = parse_source(src).expect_err("expected parse error for invalid statement `pri 45`");
    assert_eq!(err.line, 3);
    assert!(matches!(
        err.tokentype,
        scanner::tokenType::TOKEN_ERROR(ref msg) if msg == "no value found to reassign"
    ));
}

#[test]
fn syntax_rejects_invalid_statement_in_body() {
    let src = "\
store a = 1
while a not equal 5 do
+ 1
end";

    let err = parse_source(src).expect_err("expected parse error for `+ 1` inside loop body");
    assert!(matches!(
        err.tokentype,
        scanner::tokenType::TOKEN_ERROR(ref msg) if msg == "unknown statement token"
    ));
}

#[test]
fn syntax_rejects_store_without_name_in_body() {
    let src = "\
store a = 1
while a not equal 5 do
store 5
end";

    let err = parse_source(src).expect_err("expected parse error for `store 5` inside loop body");
    assert!(matches!(
        err.tokentype,
        scanner::tokenType::TOKEN_ERROR(ref msg) if msg == "unknown statement token"
    ));
}

#[test]
fn runtime_non_boolean_condition_returns_runtime_error() {
    let src = "\
store a = 1
while a do
print a
end";

    let result = execute_source(src);
    assert!(matches!(
        result,
        vm::interpretResult::INTERPRET_RUNTIME_ERROR
    ));
}

#[test]
fn while_as_first_statement_runs_correctly() {
    let src = "\
while false do
print 1
end
print 2";

    assert_eq!(run_program("first_stmt", src), vec!["Integer(2)"]);
}

#[test]
fn while_single_line_body_after_do() {
    let src = "\
store a = 0
while a not equal 2 do print a
a = a + 1
end";

    assert_eq!(
        run_program("single_line_after_do", src),
        vec!["Integer(0)", "Integer(1)"]
    );
}

#[test]
fn syntax_rejects_missing_do_keyword() {
    let src = "\
store a = 1
while a not equal 5
print a
a = a + 1
end";

    assert!(
        parse_source(src).is_err(),
        "expected parse error when `do` keyword is missing after while condition"
    );
}

#[test]
fn syntax_rejects_missing_end_keyword() {
    let src = "\
store a = 1
while a not equal 5 do
a = a + 1";

    assert!(
        parse_source(src).is_err(),
        "expected parse error when `end` keyword is missing for while loop"
    );
}

#[test]
fn syntax_rejects_empty_condition_before_do() {
    let src = "\
store a = 1
while do
print a
end";

    assert!(
        parse_source(src).is_err(),
        "expected parse error for missing while condition"
    );
}

#[test]
fn syntax_rejects_missing_condition_with_newline() {
    let src = "\
store a = 1
while
print a
end";

    assert!(
        parse_source(src).is_err(),
        "expected parse error when while is immediately followed by newline"
    );
}

#[test]
fn syntax_rejects_extra_do_in_body() {
    let src = "\
store a = 1
while a not equal 1 do do
end";

    assert!(parse_source(src).is_err());
}

#[test]
fn syntax_rejects_trailing_constant_before_do() {
    let src = "\
store a = 1
while a not equal 1 2 do
print a
end";

    assert!(parse_source(src).is_err());
}

#[test]
fn syntax_rejects_extra_end_after_while() {
    let src = "\
store a = 1
while false do
print 1
end
end";

    assert!(
        parse_source(src).is_err(),
        "expected parse error for unmatched trailing `end`"
    );
}

#[test]
fn syntax_rejects_else_after_while() {
    let src = "\
store a = 1
while false do
print 1
end
else do
print 2
end";

    assert!(
        parse_source(src).is_err(),
        "expected parse error when `else` follows a `while` loop"
    );
}

#[test]
fn syntax_rejects_incomplete_store_in_body() {
    let src = "\
store a = 1
while a not equal 2 do
store x
a = a + 1
end";

    assert!(
        parse_source(src).is_err(),
        "expected parse error for `store x` without initializer"
    );
}

#[test]
fn runtime_string_condition_returns_runtime_error() {
    let src = "\
store a = 1
while \"hi\" do
print 1
end";

    let result = execute_source(src);
    assert!(matches!(
        result,
        vm::interpretResult::INTERPRET_RUNTIME_ERROR
    ));
}

#[test]
fn runtime_undefined_variable_in_condition_returns_runtime_error() {
    let src = "\
store a = 1
while missing not equal 0 do
print 1
end";

    let result = execute_source(src);
    assert!(matches!(
        result,
        vm::interpretResult::INTERPRET_RUNTIME_ERROR
    ));
}
