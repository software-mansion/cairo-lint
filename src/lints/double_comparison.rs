use std::collections::HashSet;

use cairo_lang_defs::ids::ModuleItemId;
use cairo_lang_defs::plugin::PluginDiagnostic;
use cairo_lang_diagnostics::Severity;
use cairo_lang_filesystem::ids::SmolStrId;
use cairo_lang_semantic::{
    Arenas, Expr, ExprFunctionCall, ExprFunctionCallArg, ExprLogicalOperator, LogicalOperator,
};
use cairo_lang_syntax::node::ast::{BinaryOperator, Expr as AstExpr};

use cairo_lang_syntax::node::{SyntaxNode, TypedStablePtr, TypedSyntaxNode};

use super::function_trait_name_from_fn_id;
use crate::context::{CairoLintKind, Lint};

use crate::fixer::InternalFix;
use crate::lints::{EQ, GE, GT, LE, LT};
use crate::queries::{get_all_function_bodies, get_all_logical_operator_expressions};
use salsa::Database;

pub struct ImpossibleComparison;

/// ## What it does
///
/// Checks for impossible comparisons. Those ones always return false.
///
/// ## Example
///
/// Here is an example of impossible comparison:
///
/// ```cairo
/// fn main() {
///     let x: u32 = 1;
///     if x > 200 && x < 100 {
///         //impossible to reach
///     }
/// }
/// ```
impl Lint for ImpossibleComparison {
    fn allowed_name(&self) -> &'static str {
        "impossible_comparison"
    }

    fn diagnostic_message(&self) -> &'static str {
        "Impossible condition, always false"
    }

    fn kind(&self) -> CairoLintKind {
        CairoLintKind::ImpossibleComparison
    }
}

pub struct SimplifiableComparison;

/// ## What it does
///
/// Checks for double comparisons that can be simplified.
/// Those are comparisons that can be simplified to a single comparison.
///
/// ## Example
///
/// ```cairo
/// fn main() -> bool {
///     let x = 5_u32;
///     let y = 10_u32;
///     if x == y || x > y {
///         true
///     } else {
///         false
///     }
/// }
/// ```
///
/// The above code can be simplified to:
///
/// ```cairo
/// fn main() -> bool {
///     let x = 5_u32;
///     let y = 10_u32;
///     if x >= y {
///         true
///     } else {
///         false
///     }
/// }
/// ```
impl Lint for SimplifiableComparison {
    fn allowed_name(&self) -> &'static str {
        "simplifiable_comparison"
    }

    fn diagnostic_message(&self) -> &'static str {
        "This double comparison can be simplified."
    }

    fn kind(&self) -> CairoLintKind {
        CairoLintKind::DoubleComparison
    }

    fn has_fixer(&self) -> bool {
        true
    }

    fn fix<'db>(&self, db: &'db dyn Database, node: SyntaxNode<'db>) -> Option<InternalFix<'db>> {
        fix_simplifiable_comparison(db, node)
    }

    fn fix_message(&self) -> Option<&'static str> {
        Some("Simplify to single comparison")
    }
}

pub struct RedundantComparison;

/// ## What it does
///
/// Checks for double comparisons that are redundant. Those are comparisons that can be simplified to a single comparison.
///
/// ## Example
///
/// ```cairo
/// fn main() -> bool {
///     let x = 5_u32;
///     let y = 10_u32;
///     if x >= y || x <= y {
///         true
///     } else {
///         false
///     }
/// }
/// ```
///
/// Could be simplified to just:
///
/// ```cairo
/// fn main() -> bool {
///     let x = 5_u32;
///     let y = 10_u32;
///     true
/// }
/// ```
impl Lint for RedundantComparison {
    fn allowed_name(&self) -> &'static str {
        "redundant_comparison"
    }

    fn diagnostic_message(&self) -> &'static str {
        "Redundant double comparison found. Consider simplifying to a single comparison."
    }

    fn kind(&self) -> CairoLintKind {
        CairoLintKind::DoubleComparison
    }

    fn has_fixer(&self) -> bool {
        true
    }

    fn fix<'db>(&self, db: &'db dyn Database, node: SyntaxNode<'db>) -> Option<InternalFix<'db>> {
        fix_redundant_comparison(db, node)
    }

    fn fix_message(&self) -> Option<&'static str> {
        Some("Remove redundant comparison")
    }
}

pub struct ContradictoryComparison;

/// ## What it does
///
/// Checks for double comparisons that are contradictory. Those are comparisons that are always false.
///
/// ## Example
///
/// ```cairo
/// fn main() -> bool {
///     let x = 5_u32;
///     let y = 10_u32;
///     if x < y && x > y {
///         true
///     } else {
///         false
///     }
/// }
/// ```
///
/// Could be simplified to just:
///
/// ```cairo
/// fn main() -> bool {
///     let x = 5_u32;
///     let y = 10_u32;
///     false
/// }
/// ```
impl Lint for ContradictoryComparison {
    fn allowed_name(&self) -> &'static str {
        "contradictory_comparison"
    }

    fn diagnostic_message(&self) -> &'static str {
        "This double comparison is contradictory and always false."
    }

    fn kind(&self) -> CairoLintKind {
        CairoLintKind::DoubleComparison
    }

    fn has_fixer(&self) -> bool {
        true
    }

    fn fix<'db>(&self, db: &'db dyn Database, node: SyntaxNode<'db>) -> Option<InternalFix<'db>> {
        fix_contradictory_comparison(db, node)
    }

    fn fix_message(&self) -> Option<&'static str> {
        Some("Replace with 'false' since comparison is impossible")
    }
}

#[tracing::instrument(skip_all, level = "trace")]
pub fn check_double_comparison<'db>(
    db: &'db dyn Database,
    item: &ModuleItemId<'db>,
    diagnostics: &mut Vec<PluginDiagnostic<'db>>,
) {
    let function_bodies = get_all_function_bodies(db, item);
    for function_body in function_bodies {
        let logical_operator_exprs = get_all_logical_operator_expressions(function_body);
        let arenas = &function_body.arenas;
        for logical_operator_expr in logical_operator_exprs.iter() {
            check_single_double_comparison(db, logical_operator_expr, arenas, diagnostics);
        }
    }
}

fn check_single_double_comparison<'db>(
    db: &'db dyn Database,
    logical_operator_exprs: &ExprLogicalOperator<'db>,
    arenas: &Arenas<'db>,
    diagnostics: &mut Vec<PluginDiagnostic<'db>>,
) {
    let Expr::FunctionCall(lhs_comparison) = &arenas.exprs[logical_operator_exprs.lhs] else {
        return;
    };
    // If it's not 2 args it cannot be a regular comparison
    if lhs_comparison.args.len() != 2 {
        return;
    }

    let Expr::FunctionCall(rhs_comparison) = &arenas.exprs[logical_operator_exprs.rhs] else {
        return;
    };
    // If it's not 2 args it cannot be a regular comparison
    if rhs_comparison.args.len() != 2 {
        return;
    }
    // Get the full name of the function used (trait name)
    let (lhs_fn_trait_name, rhs_fn_trait_name) = (
        function_trait_name_from_fn_id(db, &lhs_comparison.function),
        function_trait_name_from_fn_id(db, &rhs_comparison.function),
    );

    // Check the impossible comparison
    if check_impossible_comparison(
        lhs_comparison,
        rhs_comparison,
        &lhs_fn_trait_name,
        &rhs_fn_trait_name,
        logical_operator_exprs,
        db,
        arenas,
    ) {
        diagnostics.push(PluginDiagnostic {
            message: ImpossibleComparison.diagnostic_message().to_string(),
            stable_ptr: logical_operator_exprs.stable_ptr.untyped(),
            severity: Severity::Warning,
            inner_span: None,
            error_code: None,
        })
    }

    // The comparison functions don't work with refs so should only be value
    let (llhs, rlhs) = match (&lhs_comparison.args[0], &lhs_comparison.args[1]) {
        (ExprFunctionCallArg::Value(l_expr_id), ExprFunctionCallArg::Value(r_expr_id)) => {
            (&arenas.exprs[*l_expr_id], &arenas.exprs[*r_expr_id])
        }
        _ => {
            return;
        }
    };
    let (lrhs, rrhs) = match (&rhs_comparison.args[0], &rhs_comparison.args[1]) {
        (ExprFunctionCallArg::Value(l_expr_id), ExprFunctionCallArg::Value(r_expr_id)) => {
            (&arenas.exprs[*l_expr_id], &arenas.exprs[*r_expr_id])
        }
        _ => return,
    };
    // Get all the operands (without trivia, so that surrounding whitespace doesn't matter)
    let llhs_var = expr_text(db, llhs);
    let rlhs_var = expr_text(db, rlhs);
    let lrhs_var = expr_text(db, lrhs);
    let rrhs_var = expr_text(db, rrhs);
    // Put them in a hashset to check equality without order
    let lhs: HashSet<_> = HashSet::from_iter([llhs_var, rlhs_var]);
    let rhs: HashSet<_> = HashSet::from_iter([lrhs_var, rrhs_var]);
    if lhs != rhs {
        return;
    }
    // If the operands of the right comparison are swapped (e.g. `x < y || y < x`), mirror its
    // operator so that both comparisons are read in the same direction.
    let rhs_fn_trait_name = if llhs_var != rlhs_var && llhs_var == rrhs_var {
        mirrored_comparison(&rhs_fn_trait_name)
    } else {
        &rhs_fn_trait_name
    };

    // TODO: support other expressions like tuples and literals
    let should_return = match (llhs, rlhs) {
        (Expr::Snapshot(llhs), Expr::Snapshot(rlhs)) => {
            matches!(arenas.exprs[llhs.inner], Expr::FunctionCall(_))
                || matches!(arenas.exprs[rlhs.inner], Expr::FunctionCall(_))
        }
        (Expr::Var(_), Expr::Var(_)) => false,
        (Expr::Snapshot(llhs), Expr::Var(_)) => {
            matches!(arenas.exprs[llhs.inner], Expr::FunctionCall(_))
        }
        (Expr::Var(_), Expr::Snapshot(rlhs)) => {
            matches!(arenas.exprs[rlhs.inner], Expr::FunctionCall(_))
        }
        _ => return,
    };
    if should_return {
        return;
    }

    if is_simplifiable_double_comparison(
        &lhs_fn_trait_name,
        rhs_fn_trait_name,
        &logical_operator_exprs.op,
    ) {
        diagnostics.push(PluginDiagnostic {
            message: SimplifiableComparison.diagnostic_message().to_string(),
            stable_ptr: logical_operator_exprs.stable_ptr.untyped(),
            severity: Severity::Warning,
            inner_span: None,
            error_code: None,
        });
    } else if is_redundant_double_comparison(
        &lhs_fn_trait_name,
        rhs_fn_trait_name,
        &logical_operator_exprs.op,
    ) {
        diagnostics.push(PluginDiagnostic {
            message: RedundantComparison.diagnostic_message().to_string(),
            stable_ptr: logical_operator_exprs.stable_ptr.untyped(),
            severity: Severity::Warning,
            inner_span: None,
            error_code: None,
        });
    } else if is_contradictory_double_comparison(
        &lhs_fn_trait_name,
        rhs_fn_trait_name,
        &logical_operator_exprs.op,
    ) {
        diagnostics.push(PluginDiagnostic {
            message: ContradictoryComparison.diagnostic_message().to_string(),
            stable_ptr: logical_operator_exprs.stable_ptr.untyped(),
            severity: Severity::Warning,
            inner_span: None,
            error_code: None,
        });
    }
}

fn check_impossible_comparison<'db>(
    lhs_comparison: &ExprFunctionCall<'db>,
    rhs_comparison: &ExprFunctionCall<'db>,
    lhs_op: &str,
    rhs_op: &str,
    logical_operator_exprs: &ExprLogicalOperator<'db>,
    db: &'db dyn Database,
    arenas: &Arenas<'db>,
) -> bool {
    let (lhs_var, lhs_literal, lhs_op) = match (&lhs_comparison.args[0], &lhs_comparison.args[1]) {
        (ExprFunctionCallArg::Value(l_expr_id), ExprFunctionCallArg::Value(r_expr_id)) => {
            match (&arenas.exprs[*l_expr_id], &arenas.exprs[*r_expr_id]) {
                (var @ Expr::Var(_), Expr::Literal(literal)) => (var, literal, lhs_op),
                // `literal < var` is the same as `var > literal`.
                (Expr::Literal(literal), var @ Expr::Var(_)) => {
                    (var, literal, mirrored_comparison(lhs_op))
                }
                _ => {
                    return false;
                }
            }
        }
        _ => {
            return false;
        }
    };
    let (rhs_var, rhs_literal, rhs_op) = match (&rhs_comparison.args[0], &rhs_comparison.args[1]) {
        (ExprFunctionCallArg::Value(l_expr_id), ExprFunctionCallArg::Value(r_expr_id)) => {
            match (&arenas.exprs[*l_expr_id], &arenas.exprs[*r_expr_id]) {
                (var @ Expr::Var(_), Expr::Literal(literal)) => (var, literal, rhs_op),
                // `literal < var` is the same as `var > literal`.
                (Expr::Literal(literal), var @ Expr::Var(_)) => {
                    (var, literal, mirrored_comparison(rhs_op))
                }
                _ => {
                    return false;
                }
            }
        }
        _ => {
            return false;
        }
    };

    if expr_text(db, lhs_var) != expr_text(db, rhs_var) {
        return false;
    }

    match (lhs_op, &logical_operator_exprs.op, rhs_op) {
        (GT, LogicalOperator::AndAnd, LT) => lhs_literal.value >= rhs_literal.value,
        (GT, LogicalOperator::AndAnd, LE) => lhs_literal.value >= rhs_literal.value,
        (GE, LogicalOperator::AndAnd, LT) => lhs_literal.value >= rhs_literal.value,
        (GE, LogicalOperator::AndAnd, LE) => lhs_literal.value > rhs_literal.value,
        (LT, LogicalOperator::AndAnd, GT) => lhs_literal.value <= rhs_literal.value,
        (LT, LogicalOperator::AndAnd, GE) => lhs_literal.value <= rhs_literal.value,
        (LE, LogicalOperator::AndAnd, GT) => lhs_literal.value <= rhs_literal.value,
        (LE, LogicalOperator::AndAnd, GE) => lhs_literal.value < rhs_literal.value,
        _ => false,
    }
}

/// Returns the source text of the expression, ignoring surrounding whitespace and comments.
fn expr_text<'db>(db: &'db dyn Database, expr: &Expr<'db>) -> SmolStrId<'db> {
    expr.stable_ptr()
        .lookup(db)
        .as_syntax_node()
        .get_text_without_trivia(db)
}

/// Returns the comparison that is equivalent to the given one with its operands swapped
/// (e.g. `a < b` is the same as `b > a`).
fn mirrored_comparison(op: &str) -> &str {
    match op {
        LT => GT,
        GT => LT,
        LE => GE,
        GE => LE,
        _ => op,
    }
}

fn is_simplifiable_double_comparison(
    lhs_op: &str,
    rhs_op: &str,
    middle_op: &LogicalOperator,
) -> bool {
    matches!(
        (lhs_op, middle_op, rhs_op),
        (LE, LogicalOperator::AndAnd, GE)
            | (GE, LogicalOperator::AndAnd, LE)
            | (LT, LogicalOperator::OrOr, EQ)
            | (EQ, LogicalOperator::OrOr, LT)
            | (GT, LogicalOperator::OrOr, EQ)
            | (EQ, LogicalOperator::OrOr, GT)
            // One comparison implies the other (e.g. `x > y` implies `x >= y`).
            | (GT, LogicalOperator::AndAnd, GE)
            | (GE, LogicalOperator::AndAnd, GT)
            | (LT, LogicalOperator::AndAnd, LE)
            | (LE, LogicalOperator::AndAnd, LT)
            | (GT, LogicalOperator::OrOr, GE)
            | (GE, LogicalOperator::OrOr, GT)
            | (LT, LogicalOperator::OrOr, LE)
            | (LE, LogicalOperator::OrOr, LT)
    )
}

fn is_redundant_double_comparison(lhs_op: &str, rhs_op: &str, middle_op: &LogicalOperator) -> bool {
    matches!(
        (lhs_op, middle_op, rhs_op),
        (LE, LogicalOperator::OrOr, GE)
            | (GE, LogicalOperator::OrOr, LE)
            | (LT, LogicalOperator::OrOr, GT)
            | (GT, LogicalOperator::OrOr, LT)
    )
}

fn is_contradictory_double_comparison(
    lhs_op: &str,
    rhs_op: &str,
    middle_op: &LogicalOperator,
) -> bool {
    matches!(
        (lhs_op, middle_op, rhs_op),
        (EQ, LogicalOperator::AndAnd, LT)
            | (LT, LogicalOperator::AndAnd, EQ)
            | (EQ, LogicalOperator::AndAnd, GT)
            | (GT, LogicalOperator::AndAnd, EQ)
            | (LT, LogicalOperator::AndAnd, GT)
            | (GT, LogicalOperator::AndAnd, LT)
            | (GT, LogicalOperator::AndAnd, LE)
            | (LE, LogicalOperator::AndAnd, GT)
            | (GE, LogicalOperator::AndAnd, LT)
            | (LT, LogicalOperator::AndAnd, GE)
    )
}

#[tracing::instrument(skip_all, level = "trace")]
pub fn fix_simplifiable_comparison<'db>(
    db: &'db dyn Database,
    node: SyntaxNode<'db>,
) -> Option<InternalFix<'db>> {
    let lhs_text = fix_double_comparison(db, node)?;

    Some(InternalFix {
        node,
        suggestion: lhs_text,
        description: SimplifiableComparison.fix_message().unwrap().to_string(),
        import_addition_paths: None,
    })
}

#[tracing::instrument(skip_all, level = "trace")]
pub fn fix_redundant_comparison<'db>(
    db: &'db dyn Database,
    node: SyntaxNode<'db>,
) -> Option<InternalFix<'db>> {
    let lhs_text = fix_double_comparison(db, node)?;

    Some(InternalFix {
        node,
        suggestion: lhs_text,
        description: RedundantComparison.fix_message().unwrap().to_string(),
        import_addition_paths: None,
    })
}

#[tracing::instrument(skip_all, level = "trace")]
pub fn fix_contradictory_comparison<'db>(
    db: &'db dyn Database,
    node: SyntaxNode<'db>,
) -> Option<InternalFix<'db>> {
    let lhs_text = fix_double_comparison(db, node)?;

    Some(InternalFix {
        node,
        suggestion: lhs_text,
        description: ContradictoryComparison.fix_message().unwrap().to_string(),
        import_addition_paths: None,
    })
}

/// Rewrites a double comparison. Ex: `a > b || a == b` to `a >= b`
pub fn fix_double_comparison<'db>(db: &'db dyn Database, node: SyntaxNode<'db>) -> Option<String> {
    let AstExpr::Binary(binary_op) = AstExpr::from_syntax_node(db, node) else {
        return None;
    };
    let (AstExpr::Binary(lhs), AstExpr::Binary(rhs)) = (binary_op.lhs(db), binary_op.rhs(db))
    else {
        return None;
    };
    let lhs_op = lhs.op(db);
    let operator_to_replace = operator_to_replace(&lhs_op)?;
    let lhs_op = comparison_trait_fn(&lhs_op)?;
    let mut rhs_op = comparison_trait_fn(&rhs.op(db))?;

    // Read both comparisons in the same direction (e.g. `a < b || b < a` is `a < b || a > b`).
    let operand_text = |expr: AstExpr<'db>| expr.as_syntax_node().get_text_without_trivia(db);
    let (llhs, rlhs) = (operand_text(lhs.lhs(db)), operand_text(lhs.rhs(db)));
    let (lrhs, rrhs) = (operand_text(rhs.lhs(db)), operand_text(rhs.rhs(db)));
    if llhs != rlhs && llhs == rrhs && rlhs == lrhs {
        rhs_op = mirrored_comparison(rhs_op);
    }

    let simplified_op = determine_simplified_operator(lhs_op, &binary_op.op(db), rhs_op)?;
    Some(
        lhs.as_syntax_node()
            .get_text(db)
            .replace(operator_to_replace, simplified_op),
    )
}

fn operator_to_replace(lhs_op: &BinaryOperator) -> Option<&'static str> {
    match lhs_op {
        BinaryOperator::EqEq(_) => Some("=="),
        BinaryOperator::GT(_) => Some(">"),
        BinaryOperator::LT(_) => Some("<"),
        BinaryOperator::GE(_) => Some(">="),
        BinaryOperator::LE(_) => Some("<="),
        _ => None,
    }
}

/// Maps a comparison operator to the path of the corelib trait function it calls.
fn comparison_trait_fn(op: &BinaryOperator) -> Option<&'static str> {
    match op {
        BinaryOperator::EqEq(_) => Some(EQ),
        BinaryOperator::GT(_) => Some(GT),
        BinaryOperator::LT(_) => Some(LT),
        BinaryOperator::GE(_) => Some(GE),
        BinaryOperator::LE(_) => Some(LE),
        _ => None,
    }
}

fn determine_simplified_operator(
    lhs_op: &str,
    middle_op: &BinaryOperator,
    rhs_op: &str,
) -> Option<&'static str> {
    match (lhs_op, middle_op, rhs_op) {
        (LE, BinaryOperator::AndAnd(_), GE) | (GE, BinaryOperator::AndAnd(_), LE) => Some("=="),

        (LT, BinaryOperator::OrOr(_), EQ) | (EQ, BinaryOperator::OrOr(_), LT) => Some("<="),

        (GT, BinaryOperator::OrOr(_), EQ) | (EQ, BinaryOperator::OrOr(_), GT) => Some(">="),

        (LT, BinaryOperator::OrOr(_), GT) | (GT, BinaryOperator::OrOr(_), LT) => Some("!="),

        // When one comparison implies the other, `&&` keeps the stricter one...
        (GT, BinaryOperator::AndAnd(_), GE) | (GE, BinaryOperator::AndAnd(_), GT) => Some(">"),

        (LT, BinaryOperator::AndAnd(_), LE) | (LE, BinaryOperator::AndAnd(_), LT) => Some("<"),

        // ...and `||` keeps the looser one.
        (GT, BinaryOperator::OrOr(_), GE) | (GE, BinaryOperator::OrOr(_), GT) => Some(">="),

        (LT, BinaryOperator::OrOr(_), LE) | (LE, BinaryOperator::OrOr(_), LT) => Some("<="),

        _ => None,
    }
}
