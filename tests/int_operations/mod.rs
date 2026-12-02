use crate::{test_lint_diagnostics, test_lint_fixer};

const INT_GE_PLUS_ONE: &str = r#"
fn main() {
    let x: u32 = 1;
    let y: u32 = 1;
    if x >= y + 1 {}
}
"#;

const INT_GT_PLUS_ONE_ALLOWED: &str = r#"
fn main() {
    let x: u32 = 1;
    let y: u32 = 1;
    #[allow(int_ge_plus_one)]
    if x >= y + 1 {}
}
"#;

const INT_GT_PLUS_ONE: &str = r#"
fn main() {
    let x: u32 = 1;
    let y: u32 = 1;
    if x > y + 1 {}
}
"#;

const INT_GE_MIN_ONE: &str = r#"
fn main() {
    let x: u32 = 1;
    let y: u32 = 1;
    if x - 1 >= y {}
}
"#;

const INT_GE_MIN_ONE_ALLOWED: &str = r#"
#[allow(int_ge_min_one)]
fn main() {
    let x: u32 = 1;
    let y: u32 = 1;
    if x - 1 >= y {}
}
"#;

const INT_GT_MIN_ONE: &str = r#"
fn main() {
    let x: u32 = 1;
    let y: u32 = 1;
    if x - 1 > y {}
}
"#;

const INT_LE_PLUS_ONE: &str = r#"
fn main() {
    let x: u32 = 1;
    let y: u32 = 1;
    if x + 1 <= y {}
}
"#;

const INT_LE_PLUS_ONE_ALLOWED: &str = r#"
#[allow(int_le_plus_one)]
fn main() {
    let x: u32 = 1;
    let y: u32 = 1;
    if x + 1 <= y {}
}
"#;

const INT_LE_PLUS_ONE_NOT: &str = r#"
fn f() -> u32 {
    2
}
fn main() {
    let x: u32 = 1;
    let y: u32 = 1;
    if x + f() <= y {}
}
"#;

const INT_LT_PLUS_ONE: &str = r#"
fn main() {
    let x: u32 = 1;
    let y: u32 = 1;
    if x + 1 < y {}
}
"#;

const INT_LE_MIN_ONE: &str = r#"
fn main() {
    let x: u32 = 1;
    let y: u32 = 1;
    if x <= y - 1 {}
}
"#;

const INT_LE_MIN_ONE_ALLOWED: &str = r#"
#[allow(int_le_min_one)]
fn main() {
    let x: u32 = 1;
    let y: u32 = 1;
    if x <= y - 1 {}
}
"#;

const INT_LT_MIN_ONE: &str = r#"
fn main() {
    let x: u32 = 1;
    let y: u32 = 1;
    if x < y - 1 {}
}
"#;

#[test]
fn int_ge_plus_one_diagnostics() {
    test_lint_diagnostics!(INT_GE_PLUS_ONE, @r"
    Plugin diagnostic: Unnecessary add operation in integer >= comparison. Use simplified comparison.
     --> lib.cairo:5:8
        if x >= y + 1 {}
           ^^^^^^^^^^
    ");
}

#[test]
fn int_ge_plus_one_fixer() {
    test_lint_fixer!(INT_GE_PLUS_ONE, @r#"
    fn main() {
        let x: u32 = 1;
        let y: u32 = 1;
        if x > y {}
    }
    "#);
}

#[test]
fn int_gt_plus_one_allowed_diagnostics() {
    test_lint_diagnostics!(INT_GT_PLUS_ONE_ALLOWED, @r#"
    "#);
}

#[test]
fn int_gt_plus_one_allowed_fixer() {
    test_lint_fixer!(INT_GT_PLUS_ONE_ALLOWED, @r#"
    fn main() {
        let x: u32 = 1;
        let y: u32 = 1;
        #[allow(int_ge_plus_one)]
        if x >= y + 1 {}
    }
    "#);
}

#[test]
fn int_gt_plus_one_diagnostics() {
    test_lint_diagnostics!(INT_GT_PLUS_ONE, @r#"
    "#);
}

#[test]
fn int_gt_plus_one_fixer() {
    test_lint_fixer!(INT_GT_PLUS_ONE, @r#"
    fn main() {
        let x: u32 = 1;
        let y: u32 = 1;
        if x > y + 1 {}
    }
    "#);
}

#[test]
fn int_ge_min_one_diagnostics() {
    test_lint_diagnostics!(INT_GE_MIN_ONE, @r"
    Plugin diagnostic: Unnecessary sub operation in integer >= comparison. Use simplified comparison.
     --> lib.cairo:5:8
        if x - 1 >= y {}
           ^^^^^^^^^^
    ");
}

#[test]
fn int_ge_min_one_fixer() {
    test_lint_fixer!(INT_GE_MIN_ONE, @r#"
    fn main() {
        let x: u32 = 1;
        let y: u32 = 1;
        if x > y {}
    }
    "#);
}

#[test]
fn int_ge_min_one_allowed_diagnostics() {
    test_lint_diagnostics!(INT_GE_MIN_ONE_ALLOWED, @"");
}

#[test]
fn int_ge_min_one_allowed_fixer() {
    test_lint_fixer!(INT_GE_MIN_ONE_ALLOWED, @r#"
    #[allow(int_ge_min_one)]
    fn main() {
        let x: u32 = 1;
        let y: u32 = 1;
        if x - 1 >= y {}
    }
    "#);
}

#[test]
fn int_gt_min_one_diagnostics() {
    test_lint_diagnostics!(INT_GT_MIN_ONE, @r#"
    "#);
}

#[test]
fn int_gt_min_one_fixer() {
    test_lint_fixer!(INT_GT_MIN_ONE, @r#"
    fn main() {
        let x: u32 = 1;
        let y: u32 = 1;
        if x - 1 > y {}
    }
    "#);
}

#[test]
fn int_le_plus_one_diagnostics() {
    test_lint_diagnostics!(INT_LE_PLUS_ONE, @r"
    Plugin diagnostic: Unnecessary add operation in integer <= comparison. Use simplified comparison.
     --> lib.cairo:5:8
        if x + 1 <= y {}
           ^^^^^^^^^^
    ");
}

#[test]
fn int_le_plus_one_not_diagnostics() {
    test_lint_diagnostics!(INT_LE_PLUS_ONE_NOT, @r"");
}

#[test]
fn int_le_plus_one_fixer() {
    test_lint_fixer!(INT_LE_PLUS_ONE, @r#"
    fn main() {
        let x: u32 = 1;
        let y: u32 = 1;
        if x < y {}
    }
    "#);
}

#[test]
fn int_le_plus_one_allowed_diagnostics() {
    test_lint_diagnostics!(INT_LE_PLUS_ONE_ALLOWED, @"");
}

#[test]
fn int_le_plus_one_allowed_fixer() {
    test_lint_fixer!(INT_LE_PLUS_ONE_ALLOWED, @r#"
    #[allow(int_le_plus_one)]
    fn main() {
        let x: u32 = 1;
        let y: u32 = 1;
        if x + 1 <= y {}
    }
    "#);
}

#[test]
fn int_lt_plus_one_diagnostics() {
    test_lint_diagnostics!(INT_LT_PLUS_ONE, @r#"
    "#);
}

#[test]
fn int_lt_plus_one_fixer() {
    test_lint_fixer!(INT_LT_PLUS_ONE, @r#"
    fn main() {
        let x: u32 = 1;
        let y: u32 = 1;
        if x + 1 < y {}
    }
    "#);
}

#[test]
fn int_le_min_one_diagnostics() {
    test_lint_diagnostics!(INT_LE_MIN_ONE, @r"
    Plugin diagnostic: Unnecessary sub operation in integer <= comparison. Use simplified comparison.
     --> lib.cairo:5:8
        if x <= y - 1 {}
           ^^^^^^^^^^
    ");
}

#[test]
fn int_le_min_one_fixer() {
    test_lint_fixer!(INT_LE_MIN_ONE, @r#"
    fn main() {
        let x: u32 = 1;
        let y: u32 = 1;
        if x < y {}
    }
    "#);
}

#[test]
fn int_le_min_one_allowed_diagnostics() {
    test_lint_diagnostics!(INT_LE_MIN_ONE_ALLOWED, @"");
}

#[test]
fn int_le_min_one_allowed_fixer() {
    test_lint_fixer!(INT_LE_MIN_ONE_ALLOWED, @r#"
    #[allow(int_le_min_one)]
    fn main() {
        let x: u32 = 1;
        let y: u32 = 1;
        if x <= y - 1 {}
    }
    "#);
}

#[test]
fn int_lt_min_one_diagnostics() {
    test_lint_diagnostics!(INT_LT_MIN_ONE, @r#"
    "#);
}

#[test]
fn int_lt_min_one_fixer() {
    test_lint_fixer!(INT_LT_MIN_ONE, @r#"
    fn main() {
        let x: u32 = 1;
        let y: u32 = 1;
        if x < y - 1 {}
    }
    "#);
}

// The lints only apply to `+ 1` / `- 1` in the right position. Another operator with
// a literal `1` must not trigger them, or the fixer rewrites the comparison into one
// with a different meaning (`x >= y - 1` is not `x > y`).
const INT_GE_MINUS_ONE_ON_RHS: &str = r#"
fn main() {
    let x: u32 = 1;
    let y: u32 = 1;
    if x >= y - 1 {}
}
"#;

const INT_GE_PLUS_ONE_ON_LHS: &str = r#"
fn main() {
    let x: u32 = 1;
    let y: u32 = 1;
    if x + 1 >= y {}
}
"#;

const INT_LE_MINUS_ONE_ON_LHS: &str = r#"
fn main() {
    let x: u32 = 1;
    let y: u32 = 1;
    if x - 1 <= y {}
}
"#;

const INT_LE_PLUS_ONE_ON_RHS: &str = r#"
fn main() {
    let x: u32 = 1;
    let y: u32 = 1;
    if x <= y + 1 {}
}
"#;

#[test]
fn int_ge_minus_one_on_rhs_diagnostics() {
    test_lint_diagnostics!(INT_GE_MINUS_ONE_ON_RHS, @r"");
}

#[test]
fn int_ge_minus_one_on_rhs_fixer() {
    test_lint_fixer!(INT_GE_MINUS_ONE_ON_RHS, @r#"
    fn main() {
        let x: u32 = 1;
        let y: u32 = 1;
        if x >= y - 1 {}
    }
    "#);
}

#[test]
fn int_ge_plus_one_on_lhs_diagnostics() {
    test_lint_diagnostics!(INT_GE_PLUS_ONE_ON_LHS, @r"");
}

#[test]
fn int_ge_plus_one_on_lhs_fixer() {
    test_lint_fixer!(INT_GE_PLUS_ONE_ON_LHS, @r#"
    fn main() {
        let x: u32 = 1;
        let y: u32 = 1;
        if x + 1 >= y {}
    }
    "#);
}

#[test]
fn int_le_minus_one_on_lhs_diagnostics() {
    test_lint_diagnostics!(INT_LE_MINUS_ONE_ON_LHS, @r"");
}

#[test]
fn int_le_minus_one_on_lhs_fixer() {
    test_lint_fixer!(INT_LE_MINUS_ONE_ON_LHS, @r#"
    fn main() {
        let x: u32 = 1;
        let y: u32 = 1;
        if x - 1 <= y {}
    }
    "#);
}

#[test]
fn int_le_plus_one_on_rhs_diagnostics() {
    test_lint_diagnostics!(INT_LE_PLUS_ONE_ON_RHS, @r"");
}

#[test]
fn int_le_plus_one_on_rhs_fixer() {
    test_lint_fixer!(INT_LE_PLUS_ONE_ON_RHS, @r#"
    fn main() {
        let x: u32 = 1;
        let y: u32 = 1;
        if x <= y + 1 {}
    }
    "#);
}
