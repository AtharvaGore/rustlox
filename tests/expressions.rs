use std::collections::HashMap;

use rustlox::{chunk, heap, parser, scanner, vm};

fn parse_with_chunk(source: &str) -> Result<(Vec<chunk::opCode>, Vec<chunk::Value>), scanner::Token> {
    let mut sc = scanner::instantiateScanner(String::from(source));
    let mut tokens = Vec::new();
    let scan_res = scanner::scanToken(&mut sc, &mut tokens);
    assert!(matches!(scan_res, Ok(_)), "scanning unexpectedly failed");

    let mut chunk_vec = vec![chunk::opCode::OP_NOTHING];
    let mut values = Vec::new();
    let mut heap = heap::Heap::new();
    let mut vars = HashMap::new();
    parser::parseStatement(&tokens, 0, &mut chunk_vec, &mut values, &mut heap, &mut vars)?;
    Ok((chunk_vec, values))
}

fn eval_expr(expr: &str) -> (vm::vm, vm::interpretResult) {
    let source = format!("store res = {expr}");
    let mut sc = scanner::instantiateScanner(source);
    let mut tokens = Vec::new();
    let scan_res = scanner::scanToken(&mut sc, &mut tokens);
    assert!(matches!(scan_res, Ok(_)), "scanning unexpectedly failed");

    let mut chunk_vec = vec![chunk::opCode::OP_NOTHING];
    let mut values = Vec::new();
    let mut heap = heap::Heap::new();
    let mut vars = HashMap::new();
    let parse_res =
        parser::parseStatement(&tokens, 0, &mut chunk_vec, &mut values, &mut heap, &mut vars);
    assert!(
        parse_res.is_ok(),
        "parsing `{expr}` unexpectedly failed: {:?}",
        parse_res
    );

    let mut machine = vm::instantiateVm(chunk_vec, values, heap, vars);
    let result = vm::run(&mut machine);
    (machine, result)
}

fn eval_int(expr: &str) -> i16 {
    let (machine, result) = eval_expr(expr);
    assert!(
        matches!(result, vm::interpretResult::INTERPRET_OK),
        "evaluating `{expr}` returned {:?}",
        result
    );
    assert!(machine.stack.is_empty(), "stack leaked after `{expr}`");
    match machine.variable.get("res") {
        Some(chunk::Value::Integer(n)) => *n,
        other => panic!("expected Integer for `{expr}`, got {:?}", other),
    }
}

fn eval_bool(expr: &str) -> bool {
    let (machine, result) = eval_expr(expr);
    assert!(
        matches!(result, vm::interpretResult::INTERPRET_OK),
        "evaluating `{expr}` returned {:?}",
        result
    );
    assert!(machine.stack.is_empty(), "stack leaked after `{expr}`");
    match machine.variable.get("res") {
        Some(chunk::Value::Bool(b)) => *b,
        other => panic!("expected Bool for `{expr}`, got {:?}", other),
    }
}

fn eval_string(expr: &str) -> String {
    let (mut machine, result) = eval_expr(expr);
    assert!(
        matches!(result, vm::interpretResult::INTERPRET_OK),
        "evaluating `{expr}` returned {:?}",
        result
    );
    assert!(machine.stack.is_empty(), "stack leaked after `{expr}`");
    let handle = match machine.variable.get("res") {
        Some(chunk::Value::Obj(h)) => h.clone(),
        other => panic!("expected Obj handle for `{expr}`, got {:?}", other),
    };
    match machine.heap.get(handle) {
        Some(heap::Object::string(s)) => s.clone(),
        other => panic!("expected live string for `{expr}`, got {:?}", other),
    }
}

#[test]
fn integer_literals_and_boundaries() {
    assert_eq!(eval_int("0"), 0);
    assert_eq!(eval_int("42"), 42);
    assert_eq!(eval_int("32767"), 32767);
}

#[test]
fn basic_arithmetic_operations() {
    assert_eq!(eval_int("1 + 1"), 2);
    assert_eq!(eval_int("10 - 3"), 7);
    assert_eq!(eval_int("4 * 5"), 20);
    assert_eq!(eval_int("20 / 4"), 5);
    assert_eq!(eval_int("7 / 2"), 3);
}

#[test]
fn unary_negate_and_chaining() {
    assert_eq!(eval_int("-0"), 0);
    assert_eq!(eval_int("-5"), -5);
    assert_eq!(eval_int("--5"), 5);
    assert_eq!(eval_int("---5"), -5);
}

#[test]
fn operator_precedence_arithmetic() {
    assert_eq!(eval_int("3 + 2 * 3"), 9);
    assert_eq!(eval_int("3 * 2 + 3"), 9);
    assert_eq!(eval_int("10 - 2 * 3 + 4 / 2"), 6);
    assert_eq!(eval_int("1 + 2 * 3 - 4 / 2"), 5);
}

#[test]
fn left_associativity_arithmetic() {
    assert_eq!(eval_int("6 / 2 * 3"), 9);
    assert_eq!(eval_int("10 - 3 - 2"), 5);
    assert_eq!(eval_int("24 / 6 / 2"), 2);
    assert_eq!(eval_int("1 - 2 + 3"), 2);
}

#[test]
fn unary_minus_precedence_with_binary_ops() {
    assert_eq!(eval_int("-2 * 3"), -6);
    assert_eq!(eval_int("10 + -3"), 7);
    assert_eq!(eval_int("-10 / 2"), -5);
    assert_eq!(eval_int("10 - -3"), 13);
}

#[test]
fn boolean_literals_and_unary_not() {
    assert!(eval_bool("true"));
    assert!(!eval_bool("false"));
    assert!(!eval_bool("not true"));
    assert!(eval_bool("not false"));
    assert!(eval_bool("not not true"));
    assert!(!eval_bool("not not false"));
}

#[test]
fn equality_and_inequality_integers_and_booleans() {
    assert!(eval_bool("5 equal 5"));
    assert!(!eval_bool("5 equal 6"));
    assert!(eval_bool("5 not equal 6"));
    assert!(!eval_bool("5 not equal 5"));
    assert!(eval_bool("true equal true"));
    assert!(!eval_bool("true equal false"));
    assert!(eval_bool("true not equal false"));
    assert!(!eval_bool("false not equal false"));
}

#[test]
fn equality_precedence_and_chaining() {
    assert!(eval_bool("3 * 2 equal 5 + 1"));
    assert!(eval_bool("1 + 2 not equal 4"));
    assert!(eval_bool("not true equal false"));
    assert!(eval_bool("not false not equal false"));
    assert!(eval_bool("true equal false equal false"));
    assert!(eval_bool("1 equal 1 equal true"));
    assert!(eval_bool("1 equal 2 not equal true"));
    assert!(!eval_bool("1 equal 2 + 1"));
}

#[test]
fn runtime_mixed_type_equality_returns_runtime_error() {
    for expr in ["1 equal true", "1 not equal true"] {
        let (_, result) = eval_expr(expr);
        assert!(
            matches!(result, vm::interpretResult::INTERPRET_RUNTIME_ERROR),
            "expected runtime error for `{expr}`, got {:?}",
            result
        );
    }
}

#[test]
fn string_literals_and_concatenation() {
    assert_eq!(eval_string("\"\""), "");
    assert_eq!(eval_string("\"hello\""), "hello");
    assert_eq!(eval_string("\"hello\" + \" world\""), "hello world");
    assert_eq!(eval_string("\"a\" + \"b\" + \"c\""), "abc");
    assert_eq!(eval_string("\"\" + \"\""), "");
}

#[test]
fn string_equality_and_inequality() {
    assert!(
        eval_bool("\"hi\" equal \"hi\""),
        "expected identical strings to compare equal"
    );
    assert!(
        eval_bool("\"hi\" not equal \"bye\""),
        "expected different strings to compare not equal"
    );
}

#[test]
fn expressions_referencing_variables() {
    let src = "\
store a = 10
store b = 3
store c = 2
store flag = false
store msg = \"hi\"
store num = a + b * c
store neg = -b
store inv = not flag
store greet = msg + \" there\"";

    let mut sc = scanner::instantiateScanner(String::from(src));
    let mut tokens = Vec::new();
    scanner::scanToken(&mut sc, &mut tokens).unwrap();
    let mut chunk_vec = vec![chunk::opCode::OP_NOTHING];
    let mut values = Vec::new();
    let mut heap = heap::Heap::new();
    let mut vars = HashMap::new();
    parser::parseStatement(&tokens, 0, &mut chunk_vec, &mut values, &mut heap, &mut vars).unwrap();

    let mut machine = vm::instantiateVm(chunk_vec, values, heap, vars);
    let result = vm::run(&mut machine);
    assert!(matches!(result, vm::interpretResult::INTERPRET_OK));
    assert!(machine.stack.is_empty());
    assert!(matches!(
        machine.variable.get("num"),
        Some(chunk::Value::Integer(16))
    ));
    assert!(matches!(
        machine.variable.get("neg"),
        Some(chunk::Value::Integer(-3))
    ));
    assert!(matches!(
        machine.variable.get("inv"),
        Some(chunk::Value::Bool(true))
    ));
    let handle = match machine.variable.get("greet") {
        Some(chunk::Value::Obj(h)) => h.clone(),
        other => panic!("expected Obj handle for `greet`, got {:?}", other),
    };
    assert!(matches!(
        machine.heap.get(handle),
        Some(heap::Object::string(s)) if s == "hi there"
    ));
}

#[test]
fn bytecode_order_for_mixed_precedence_and_associativity() {
    let (mul_eq, _) = parse_with_chunk("store x = 3 * 2 equal 5 + 1").unwrap();
    assert!(matches!(
        mul_eq.as_slice(),
        [
            chunk::opCode::OP_NOTHING,
            chunk::opCode::OP_CONSTANT(_),
            chunk::opCode::OP_CONSTANT(_),
            chunk::opCode::OP_MULTIPLY,
            chunk::opCode::OP_CONSTANT(_),
            chunk::opCode::OP_CONSTANT(_),
            chunk::opCode::OP_ADD,
            chunk::opCode::OP_EQUAL,
            chunk::opCode::OP_INITVAR(_),
        ]
    ));

    let (div_mul, _) = parse_with_chunk("store x = 6 / 2 * 3").unwrap();
    assert!(matches!(
        div_mul.as_slice(),
        [
            chunk::opCode::OP_NOTHING,
            chunk::opCode::OP_CONSTANT(_),
            chunk::opCode::OP_CONSTANT(_),
            chunk::opCode::OP_DIVIDE,
            chunk::opCode::OP_CONSTANT(_),
            chunk::opCode::OP_MULTIPLY,
            chunk::opCode::OP_INITVAR(_),
        ]
    ));

    let (add_mul, _) = parse_with_chunk("store x = 3 + 2 * 3").unwrap();
    assert!(matches!(
        add_mul.as_slice(),
        [
            chunk::opCode::OP_NOTHING,
            chunk::opCode::OP_CONSTANT(_),
            chunk::opCode::OP_CONSTANT(_),
            chunk::opCode::OP_CONSTANT(_),
            chunk::opCode::OP_MULTIPLY,
            chunk::opCode::OP_ADD,
            chunk::opCode::OP_INITVAR(_),
        ]
    ));
}

#[test]
fn runtime_undefined_variable_in_expression_returns_runtime_error() {
    let (_, result) = eval_expr("missing + 1");
    assert!(matches!(
        result,
        vm::interpretResult::INTERPRET_RUNTIME_ERROR
    ));
}

#[test]
fn runtime_mixed_type_addition_returns_runtime_error() {
    let (_, res_left) = eval_expr("1 + \"a\"");
    assert!(
        matches!(res_left, vm::interpretResult::INTERPRET_RUNTIME_ERROR),
        "expected runtime error for `1 + \"a\"`, got {:?}",
        res_left
    );

    let (_, res_right) = eval_expr("\"a\" + 1");
    assert!(
        matches!(res_right, vm::interpretResult::INTERPRET_RUNTIME_ERROR),
        "expected runtime error for `\"a\" + 1`, got {:?}",
        res_right
    );
}

#[test]
fn runtime_invalid_operand_types_for_arithmetic_and_unary() {
    for expr in ["\"a\" - \"b\"", "\"a\" * 2", "true + false", "-true", "not 5"] {
        let (_, result) = eval_expr(expr);
        assert!(
            matches!(result, vm::interpretResult::INTERPRET_RUNTIME_ERROR),
            "expected runtime error for `{expr}`, got {:?}",
            result
        );
    }
}

#[test]
fn runtime_divide_by_zero_returns_runtime_error() {
    let (_, result) = eval_expr("10 / 0");
    assert!(
        matches!(result, vm::interpretResult::INTERPRET_RUNTIME_ERROR),
        "expected runtime error for divide by zero"
    );
}

#[test]
fn syntax_rejects_leading_binary_operators() {
    for src in ["store x = + 1", "store x = * 2", "store x = / 2"] {
        assert!(
            parse_with_chunk(src).is_err(),
            "expected parse error for `{src}`"
        );
    }
}

#[test]
fn syntax_rejects_trailing_binary_operators() {
    for src in [
        "store x = 1 +",
        "store x = 1 -",
        "store x = 1 *",
        "store x = 1 /",
        "store x = 1 equal",
        "store x = 1 not equal",
    ] {
        assert!(
            parse_with_chunk(src).is_err(),
            "expected parse error for `{src}`"
        );
    }
}

#[test]
fn syntax_rejects_double_binary_operators() {
    assert!(parse_with_chunk("store x = 1 + * 2").is_err());
    assert!(parse_with_chunk("store x = 1 * / 2").is_err());
}

#[test]
fn syntax_rejects_dangling_unary_operators() {
    assert!(parse_with_chunk("store x = -").is_err());
    assert!(parse_with_chunk("store x = not").is_err());
}

#[test]
fn syntax_rejects_consecutive_literals() {
    assert!(parse_with_chunk("store x = 1 2").is_err());
    assert!(parse_with_chunk("store x = \"a\" \"b\"").is_err());
    assert!(parse_with_chunk("store x = true false").is_err());
}

#[test]
fn syntax_rejects_assignment_and_not_equal_in_prefix() {
    assert!(parse_with_chunk("store x = 1 + a = 2").is_err());
    assert!(parse_with_chunk("store x = not equal").is_err());
}

#[test]
fn syntax_rejects_unknown_token_and_unterminated_string() {
    assert!(parse_with_chunk("store x = 1 @ 2").is_err());
    assert!(parse_with_chunk("store x = \"abc").is_err());
}

#[test]
fn syntax_rejects_integer_overflow_past_i16_max() {
    assert!(parse_with_chunk("store x = 32768").is_err());
}
