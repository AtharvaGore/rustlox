use std::collections::HashMap;
use std::process::Command;

use rustlox::{chunk, heap, parser, scanner, vm};

fn run_program(name: &str, source: &str) -> Vec<String> {
    let path = std::env::temp_dir().join(format!("rustlox_print_{name}_{}.rl", std::process::id()));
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
fn print_integer_literals_and_unary_minus() {
    let src = "\
print 0
print 42
print -7
print --5";

    assert_eq!(
        run_program("integers", src),
        vec!["Integer(0)", "Integer(42)", "Integer(-7)", "Integer(5)"]
    );
}

#[test]
fn print_boolean_literals_and_not() {
    let src = "\
print true
print false
print not true
print not false";

    assert_eq!(
        run_program("booleans", src),
        vec!["Bool(true)", "Bool(false)", "Bool(false)", "Bool(true)"]
    );
}

#[test]
fn print_string_literals_edge_cases() {
    let src = "\
print \"hello\"
print \"\"
print \"a b c\"
print \"123 + !\"";

    assert_eq!(
        run_program("strings", src),
        vec![
            "string(\"hello\")",
            "string(\"\")",
            "string(\"a b c\")",
            "string(\"123 + !\")",
        ]
    );
}

#[test]
fn print_multiline_string_literal() {
    let src = "print \"lineone\nlinetwo\"";

    let out = run_program("multiline_string", src);
    assert_eq!(out, vec!["string(\"lineone\\nlinetwo\")"]);
}

#[test]
fn print_arithmetic_and_comparison_expressions() {
    let src = "\
print 1 + 2 * 3
print 6 / 2 * 3
print 1 equal 1
print 1 equal 2
print 1 not equal 2
print true equal false";

    assert_eq!(
        run_program("expressions", src),
        vec![
            "Integer(7)",
            "Integer(9)",
            "Bool(true)",
            "Bool(false)",
            "Bool(true)",
            "Bool(false)",
        ]
    );
}

#[test]
fn print_concatenated_strings() {
    let src = "\
print \"hello\" + \" world\"
print \"a\" + \"b\" + \"c\"";

    assert_eq!(
        run_program("concat", src),
        vec!["string(\"hello world\")", "string(\"abc\")"]
    );
}

#[test]
fn print_variables_and_reassigned_values() {
    let src = "\
store a = 10
store flag = true
store s = \"drop\" + \"me\"
print a
print flag
print s
a = 20
s = \"new\" + \"val\"
print a
print s
print s";

    assert_eq!(
        run_program("variables", src),
        vec![
            "Integer(10)",
            "Bool(true)",
            "string(\"dropme\")",
            "Integer(20)",
            "string(\"newval\")",
            "string(\"newval\")",
        ]
    );
}

#[test]
fn print_leaves_vm_stack_empty_after_multiple_prints() {
    let src = "\
store s = \"hi\" + \"!\"
print 1
print true
print s
print \"a\" + \"b\"
print 2 + 3";

    let (machine, result) = run_vm(src);
    assert!(matches!(result, vm::interpretResult::INTERPRET_OK));
    assert!(
        machine.stack.is_empty(),
        "OP_PRINT leaked values onto vm.stack: {:?}",
        machine.stack
    );
}

#[test]
fn print_inside_if_else_and_while() {
    let src = "\
store i = 0
while i not equal 3 do
if i equal 1 do
print \"one\"
end
else do
print i
end
i = i + 1
end";

    assert_eq!(
        run_program("control_flow", src),
        vec!["Integer(0)", "string(\"one\")", "Integer(2)"]
    );
}

#[test]
fn runtime_print_undefined_variable_returns_runtime_error() {
    let (_, result) = run_vm("print missing");
    assert!(matches!(
        result,
        vm::interpretResult::INTERPRET_RUNTIME_ERROR
    ));
}

#[test]
fn syntax_rejects_print_with_no_expression_at_eof() {
    assert!(
        parse_source("print").is_err(),
        "expected parse error for bare `print` at EOF"
    );
}

#[test]
fn syntax_rejects_print_followed_by_newline() {
    let src = "\
print
print 1";

    assert!(
        parse_source(src).is_err(),
        "expected parse error for `print` with missing expression before newline"
    );
}

#[test]
fn syntax_rejects_print_followed_by_statement_keywords() {
    assert!(parse_source("print store a = 1").is_err());
    assert!(parse_source("print if true do\nend").is_err());
    assert!(parse_source("print end").is_err());
    assert!(parse_source("print print 1").is_err());
}

#[test]
fn syntax_rejects_print_with_assignment_expression() {
    let src = "\
store a = 1
print a = 2";

    assert!(parse_source(src).is_err());
}

#[test]
fn syntax_rejects_print_with_trailing_operand() {
    assert!(parse_source("print 1 2").is_err());
    assert!(parse_source("print \"a\" \"b\"").is_err());
}

#[test]
fn syntax_rejects_print_with_leading_binary_operator() {
    assert!(
        parse_source("print + 1").is_err(),
        "expected parse error for leading `+` in print"
    );
    assert!(
        parse_source("print * 2").is_err(),
        "expected parse error for leading `*` in print"
    );
    assert!(
        parse_source("print / 2").is_err(),
        "expected parse error for leading `/` in print"
    );
}

#[test]
fn syntax_rejects_print_with_unknown_character() {
    assert!(
        parse_source("print @").is_err(),
        "expected parse error for unknown token `@`"
    );
}

#[test]
fn syntax_rejects_print_with_unterminated_string() {
    assert!(
        parse_source("print \"unterminated").is_err(),
        "expected parse error for unterminated string literal"
    );
}
