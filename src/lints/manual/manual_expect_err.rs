use cairo_lang_defs::ids::ModuleItemId;
use cairo_lang_defs::plugin::PluginDiagnostic;
use cairo_lang_diagnostics::Severity;
use cairo_lang_syntax::node::{
    SyntaxNode, TypedStablePtr, TypedSyntaxNode,
    ast::{ExprIf, ExprMatch},
    kind::SyntaxKind,
};

use crate::{
    context::CairoLintKind,
    fixer::InternalFix,
    lints::manual::helpers::{
        MatchOnOption, MatchOnResult, extract_err, fix_unless_comments_lost, matched_expr_code_span,
    },
    queries::{get_all_function_bodies, get_all_if_expressions, get_all_match_expressions},
};
use crate::{
    context::Lint,
    lints::manual::{
        ManualLint, check_manual, check_manual_if, helpers::expr_if_get_var_name_and_err,
    },
};
use salsa::Database;

pub struct ManualExpectErr;

/// ## What it does
///
/// Checks for manual implementation of `expect_err` method in match and if expressions.
///
/// ## Example
///
/// ```cairo
/// fn main() {
///     let foo: Result<i32> = Result::Err('err');
///     let err = 'this is an err';
///     let _foo = match foo {
///         Result::Ok(_) => core::panic_with_felt252(err),
///         Result::Err(x) => x,
///     };
/// }
/// ```
///
/// Can be rewritten as:
///
/// ```cairo
/// fn main() {
///     let foo: Result<i32> = Result::Err('err');
///     let err = 'this is an err';
///     let _foo = foo.expect_err(err);
/// }
/// ```
impl Lint for ManualExpectErr {
    fn allowed_name(&self) -> &'static str {
        "manual_expect_err"
    }

    fn diagnostic_message(&self) -> &'static str {
        "Manual match for `expect_err` detected. Consider using `expect_err()` instead"
    }

    fn kind(&self) -> CairoLintKind {
        CairoLintKind::ManualExpectErr
    }

    fn has_fixer(&self) -> bool {
        true
    }

    fn fix<'db>(&self, db: &'db dyn Database, node: SyntaxNode<'db>) -> Option<InternalFix<'db>> {
        fix_manual_expect_err(db, node)
    }

    fn fix_message(&self) -> Option<&'static str> {
        Some("Replace manual `expect_err` with `expect_err()` method")
    }
}

#[tracing::instrument(skip_all, level = "trace")]
pub fn check_manual_expect_err<'db>(
    db: &'db dyn Database,
    item: &ModuleItemId<'db>,
    diagnostics: &mut Vec<PluginDiagnostic<'db>>,
) {
    let function_bodies = get_all_function_bodies(db, item);
    for function_body in function_bodies.iter() {
        let if_exprs = get_all_if_expressions(function_body);
        let match_exprs = get_all_match_expressions(function_body);
        let arenas = &function_body.arenas;
        for match_expr in match_exprs.iter() {
            if check_manual(db, match_expr, arenas, ManualLint::ManualExpectErr) {
                diagnostics.push(PluginDiagnostic {
                    stable_ptr: match_expr.stable_ptr.untyped(),
                    message: ManualExpectErr.diagnostic_message().to_owned(),
                    severity: Severity::Warning,
                    error_code: None,
                    inner_span: None,
                });
            }
        }
        for if_expr in if_exprs.iter() {
            if check_manual_if(db, if_expr, arenas, ManualLint::ManualExpectErr) {
                diagnostics.push(PluginDiagnostic {
                    stable_ptr: if_expr.stable_ptr.untyped(),
                    message: ManualExpectErr.diagnostic_message().to_owned(),
                    severity: Severity::Warning,
                    error_code: None,
                    inner_span: None,
                });
            }
        }
    }
}

/// Rewrites a manual implementation of expect err
#[tracing::instrument(skip_all, level = "trace")]
pub fn fix_manual_expect_err<'db>(
    db: &'db dyn Database,
    node: SyntaxNode<'db>,
) -> Option<InternalFix<'db>> {
    let fix = match node.kind(db) {
        SyntaxKind::ExprMatch => {
            let expr_match = ExprMatch::from_syntax_node(db, node);
            let target_expr = expr_match.expr(db).as_syntax_node().get_text(db).trim_end();

            let arm = MatchOnOption::try_new(db, &expr_match)
                .map(|match_on_option| match_on_option.some_arm)
                .or_else(|| {
                    MatchOnResult::try_new(db, &expr_match)
                        .map(|match_on_result| match_on_result.ok_arm)
                })
                .expect("Expected a match expression on either Option or Result");

            let err = extract_err(db, &arm);
            format!("{target_expr}.expect_err({err})")
        }
        SyntaxKind::ExprIf => {
            let expr_if = ExprIf::from_syntax_node(db, node);

            let (option_var_name, err) = expr_if_get_var_name_and_err(expr_if, db);

            format!("{}.expect_err({err})", option_var_name.trim_end())
        }
        _ => panic!("SyntaxKind should be either ExprIf or ExprMatch"),
    };
    fix_unless_comments_lost(
        db,
        node,
        &fix,
        &[matched_expr_code_span(db, node)],
        ManualExpectErr.fix_message().unwrap().to_string(),
    )
}
