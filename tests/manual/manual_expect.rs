use crate::{test_lint_diagnostics, test_lint_fixer};

const TEST_IF_LET_WITH_COMMENT_IN_IF_BLOCK: &str = r#"
fn main() {
    let foo: Option<i32> = Option::None;
    let _foo = if let Option::Some(x) = foo {
        // keep this
        x
    } else {
        core::panic_with_felt252('err')
    };
}
"#;

const TEST_CORE_PANIC_WITH_FELT252: &str = r#"
fn main() {
    let foo: Option::<i32> = Option::None;
    // This is just a variable.
    let _foo = match foo {
        Option::Some(x) => x,
        Option::None => core::panic_with_felt252('err'),
    };
}
"#;

const TEST_PANIC_WITH_FELT252: &str = r#"
use core::panic_with_felt252;
fn main() {
    let foo: Option::<i32> = Option::None;
    // This is just a variable.
    let _foo = match foo {
        Option::Some(x) => x,
        Option::None => panic_with_felt252('err'),
    };
}
"#;

const TEST_WITH_ENUM_ERROR: &str = r#"
mod Error {
    pub const Error: felt252 = 'this is an err';
}
fn main() {
    let foo: Option::<i32> = Option::None;
    // This is just a variable.
    let _foo = match foo {
        Option::Some(x) => x,
        Option::None => core::panic_with_felt252(Error::Error),
    };
}
"#;

const TEST_WITH_COMMENT_IN_SOME: &str = r#"
fn main() {
    let foo: Option::<i32> = Option::None;
    // This is just a variable.
    let _foo = match foo {
        Option::Some(x) => {
            // do something
            x
        },
        Option::None => core::panic_with_felt252('err'),
    };
}
"#;

const TEST_WITH_COMMENT_IN_NONE: &str = r#"
fn main() {
    let foo: Option::<i32> = Option::None;
    // This is just a variable.
    let _foo = match foo {
        Option::Some(x) => x,
        Option::None =>
        {
            // do something
            core::panic_with_felt252('err')
        },
    };
}
"#;

const TEST_MATCH_EXPRESSION_IS_A_FUNCTION: &str = r#"
fn foo(a: u256) -> Option<u256> {
    Option::Some(a)
}
fn main() {
    let a: u256 = 0;
    // This is just a variable.
    let _a = match foo(a) {
        Option::Some(value) => value,
        Option::None => core::panic_with_felt252('err')
    };
}
"#;

const TEST_MANUAL_IF: &str = r#"
fn main() {
    let opt_val: Option<i32> = Option::None;
    // This is just a variable.
    let _a = if let Option::Some(val) = opt_val {
        val
    } else {
        core::panic_with_felt252('panic')
    };
}
"#;

const TEST_MANUAL_IF_ALLOWED: &str = r#"
fn main() {
    let opt_val: Option<i32> = Option::None;
    #[allow(manual_expect)]
    // This is just a variable.
    let _a = if let Option::Some(val) = opt_val {
        val
    } else {
        core::panic_with_felt252('panic')
    };
}
"#;

const TEST_MANUAL_IF_WITH_ADDITIONAL_INSTRUCTIONS: &str = r#"
fn main() {
    let opt_val: Option<i32> = Option::None;
    // This is just a variable.
    let _a = if let Option::Some(val) = opt_val {
        let val = val + 1;
        val
    } else {
        core::panic_with_felt252('panic')
    };
}
"#;

const TEST_MANUAL_RESULT_IF: &str = r#"
fn main() {
    let res_val: Result<i32> = Result::Err('err');
    // This is just a variable.
    let _a = if let Result::Ok(x) = res_val {
        x
    } else {
        core::panic_with_felt252('err')
    };
}
"#;

const TEST_MANUAL_MATCH_RESULT: &str = r#"
fn main() {
    let res_val: Result<i32> = Result::Err('err');
    // This is just a variable.
    let _a = match res_val {
        Result::Ok(val) => val,
        Result::Err(_) => core::panic_with_felt252('error')
    };
}
"#;

const TEST_MANUAL_MATCH_RESULT_WITH_UNWRAPPED_ERROR: &str = r#"
fn main() {
    let res_val: Result<i32> = Result::Err('err');
    // This is just a variable.
    let _a = match res_val {
        Result::Ok(val) => val,
        Result::Err(err) => core::panic_with_felt252(err)
    };
}
"#;

const TEST_MANUAL_MATCH_RESULT_WITH_UNWRAPPED_AND_IGNORED_ERROR: &str = r#"
fn main() {
    let res_val: Result<i32> = Result::Err('err');
    // This is just a variable.
    let panic_value = 'abc';
    let _a = match res_val {
        Result::Ok(val) => val,
        Result::Err(_err) => core::panic_with_felt252(panic_value)
    };
}
"#;

const TEST_MANUAL_MATCH_RESULT_WITH_UNWRAPPED_AND_UNUSED_ERROR: &str = r#"
fn main() {
    let res_val: Result<i32> = Result::Err('err');
    // This is just a variable.
    let panic_value = 'abc';
    let _a = match res_val {
        Result::Ok(val) => val,
        Result::Err(err) => core::panic_with_felt252(panic_value)
    };
}
"#;

const TEST_CORE_PANIC_WITH_FELT252_BLOCK: &str = r#"
fn main() {
    let foo: Option<i32> = Option::None;
    // This is just a variable.
    let _foo = match foo {
        Option::Some(x) => {
            x
        },
        Option::None => {
            core::panic_with_felt252('err')
        },
    };
}
"#;

const TEST_MATCH_WITH_REVERSED_ARMS_OPTION: &str = r#"
fn main() {
    let a: Option<usize> = Option::None;
    let _ = match a {
        Option::None => core::panic_with_felt252('other-error'),
        Option::Some(v) => v,
    };
}
"#;

const TEST_MATCH_WITH_REVERSED_ARMS_RESULT: &str = r#"
fn main() {
    let a: Result<usize> = Result::Err('error');
    let _ = match a {
        Result::Err(_) => core::panic_with_felt252('other-error'),
        Result::Ok(v) => v,
    };
}
"#;

#[test]
fn test_core_panic_with_felt252_diagnostics() {
    test_lint_diagnostics!(TEST_CORE_PANIC_WITH_FELT252, @r"
    Plugin diagnostic: Manual match for expect detected. Consider using `expect()` instead
     --> lib.cairo:5:16-8:5
          let _foo = match foo {
     ________________^
    | ...
    |     };
    |_____^
    ");
}

#[test]
fn test_core_panic_with_felt252_fixer() {
    test_lint_fixer!(TEST_CORE_PANIC_WITH_FELT252, @r"
    fn main() {
        let foo: Option<i32> = Option::None;
        // This is just a variable.
        let _foo = foo.expect('err');
    }
    ");
}

#[test]
fn test_panic_with_felt252_diagnostics() {
    test_lint_diagnostics!(TEST_PANIC_WITH_FELT252, @r"
    Plugin diagnostic: Manual match for expect detected. Consider using `expect()` instead
     --> lib.cairo:6:16-9:5
          let _foo = match foo {
     ________________^
    | ...
    |     };
    |_____^
    ");
}

#[test]
fn test_panic_with_felt252_fixer() {
    test_lint_fixer!(TEST_PANIC_WITH_FELT252, @r"
    use core::panic_with_felt252;
    fn main() {
        let foo: Option<i32> = Option::None;
        // This is just a variable.
        let _foo = foo.expect('err');
    }
    ");
}

#[test]
fn test_with_enum_error_diagnostics() {
    test_lint_diagnostics!(TEST_WITH_ENUM_ERROR, @r"
    Plugin diagnostic: Manual match for expect detected. Consider using `expect()` instead
     --> lib.cairo:8:16-11:5
          let _foo = match foo {
     ________________^
    | ...
    |     };
    |_____^
    ");
}

#[test]
fn test_with_enum_error_fixer() {
    test_lint_fixer!(TEST_WITH_ENUM_ERROR, @r"
    mod Error {
        pub const Error: felt252 = 'this is an err';
    }
    fn main() {
        let foo: Option<i32> = Option::None;
        // This is just a variable.
        let _foo = foo.expect(Error::Error);
    }
    ");
}

#[test]
fn test_with_comment_in_some_diagnostics() {
    test_lint_diagnostics!(TEST_WITH_COMMENT_IN_SOME, @r"
    Plugin diagnostic: Manual match for expect detected. Consider using `expect()` instead
     --> lib.cairo:5:16-11:5
          let _foo = match foo {
     ________________^
    | ...
    |     };
    |_____^
    ");
}

#[test]
fn test_with_comment_in_some_fixer() {
    test_lint_fixer!(TEST_WITH_COMMENT_IN_SOME, @r"
    fn main() {
        let foo: Option<i32> = Option::None;
        // This is just a variable.
        let _foo = match foo {
            Option::Some(x) => {
                // do something
                x
            },
            Option::None => core::panic_with_felt252('err'),
        };
    }
    ");
}

#[test]
fn test_with_comment_in_none_diagnostics() {
    test_lint_diagnostics!(TEST_WITH_COMMENT_IN_NONE, @r"
    Plugin diagnostic: Manual match for expect detected. Consider using `expect()` instead
     --> lib.cairo:5:16-12:5
          let _foo = match foo {
     ________________^
    | ...
    |     };
    |_____^
    ");
}

#[test]
fn test_with_comment_in_none_fixer() {
    test_lint_fixer!(TEST_WITH_COMMENT_IN_NONE, @r"
    fn main() {
        let foo: Option<i32> = Option::None;
        // This is just a variable.
        let _foo = match foo {
            Option::Some(x) => x,
            Option::None => {
                // do something
                core::panic_with_felt252('err')
            },
        };
    }
    ");
}

#[test]
fn test_match_expression_is_a_function_diagnostics() {
    test_lint_diagnostics!(TEST_MATCH_EXPRESSION_IS_A_FUNCTION, @r"
    Plugin diagnostic: Manual match for expect detected. Consider using `expect()` instead
     --> lib.cairo:8:14-11:5
          let _a = match foo(a) {
     ______________^
    | ...
    |     };
    |_____^
    ");
}

#[test]
fn test_match_expression_is_a_function_fixer() {
    test_lint_fixer!(TEST_MATCH_EXPRESSION_IS_A_FUNCTION, @r"
    fn foo(a: u256) -> Option<u256> {
        Option::Some(a)
    }
    fn main() {
        let a: u256 = 0;
        // This is just a variable.
        let _a = foo(a).expect('err');
    }
    ");
}

#[test]
fn test_manual_if_diagnostics() {
    test_lint_diagnostics!(TEST_MANUAL_IF, @r"
    Plugin diagnostic: Manual match for expect detected. Consider using `expect()` instead
     --> lib.cairo:5:14-9:5
          let _a = if let Option::Some(val) = opt_val {
     ______________^
    | ...
    |     };
    |_____^
    ");
}

#[test]
fn test_manual_if_fixer() {
    test_lint_fixer!(TEST_MANUAL_IF, @r"
    fn main() {
        let opt_val: Option<i32> = Option::None;
        // This is just a variable.
        let _a = opt_val.expect('panic');
    }
    ");
}

#[test]
fn test_manual_if_allowed_diagnostics() {
    test_lint_diagnostics!(TEST_MANUAL_IF_ALLOWED, @r#"
    "#);
}

#[test]
fn test_manual_if_allowed_fixer() {
    test_lint_fixer!(TEST_MANUAL_IF_ALLOWED, @r"
    fn main() {
        let opt_val: Option<i32> = Option::None;
        #[allow(manual_expect)]
        // This is just a variable.
        let _a = if let Option::Some(val) = opt_val {
            val
        } else {
            core::panic_with_felt252('panic')
        };
    }
    ");
}

#[test]
fn test_manual_if_with_additional_instructions_diagnostics() {
    test_lint_diagnostics!(TEST_MANUAL_IF_WITH_ADDITIONAL_INSTRUCTIONS, @r#"
    "#);
}

#[test]
fn test_manual_if_with_additional_instructions_fixer() {
    test_lint_fixer!(TEST_MANUAL_IF_WITH_ADDITIONAL_INSTRUCTIONS, @r"
    fn main() {
        let opt_val: Option<i32> = Option::None;
        // This is just a variable.
        let _a = if let Option::Some(val) = opt_val {
            let val = val + 1;
            val
        } else {
            core::panic_with_felt252('panic')
        };
    }
    ");
}

#[test]
fn test_manual_result_if_diagnostics() {
    test_lint_diagnostics!(TEST_MANUAL_RESULT_IF, @r"
    Plugin diagnostic: Manual match for expect detected. Consider using `expect()` instead
     --> lib.cairo:5:14-9:5
          let _a = if let Result::Ok(x) = res_val {
     ______________^
    | ...
    |     };
    |_____^
    ");
}

#[test]
fn test_manual_result_if_fixer() {
    test_lint_fixer!(TEST_MANUAL_RESULT_IF, @r"
    fn main() {
        let res_val: Result<i32> = Result::Err('err');
        // This is just a variable.
        let _a = res_val.expect('err');
    }
    ");
}

#[test]
fn test_manual_match_result_diagnostics() {
    test_lint_diagnostics!(TEST_MANUAL_MATCH_RESULT, @r"
    Plugin diagnostic: Manual match for expect detected. Consider using `expect()` instead
     --> lib.cairo:5:14-8:5
          let _a = match res_val {
     ______________^
    | ...
    |     };
    |_____^
    ");
}

#[test]
fn test_manual_match_result_fixer() {
    test_lint_fixer!(TEST_MANUAL_MATCH_RESULT, @r"
    fn main() {
        let res_val: Result<i32> = Result::Err('err');
        // This is just a variable.
        let _a = res_val.expect('error');
    }
    ");
}

#[test]
fn test_manual_match_result_with_unwrapped_error_diagnostics() {
    test_lint_diagnostics!(TEST_MANUAL_MATCH_RESULT_WITH_UNWRAPPED_ERROR, @r"");
}

#[test]
fn test_manual_match_result_with_unwrapped_and_ignored_error_diagnostics() {
    test_lint_diagnostics!(TEST_MANUAL_MATCH_RESULT_WITH_UNWRAPPED_AND_IGNORED_ERROR, @r"
    Plugin diagnostic: Manual match for expect detected. Consider using `expect()` instead
     --> lib.cairo:6:14-9:5
          let _a = match res_val {
     ______________^
    | ...
    |     };
    |_____^
    ");
}

#[test]
fn test_manual_match_result_with_unwrapped_and_unused_error_diagnostics() {
    test_lint_diagnostics!(TEST_MANUAL_MATCH_RESULT_WITH_UNWRAPPED_AND_UNUSED_ERROR, @r"
    Unused variable. Consider ignoring by prefixing with `_`.
     --> lib.cairo:8:21
            Result::Err(err) => core::panic_with_felt252(panic_value)
                        ^^^
    Plugin diagnostic: Manual match for expect detected. Consider using `expect()` instead
     --> lib.cairo:6:14-9:5
          let _a = match res_val {
     ______________^
    | ...
    |     };
    |_____^
    ");
}

#[test]
fn test_manual_match_result_with_unwrapped_and_ignored_error_fixer() {
    test_lint_fixer!(TEST_MANUAL_MATCH_RESULT_WITH_UNWRAPPED_AND_IGNORED_ERROR, @r"
    fn main() {
        let res_val: Result<i32> = Result::Err('err');
        // This is just a variable.
        let panic_value = 'abc';
        let _a = res_val.expect(panic_value);
    }
    ");
}

#[test]
fn test_core_panic_with_felt252_block_diagnostics() {
    test_lint_diagnostics!(TEST_CORE_PANIC_WITH_FELT252_BLOCK, @r"
    Plugin diagnostic: Manual match for expect detected. Consider using `expect()` instead
     --> lib.cairo:5:16-12:5
          let _foo = match foo {
     ________________^
    | ...
    |     };
    |_____^
    ");
}

#[test]
fn test_core_panic_with_felt252_block_fixer() {
    test_lint_fixer!(TEST_CORE_PANIC_WITH_FELT252_BLOCK, @r"
    fn main() {
        let foo: Option<i32> = Option::None;
        // This is just a variable.
        let _foo = foo.expect('err');
    }
    ");
}

#[test]
fn match_with_reversed_arms_option_diagnostics() {
    test_lint_diagnostics!(TEST_MATCH_WITH_REVERSED_ARMS_OPTION, @r"
    Plugin diagnostic: Manual match for expect detected. Consider using `expect()` instead
     --> lib.cairo:4:13-7:5
          let _ = match a {
     _____________^
    | ...
    |     };
    |_____^
    ");
}

#[test]
fn match_with_reversed_arms_option_fixer() {
    test_lint_fixer!(TEST_MATCH_WITH_REVERSED_ARMS_OPTION, @r"
    fn main() {
        let a: Option<usize> = Option::None;
        let _ = a.expect('other-error');
    }
    ");
}

#[test]
fn match_with_reversed_arms_result_diagnostics() {
    test_lint_diagnostics!(TEST_MATCH_WITH_REVERSED_ARMS_RESULT, @r"
    Plugin diagnostic: Manual match for expect detected. Consider using `expect()` instead
     --> lib.cairo:4:13-7:5
          let _ = match a {
     _____________^
    | ...
    |     };
    |_____^
    ");
}

#[test]
fn match_with_reversed_arms_result_fixer() {
    test_lint_fixer!(TEST_MATCH_WITH_REVERSED_ARMS_RESULT, @r"
    fn main() {
        let a: Result<usize> = Result::Err('error');
        let _ = a.expect('other-error');
    }
    ");
}

#[test]
fn test_if_let_with_comment_in_if_block_diagnostics() {
    test_lint_diagnostics!(TEST_IF_LET_WITH_COMMENT_IN_IF_BLOCK, @r"
    Plugin diagnostic: Manual match for expect detected. Consider using `expect()` instead
     --> lib.cairo:4:16-9:5
          let _foo = if let Option::Some(x) = foo {
     ________________^
    | ...
    |     };
    |_____^
    ");
}

#[test]
fn test_if_let_with_comment_in_if_block_fixer() {
    test_lint_fixer!(TEST_IF_LET_WITH_COMMENT_IN_IF_BLOCK, @r"
    fn main() {
        let foo: Option<i32> = Option::None;
        let _foo = if let Option::Some(x) = foo {
            // keep this
            x
        } else {
            core::panic_with_felt252('err')
        };
    }
    ");
}
