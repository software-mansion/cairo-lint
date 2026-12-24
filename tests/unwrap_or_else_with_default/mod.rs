use crate::{test_lint_diagnostics, test_lint_fixer};

const OPTION_DEFAULT: &str = r#"
fn main() {
    let x: Option<u128> = Option::None;
    let _y = x.unwrap_or_else(|| Default::default());
}
"#;

const RESULT_DEFAULT: &str = r#"
fn main() {
    let x: Result<u128, felt252> = Result::Err('error');
    let _y = x.unwrap_or_else(|_e| Default::default());
}
"#;

const OPTION_DEFAULT_WITH_GENERIC_ARGS: &str = r#"
fn main() {
    let x: Option<u128> = Option::None;
    let _y = x.unwrap_or_else(|| Default::<u128>::default());
}
"#;

const OPTION_DEFAULT_IN_BLOCK: &str = r#"
fn main() {
    let x: Option<u128> = Option::None;
    let _y = x.unwrap_or_else(|| { Default::default() });
}
"#;

const OPTION_DEFAULT_DERIVED_STRUCT: &str = r#"
#[derive(Default, Drop)]
struct Point {
    x: u32,
    y: u32,
}

fn main() {
    let p: Option<Point> = Option::None;
    let _q = p.unwrap_or_else(|| Default::default());
}
"#;

const OPTION_DEFAULT_GENERIC_FUNCTION: &str = r#"
fn unwrap_or_zero<T, +Default<T>, +Drop<T>>(x: Option<T>) -> T {
    x.unwrap_or_else(|| Default::default())
}
"#;

const OPTION_DEFAULT_IN_TRAIT_FUNCTION: &str = r#"
trait MyTrait {
    fn from_trait(x: Option<u128>) -> u128 {
        x.unwrap_or_else(|| Default::default())
    }
}
"#;

const OPTION_DEFAULT_IN_IMPL_FUNCTION: &str = r#"
trait MyTrait {
    fn from_impl(x: Option<u128>) -> u128;
}

impl MyImpl of MyTrait {
    fn from_impl(x: Option<u128>) -> u128 {
        x.unwrap_or_else(|| Default::default())
    }
}
"#;

const OPTION_DEFAULT_INSIDE_EXPRESSION: &str = r#"
fn main() {
    let x: Option<u128> = Option::None;
    let _y = x.unwrap_or_else(|| Default::default()) + 1;
}
"#;

const OPTION_DEFAULT_FUNCTION_CALL_SYNTAX: &str = r#"
fn main() {
    let x: Option<u128> = Option::None;
    let _y = OptionTrait::unwrap_or_else(x, || Default::default());
}
"#;

const RESULT_DEFAULT_FUNCTION_CALL_SYNTAX: &str = r#"
fn main() {
    let x: Result<u128, felt252> = Result::Err('error');
    let _y = ResultTrait::unwrap_or_else(x, |_e| Default::default());
}
"#;

const MULTIPLE_DEFAULTS: &str = r#"
fn main() {
    let x: Option<u128> = Option::None;
    let y: Result<u128, felt252> = Result::Err('error');
    let _a = x.unwrap_or_else(|| Default::default());
    let _b = y.unwrap_or_else(|_e| Default::default());
}
"#;

const OPTION_NON_DEFAULT_LITERAL: &str = r#"
fn main() {
    let x: Option<u128> = Option::None;
    let _y = x.unwrap_or_else(|| 0);
}
"#;

const OPTION_NON_DEFAULT_FUNCTION: &str = r#"
fn zero() -> u128 {
    0
}

fn main() {
    let x: Option<u128> = Option::None;
    let _y = x.unwrap_or_else(|| zero());
}
"#;

const OPTION_USER_FUNCTION_NAMED_DEFAULT: &str = r#"
fn default() -> u128 {
    0
}

fn main() {
    let x: Option<u128> = Option::None;
    let _y = x.unwrap_or_else(|| default());
}
"#;

const OPTION_BLOCK_WITH_STATEMENTS: &str = r#"
fn main() {
    let x: Option<u128> = Option::None;
    let _y = x.unwrap_or_else(|| {
        let _z: u128 = 1;
        Default::default()
    });
}
"#;

const RESULT_CLOSURE_USES_ERROR: &str = r#"
fn main() {
    let x: Result<u128, u128> = Result::Err(1);
    let _y = x.unwrap_or_else(|e| e);
}
"#;

const OPTION_CLOSURE_IN_VARIABLE: &str = r#"
fn main() {
    let x: Option<u128> = Option::None;
    let f = || Default::default();
    let _y = x.unwrap_or_else(f);
}
"#;

const OPTION_UNWRAP_OR_DEFAULT: &str = r#"
fn main() {
    let x: Option<u128> = Option::None;
    let _y = x.unwrap_or_default();
}
"#;

const OPTION_NAMED_IMPL_DEFAULT: &str = r#"
impl One of Default<felt252> {
    fn default() -> felt252 {
        1
    }
}

fn main() {
    let x: Option<felt252> = Option::None;
    let _y = x.unwrap_or_else(|| One::default());
}
"#;

const OPTION_FULL_PATH_DEFAULT: &str = r#"
fn main() {
    let x: Option<u128> = Option::None;
    let _y = x.unwrap_or_else(|| core::traits::Default::default());
}
"#;

const OPTION_DEFAULT_WITH_COMMENTS: &str = r#"
fn main() -> u128 {
    let x: Option<u128> = Option::None;
    // keep me
    x.unwrap_or_else(|| Default::default()) // why
}
"#;

const OPTION_DEFAULT_FUNCTION_CALL_SYNTAX_WITH_COMMENTS: &str = r#"
fn main() -> u128 {
    let x: Option<u128> = Option::None;
    // keep me
    OptionTrait::unwrap_or_else(x, || Default::default()) // why
}
"#;

const OPTION_DEFAULT_WITH_COMMENT_IN_RECEIVER: &str = r#"
fn main() -> u128 {
    let x: Option<u128> = Option::None;
    x
        // keep me too
        .unwrap_or_else(|| Default::default())
}
"#;

const OPTION_DEFAULT_WITH_COMMENT_IN_CLOSURE: &str = r#"
fn main() -> u128 {
    let x: Option<u128> = Option::None;
    x
        .unwrap_or_else(
            // zero is fine here
            || Default::default(),
        )
}
"#;

// Code inside inline macro arguments is not linted yet, by any lint:
// https://github.com/software-mansion/cairo-lint/issues/333
// These tests make sure no fix lands in a wrong place until then.
const OPTION_DEFAULT_INSIDE_ASSERT_MACRO: &str = r#"
fn main(x: Option<u128>) {
    assert!(x.unwrap_or_else(|| Default::default()) == 0, "m");
}
"#;

const OPTION_DEFAULT_INSIDE_ARRAY_MACRO: &str = r#"
fn main(x: Option<u128>) {
    let _a = array![x.unwrap_or_else(|| Default::default())];
}
"#;

#[test]
fn option_default_diagnostics() {
    test_lint_diagnostics!(OPTION_DEFAULT, @"
    Plugin diagnostic: `unwrap_or_else` with a closure returning `Default::default()` detected. Consider using `unwrap_or_default()` instead.
     --> lib.cairo:4:14
        let _y = x.unwrap_or_else(|| Default::default());
                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    ");
}

#[test]
fn option_default_fixer() {
    test_lint_fixer!(OPTION_DEFAULT, @"
    fn main() {
        let x: Option<u128> = Option::None;
        let _y = x.unwrap_or_default();
    }
    ");
}

#[test]
fn result_default_diagnostics() {
    test_lint_diagnostics!(RESULT_DEFAULT, @"
    Plugin diagnostic: `unwrap_or_else` with a closure returning `Default::default()` detected. Consider using `unwrap_or_default()` instead.
     --> lib.cairo:4:14
        let _y = x.unwrap_or_else(|_e| Default::default());
                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    ");
}

#[test]
fn result_default_fixer() {
    test_lint_fixer!(RESULT_DEFAULT, @"
    fn main() {
        let x: Result<u128, felt252> = Result::Err('error');
        let _y = x.unwrap_or_default();
    }
    ");
}

#[test]
fn option_default_with_generic_args_diagnostics() {
    test_lint_diagnostics!(OPTION_DEFAULT_WITH_GENERIC_ARGS, @"
    Plugin diagnostic: `unwrap_or_else` with a closure returning `Default::default()` detected. Consider using `unwrap_or_default()` instead.
     --> lib.cairo:4:14
        let _y = x.unwrap_or_else(|| Default::<u128>::default());
                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    ");
}

#[test]
fn option_default_with_generic_args_fixer() {
    test_lint_fixer!(OPTION_DEFAULT_WITH_GENERIC_ARGS, @"
    fn main() {
        let x: Option<u128> = Option::None;
        let _y = x.unwrap_or_default();
    }
    ");
}

#[test]
fn option_default_in_block_diagnostics() {
    test_lint_diagnostics!(OPTION_DEFAULT_IN_BLOCK, @"
    Plugin diagnostic: `unwrap_or_else` with a closure returning `Default::default()` detected. Consider using `unwrap_or_default()` instead.
     --> lib.cairo:4:14
        let _y = x.unwrap_or_else(|| { Default::default() });
                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    ");
}

#[test]
fn option_default_in_block_fixer() {
    test_lint_fixer!(OPTION_DEFAULT_IN_BLOCK, @"
    fn main() {
        let x: Option<u128> = Option::None;
        let _y = x.unwrap_or_default();
    }
    ");
}

#[test]
fn option_default_derived_struct_diagnostics() {
    test_lint_diagnostics!(OPTION_DEFAULT_DERIVED_STRUCT, @"
    Plugin diagnostic: `unwrap_or_else` with a closure returning `Default::default()` detected. Consider using `unwrap_or_default()` instead.
     --> lib.cairo:10:14
        let _q = p.unwrap_or_else(|| Default::default());
                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    ");
}

#[test]
fn option_default_derived_struct_fixer() {
    test_lint_fixer!(OPTION_DEFAULT_DERIVED_STRUCT, @"
    #[derive(Default, Drop)]
    struct Point {
        x: u32,
        y: u32,
    }

    fn main() {
        let p: Option<Point> = Option::None;
        let _q = p.unwrap_or_default();
    }
    ");
}

#[test]
fn option_default_generic_function_diagnostics() {
    test_lint_diagnostics!(OPTION_DEFAULT_GENERIC_FUNCTION, @"
    Plugin diagnostic: `unwrap_or_else` with a closure returning `Default::default()` detected. Consider using `unwrap_or_default()` instead.
     --> lib.cairo:3:5
        x.unwrap_or_else(|| Default::default())
        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    ");
}

#[test]
fn option_default_generic_function_fixer() {
    test_lint_fixer!(OPTION_DEFAULT_GENERIC_FUNCTION, @"
    fn unwrap_or_zero<T, +Default<T>, +Drop<T>>(x: Option<T>) -> T {
        x.unwrap_or_default()
    }
    ");
}

#[test]
fn option_default_in_trait_function_diagnostics() {
    test_lint_diagnostics!(OPTION_DEFAULT_IN_TRAIT_FUNCTION, @"
    Plugin diagnostic: `unwrap_or_else` with a closure returning `Default::default()` detected. Consider using `unwrap_or_default()` instead.
     --> lib.cairo:4:9
            x.unwrap_or_else(|| Default::default())
            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    ");
}

#[test]
fn option_default_in_trait_function_fixer() {
    test_lint_fixer!(OPTION_DEFAULT_IN_TRAIT_FUNCTION, @"
    trait MyTrait {
        fn from_trait(x: Option<u128>) -> u128 {
            x.unwrap_or_default()
        }
    }
    ");
}

#[test]
fn option_default_in_impl_function_diagnostics() {
    test_lint_diagnostics!(OPTION_DEFAULT_IN_IMPL_FUNCTION, @"
    Plugin diagnostic: `unwrap_or_else` with a closure returning `Default::default()` detected. Consider using `unwrap_or_default()` instead.
     --> lib.cairo:8:9
            x.unwrap_or_else(|| Default::default())
            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    ");
}

#[test]
fn option_default_in_impl_function_fixer() {
    test_lint_fixer!(OPTION_DEFAULT_IN_IMPL_FUNCTION, @"
    trait MyTrait {
        fn from_impl(x: Option<u128>) -> u128;
    }

    impl MyImpl of MyTrait {
        fn from_impl(x: Option<u128>) -> u128 {
            x.unwrap_or_default()
        }
    }
    ");
}

#[test]
fn option_default_inside_expression_diagnostics() {
    test_lint_diagnostics!(OPTION_DEFAULT_INSIDE_EXPRESSION, @"
    Plugin diagnostic: `unwrap_or_else` with a closure returning `Default::default()` detected. Consider using `unwrap_or_default()` instead.
     --> lib.cairo:4:14
        let _y = x.unwrap_or_else(|| Default::default()) + 1;
                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    ");
}

#[test]
fn option_default_inside_expression_fixer() {
    test_lint_fixer!(OPTION_DEFAULT_INSIDE_EXPRESSION, @"
    fn main() {
        let x: Option<u128> = Option::None;
        let _y = x.unwrap_or_default() + 1;
    }
    ");
}

#[test]
fn option_default_function_call_syntax_diagnostics() {
    test_lint_diagnostics!(OPTION_DEFAULT_FUNCTION_CALL_SYNTAX, @"
    Plugin diagnostic: `unwrap_or_else` with a closure returning `Default::default()` detected. Consider using `unwrap_or_default()` instead.
     --> lib.cairo:4:14
        let _y = OptionTrait::unwrap_or_else(x, || Default::default());
                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    ");
}

#[test]
fn option_default_function_call_syntax_fixer() {
    test_lint_fixer!(OPTION_DEFAULT_FUNCTION_CALL_SYNTAX, @"
    fn main() {
        let x: Option<u128> = Option::None;
        let _y = OptionTrait::unwrap_or_default(x);
    }
    ");
}

#[test]
fn result_default_function_call_syntax_diagnostics() {
    test_lint_diagnostics!(RESULT_DEFAULT_FUNCTION_CALL_SYNTAX, @"
    Plugin diagnostic: `unwrap_or_else` with a closure returning `Default::default()` detected. Consider using `unwrap_or_default()` instead.
     --> lib.cairo:4:14
        let _y = ResultTrait::unwrap_or_else(x, |_e| Default::default());
                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    ");
}

#[test]
fn result_default_function_call_syntax_fixer() {
    test_lint_fixer!(RESULT_DEFAULT_FUNCTION_CALL_SYNTAX, @"
    fn main() {
        let x: Result<u128, felt252> = Result::Err('error');
        let _y = ResultTrait::unwrap_or_default(x);
    }
    ");
}

#[test]
fn multiple_defaults_diagnostics() {
    test_lint_diagnostics!(MULTIPLE_DEFAULTS, @"
    Plugin diagnostic: `unwrap_or_else` with a closure returning `Default::default()` detected. Consider using `unwrap_or_default()` instead.
     --> lib.cairo:5:14
        let _a = x.unwrap_or_else(|| Default::default());
                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    Plugin diagnostic: `unwrap_or_else` with a closure returning `Default::default()` detected. Consider using `unwrap_or_default()` instead.
     --> lib.cairo:6:14
        let _b = y.unwrap_or_else(|_e| Default::default());
                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    ");
}

#[test]
fn multiple_defaults_fixer() {
    test_lint_fixer!(MULTIPLE_DEFAULTS, @"
    fn main() {
        let x: Option<u128> = Option::None;
        let y: Result<u128, felt252> = Result::Err('error');
        let _a = x.unwrap_or_default();
        let _b = y.unwrap_or_default();
    }
    ");
}

#[test]
fn option_non_default_literal_diagnostics() {
    test_lint_diagnostics!(OPTION_NON_DEFAULT_LITERAL, @"");
}

#[test]
fn option_non_default_literal_fixer() {
    test_lint_fixer!(OPTION_NON_DEFAULT_LITERAL, @"
    fn main() {
        let x: Option<u128> = Option::None;
        let _y = x.unwrap_or_else(|| 0);
    }
    ");
}

#[test]
fn option_non_default_function_diagnostics() {
    test_lint_diagnostics!(OPTION_NON_DEFAULT_FUNCTION, @"");
}

#[test]
fn option_non_default_function_fixer() {
    test_lint_fixer!(OPTION_NON_DEFAULT_FUNCTION, @"
    fn zero() -> u128 {
        0
    }

    fn main() {
        let x: Option<u128> = Option::None;
        let _y = x.unwrap_or_else(|| zero());
    }
    ");
}

#[test]
fn option_user_function_named_default_diagnostics() {
    test_lint_diagnostics!(OPTION_USER_FUNCTION_NAMED_DEFAULT, @"");
}

#[test]
fn option_user_function_named_default_fixer() {
    test_lint_fixer!(OPTION_USER_FUNCTION_NAMED_DEFAULT, @"
    fn default() -> u128 {
        0
    }

    fn main() {
        let x: Option<u128> = Option::None;
        let _y = x.unwrap_or_else(|| default());
    }
    ");
}

#[test]
fn option_block_with_statements_diagnostics() {
    test_lint_diagnostics!(OPTION_BLOCK_WITH_STATEMENTS, @"");
}

#[test]
fn option_block_with_statements_fixer() {
    test_lint_fixer!(OPTION_BLOCK_WITH_STATEMENTS, @"
    fn main() {
        let x: Option<u128> = Option::None;
        let _y = x.unwrap_or_else(|| {
            let _z: u128 = 1;
            Default::default()
        });
    }
    ");
}

#[test]
fn result_closure_uses_error_diagnostics() {
    test_lint_diagnostics!(RESULT_CLOSURE_USES_ERROR, @"");
}

#[test]
fn result_closure_uses_error_fixer() {
    test_lint_fixer!(RESULT_CLOSURE_USES_ERROR, @"
    fn main() {
        let x: Result<u128, u128> = Result::Err(1);
        let _y = x.unwrap_or_else(|e| e);
    }
    ");
}

#[test]
fn option_closure_in_variable_diagnostics() {
    test_lint_diagnostics!(OPTION_CLOSURE_IN_VARIABLE, @"");
}

#[test]
fn option_closure_in_variable_fixer() {
    test_lint_fixer!(OPTION_CLOSURE_IN_VARIABLE, @"
    fn main() {
        let x: Option<u128> = Option::None;
        let f = || Default::default();
        let _y = x.unwrap_or_else(f);
    }
    ");
}

#[test]
fn option_unwrap_or_default_diagnostics() {
    test_lint_diagnostics!(OPTION_UNWRAP_OR_DEFAULT, @"");
}

#[test]
fn option_unwrap_or_default_fixer() {
    test_lint_fixer!(OPTION_UNWRAP_OR_DEFAULT, @"
    fn main() {
        let x: Option<u128> = Option::None;
        let _y = x.unwrap_or_default();
    }
    ");
}

#[test]
fn unwrap_or_else_with_default_allowed_diagnostics() {
    test_lint_diagnostics!(r#"
    #[allow(unwrap_or_else_with_default)]
    fn main() {
        let x: Option<u128> = Option::None;
        let _y = x.unwrap_or_else(|| Default::default());
    }
    "#, @"");
}

#[test]
fn unwrap_or_else_with_default_allowed_fixer() {
    test_lint_fixer!(r#"
    #[allow(unwrap_or_else_with_default)]
    fn main() {
        let x: Option<u128> = Option::None;
        let _y = x.unwrap_or_else(|| Default::default());
    }
    "#, @"
    #[allow(unwrap_or_else_with_default)]
    fn main() {
        let x: Option<u128> = Option::None;
        let _y = x.unwrap_or_else(|| Default::default());
    }
    ");
}

#[test]
fn option_named_impl_default_diagnostics() {
    test_lint_diagnostics!(OPTION_NAMED_IMPL_DEFAULT, @"");
}

#[test]
fn option_named_impl_default_fixer() {
    test_lint_fixer!(OPTION_NAMED_IMPL_DEFAULT, @"
    impl One of Default<felt252> {
        fn default() -> felt252 {
            1
        }
    }

    fn main() {
        let x: Option<felt252> = Option::None;
        let _y = x.unwrap_or_else(|| One::default());
    }
    ");
}

#[test]
fn option_full_path_default_diagnostics() {
    test_lint_diagnostics!(OPTION_FULL_PATH_DEFAULT, @"
    Plugin diagnostic: `unwrap_or_else` with a closure returning `Default::default()` detected. Consider using `unwrap_or_default()` instead.
     --> lib.cairo:4:14
        let _y = x.unwrap_or_else(|| core::traits::Default::default());
                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    ");
}

#[test]
fn option_full_path_default_fixer() {
    test_lint_fixer!(OPTION_FULL_PATH_DEFAULT, @"
    fn main() {
        let x: Option<u128> = Option::None;
        let _y = x.unwrap_or_default();
    }
    ");
}

#[test]
fn option_default_with_comments_diagnostics() {
    test_lint_diagnostics!(OPTION_DEFAULT_WITH_COMMENTS, @"
    Plugin diagnostic: `unwrap_or_else` with a closure returning `Default::default()` detected. Consider using `unwrap_or_default()` instead.
     --> lib.cairo:5:5
        x.unwrap_or_else(|| Default::default()) // why
        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    ");
}

#[test]
fn option_default_with_comments_fixer() {
    test_lint_fixer!(OPTION_DEFAULT_WITH_COMMENTS, @"
    fn main() -> u128 {
        let x: Option<u128> = Option::None;
        // keep me
        x.unwrap_or_default() // why
    }
    ");
}

#[test]
fn option_default_function_call_syntax_with_comments_diagnostics() {
    test_lint_diagnostics!(OPTION_DEFAULT_FUNCTION_CALL_SYNTAX_WITH_COMMENTS, @"
    Plugin diagnostic: `unwrap_or_else` with a closure returning `Default::default()` detected. Consider using `unwrap_or_default()` instead.
     --> lib.cairo:5:5
        OptionTrait::unwrap_or_else(x, || Default::default()) // why
        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    ");
}

#[test]
fn option_default_function_call_syntax_with_comments_fixer() {
    test_lint_fixer!(OPTION_DEFAULT_FUNCTION_CALL_SYNTAX_WITH_COMMENTS, @"
    fn main() -> u128 {
        let x: Option<u128> = Option::None;
        // keep me
        OptionTrait::unwrap_or_default(x) // why
    }
    ");
}

#[test]
fn option_default_with_comment_in_receiver_diagnostics() {
    test_lint_diagnostics!(OPTION_DEFAULT_WITH_COMMENT_IN_RECEIVER, @"
    Plugin diagnostic: `unwrap_or_else` with a closure returning `Default::default()` detected. Consider using `unwrap_or_default()` instead.
     --> lib.cairo:4:5-6:46
          x
     _____^
    |         // keep me too
    |         .unwrap_or_else(|| Default::default())
    |______________________________________________^
    ");
}

#[test]
fn option_default_with_comment_in_receiver_fixer() {
    test_lint_fixer!(OPTION_DEFAULT_WITH_COMMENT_IN_RECEIVER, @"
    fn main() -> u128 {
        let x: Option<u128> = Option::None;
        x // keep me too
        .unwrap_or_default()
    }
    ");
}

#[test]
fn option_default_with_comment_in_closure_diagnostics() {
    test_lint_diagnostics!(OPTION_DEFAULT_WITH_COMMENT_IN_CLOSURE, @"
    Plugin diagnostic: `unwrap_or_else` with a closure returning `Default::default()` detected. Consider using `unwrap_or_default()` instead.
     --> lib.cairo:4:5-8:9
          x
     _____^
    | ...
    |         )
    |_________^
    ");
}

#[test]
fn option_default_with_comment_in_closure_fixer() {
    test_lint_fixer!(OPTION_DEFAULT_WITH_COMMENT_IN_CLOSURE, @"
    fn main() -> u128 {
        let x: Option<u128> = Option::None;
        x.unwrap_or_else(
            // zero is fine here
            || Default::default(),
        )
    }
    ");
}

#[test]
fn option_default_inside_assert_macro_diagnostics() {
    test_lint_diagnostics!(OPTION_DEFAULT_INSIDE_ASSERT_MACRO, @"");
}

#[test]
fn option_default_inside_assert_macro_fixer() {
    test_lint_fixer!(OPTION_DEFAULT_INSIDE_ASSERT_MACRO, @r#"
    fn main(x: Option<u128>) {
        assert!(x.unwrap_or_else(|| Default::default()) == 0, "m");
    }
    "#);
}

#[test]
fn option_default_inside_array_macro_diagnostics() {
    test_lint_diagnostics!(OPTION_DEFAULT_INSIDE_ARRAY_MACRO, @"");
}

#[test]
fn option_default_inside_array_macro_fixer() {
    test_lint_fixer!(OPTION_DEFAULT_INSIDE_ARRAY_MACRO, @"
    fn main(x: Option<u128>) {
        let _a = array![x.unwrap_or_else(|| Default::default())];
    }
    ");
}
