use std::collections::HashMap;
use std::process::Command;

use rustlox::{chunk, heap, parser, scanner, vm};

fn run_program(name: &str, source: &str) -> Vec<String> {
    let path =
        std::env::temp_dir().join(format!("rustlox_if_else_{name}_{}.rl", std::process::id()));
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

    let mut chunk_vec = vec![chunk::opCode::OP_NOTHING];
    let mut values = Vec::new();
    let mut heap = heap::Heap::new();
    let mut vars = HashMap::new();
    parser::parseStatement(&tokens, 0, &mut chunk_vec, &mut values, &mut heap, &mut vars)
}

fn run_vm(source: &str) -> (vm::vm, vm::interpretResult) {
    let mut sc = scanner::instantiateScanner(String::from(source));
    let mut tokens = Vec::new();
    let scan_res = scanner::scanToken(&mut sc, &mut tokens);
    assert!(matches!(scan_res, Ok(_)), "scanning unexpectedly failed");

    let mut chunk_vec = vec![chunk::opCode::OP_NOTHING];
    let mut values = Vec::new();
    let mut heap = heap::Heap::new();
    let mut vars = HashMap::new();
    let parse_res =
        parser::parseStatement(&tokens, 0, &mut chunk_vec, &mut values, &mut heap, &mut vars);
    assert!(parse_res.is_ok(), "parsing unexpectedly failed: {:?}", parse_res);

    let mut machine = vm::instantiateVm(chunk_vec, values, heap, vars);
    let result = vm::run(&mut machine);
    (machine, result)
}

#[test]
fn if_true_executes_body() {
    let src = "\
if true do
print 1
end";

    assert_eq!(run_program("true_body", src), vec!["Integer(1)"]);
}

#[test]
fn if_false_skips_body() {
    let src = "\
if false do
print 1
end
print 2";

    assert_eq!(run_program("false_skips", src), vec!["Integer(2)"]);
}

#[test]
fn if_else_runs_then_branch_when_true() {
    let src = "\
if true do
print 1
end
else do
print 2
end
print 3";

    assert_eq!(
        run_program("if_else_true", src),
        vec!["Integer(1)", "Integer(3)"]
    );
}

#[test]
fn if_else_runs_else_branch_when_false() {
    let src = "\
if false do
print 1
end
else do
print 2
end
print 3";

    assert_eq!(
        run_program("if_else_false", src),
        vec!["Integer(2)", "Integer(3)"]
    );
}

#[test]
fn if_with_equal_notequal_not_and_arithmetic_conditions() {
    let src = "\
store a = 3
store b = 2
if a * b equal 6 do
print 10
end
if a not equal b do
print 20
end
if not false do
print 30
end";

    assert_eq!(
        run_program("complex_conds", src),
        vec!["Integer(10)", "Integer(20)", "Integer(30)"]
    );
}

#[test]
fn if_else_mutates_existing_variable_and_leaves_stack_empty() {
    let src_true = "\
store x = 0
if true do
x = 11
end
else do
x = 22
end";
    let (m_true, res_true) = run_vm(src_true);
    assert!(matches!(res_true, vm::interpretResult::INTERPRET_OK));
    assert!(m_true.stack.is_empty());
    assert!(matches!(
        m_true.variable.get("x"),
        Some(chunk::Value::Integer(11))
    ));

    let src_false = "\
store x = 0
if false do
x = 11
end
else do
x = 22
end";
    let (m_false, res_false) = run_vm(src_false);
    assert!(matches!(res_false, vm::interpretResult::INTERPRET_OK));
    assert!(m_false.stack.is_empty());
    assert!(matches!(
        m_false.variable.get("x"),
        Some(chunk::Value::Integer(22))
    ));
}

#[test]
fn if_else_stores_variable_and_handles_strings() {
    let src = "\
store flag = false
if flag do
store msg = \"yes\"
print msg
end
else do
store msg = \"no\" + \"pe\"
print msg
end";

    assert_eq!(
        run_program("store_and_strings", src),
        vec!["string(\"nope\")"]
    );
}

#[test]
fn if_empty_then_body() {
    let src = "\
if true do
end
print 5";

    assert_eq!(run_program("empty_then", src), vec!["Integer(5)"]);
}

#[test]
fn if_else_empty_else_body() {
    let src = "\
if false do
print 1
end
else do
end
print 5";

    assert_eq!(run_program("empty_else", src), vec!["Integer(5)"]);
}

#[test]
fn if_else_empty_then_and_else_with_blank_lines() {
    let src = "\
if true do

end
else do

end
print 9";

    assert_eq!(run_program("both_empty", src), vec!["Integer(9)"]);
}

#[test]
fn if_else_multiple_statements_in_both_branches() {
    let src = "\
store a = 1
if a equal 1 do
print 1
a = a + 1
print a
end
else do
print 9
print 10
end
print a";

    assert_eq!(
        run_program("multi_stmt", src),
        vec!["Integer(1)", "Integer(2)", "Integer(2)"]
    );
}

#[test]
fn if_single_line_body_after_do() {
    let src = "\
if true do print 42
end";

    assert_eq!(run_program("single_line", src), vec!["Integer(42)"]);
}

#[test]
fn if_else_same_line_after_end() {
    let src = "\
if false do
print 1
end else do
print 2
end";

    assert_eq!(run_program("else_same_line", src), vec!["Integer(2)"]);
}

#[test]
fn if_else_nested_in_then_and_else_branches() {
    let src_inner_else = "\
if true do
if false do
print 1
end
else do
print 2
end
end
else do
print 3
end";
    assert_eq!(
        run_program("nested_inner_else", src_inner_else),
        vec!["Integer(2)"]
    );

    let src_outer_else = "\
if false do
if true do
print 1
end
else do
print 2
end
end
else do
print 3
end";
    assert_eq!(
        run_program("nested_outer_else", src_outer_else),
        vec!["Integer(3)"]
    );
}

#[test]
fn if_sequential_statements() {
    let src = "\
if true do
print 1
end
if false do
print 2
end
if true do
print 3
end";

    assert_eq!(
        run_program("sequential", src),
        vec!["Integer(1)", "Integer(3)"]
    );
}

#[test]
fn syntax_rejects_else_at_start_of_program() {
    let src = "\
else do
print 1
end";

    let err = parse_source(src).expect_err("expected parse error for leading else");
    assert!(matches!(
        err.tokentype,
        scanner::tokenType::TOKEN_ERROR(ref msg) if msg == "found else without preceding if"
    ));
}

#[test]
fn syntax_rejects_else_after_store_statement() {
    let src = "\
store a = 1
else do
print 1
end";

    let err = parse_source(src).expect_err("expected parse error for else after store");
    assert!(matches!(
        err.tokentype,
        scanner::tokenType::TOKEN_ERROR(ref msg) if msg == "found else without preceding if"
    ));
}

#[test]
fn syntax_rejects_else_missing_do_keyword() {
    let src = "\
if true do
print 1
end
else
print 2
end";

    let err = parse_source(src).expect_err("expected parse error for else without do");
    assert!(matches!(
        err.tokentype,
        scanner::tokenType::TOKEN_ERROR(ref msg) if msg == "missing keyword DO"
    ));
}

#[test]
fn syntax_rejects_else_at_eof() {
    let src = "\
if true do
print 1
end
else";

    assert!(parse_source(src).is_err());
}

#[test]
fn syntax_rejects_double_else() {
    let src = "\
if true do
print 1
end
else do
print 2
end
else do
print 3
end";

    assert!(
        parse_source(src).is_err(),
        "expected parse error for second else without preceding if"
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
        "expected parse error when else follows a while loop"
    );
}

#[test]
fn syntax_rejects_if_missing_do_keyword() {
    let src = "\
if true
print 1
end";

    assert!(
        parse_source(src).is_err(),
        "expected parse error when do keyword is missing after if condition"
    );
}

#[test]
fn syntax_rejects_if_missing_end_keyword() {
    let src = "\
if true do
print 1";

    assert!(
        parse_source(src).is_err(),
        "expected parse error when end keyword is missing for if"
    );
}

#[test]
fn syntax_rejects_else_missing_end_keyword() {
    let src = "\
if false do
print 1
end
else do
print 2";

    assert!(
        parse_source(src).is_err(),
        "expected parse error when end keyword is missing for else"
    );
}

#[test]
fn syntax_rejects_if_empty_condition() {
    let src = "\
if do
print 1
end";

    assert!(
        parse_source(src).is_err(),
        "expected parse error for empty if condition"
    );
}

#[test]
fn syntax_rejects_if_missing_condition_with_newline() {
    let src = "\
if
print 1
end";

    assert!(
        parse_source(src).is_err(),
        "expected parse error when if is immediately followed by newline"
    );
}

#[test]
fn syntax_rejects_if_extra_trailing_end() {
    let src = "\
if true do
print 1
end
end";

    assert!(
        parse_source(src).is_err(),
        "expected parse error for unmatched trailing end after if"
    );
}

#[test]
fn syntax_rejects_if_invalid_statement_in_then_and_else() {
    let bad_then = "\
if true do
+ 1
end";
    assert!(parse_source(bad_then).is_err());

    let bad_else = "\
if false do
print 1
end
else do
+ 2
end";
    assert!(parse_source(bad_else).is_err());
}

#[test]
fn syntax_rejects_if_assignment_and_trailing_constant_in_condition() {
    let assign_cond = "\
store a = 1
if a = 1 do
print 1
end";
    assert!(parse_source(assign_cond).is_err());

    let trailing_const = "\
store a = 1
if a equal 1 2 do
print 1
end";
    assert!(parse_source(trailing_const).is_err());
}

#[test]
fn runtime_if_non_boolean_condition_returns_runtime_error() {
    let int_cond = "\
if 1 do
print 1
end";
    let (_, res_int) = run_vm(int_cond);
    assert!(matches!(
        res_int,
        vm::interpretResult::INTERPRET_RUNTIME_ERROR
    ));

    let str_cond = "\
if \"hi\" do
print 1
end";
    let (_, res_str) = run_vm(str_cond);
    assert!(matches!(
        res_str,
        vm::interpretResult::INTERPRET_RUNTIME_ERROR
    ));
}
