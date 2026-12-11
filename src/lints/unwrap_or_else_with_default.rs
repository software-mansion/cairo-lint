use cairo_lang_defs::ids::{ModuleItemId, NamedLanguageElementId};
use cairo_lang_defs::plugin::PluginDiagnostic;
use cairo_lang_diagnostics::Severity;
use cairo_lang_semantic::items::functions::GenericFunctionId;
use cairo_lang_semantic::items::imp::ImplSemantic;
use cairo_lang_semantic::{Arenas, Expr, ExprFunctionCall, ExprFunctionCallArg, ExprId};
use cairo_lang_syntax::node::{SyntaxNode, TypedStablePtr, TypedSyntaxNode, ast};
use salsa::Database;

use crate::LinterGroup;
use crate::context::{CairoLintKind, Lint};
use crate::fixer::InternalFix;
use crate::queries::{get_all_function_bodies, get_all_function_calls};

pub struct UnwrapOrElseWithDefault;

/// ## What it does
///
/// Finds calls of `Option::unwrap_or_else` or `Result::unwrap_or_else` whose closure
/// only returns `Default::default()`. Such calls can be replaced with `unwrap_or_default()`.
///
/// ## Example
///
/// ```cairo
/// let x: Option<u128> = Option::None;
/// let y = x.unwrap_or_else(|| Default::default());
/// ```
///
/// Can be simplified to:
///
/// ```cairo
/// let x: Option<u128> = Option::None;
/// let y = x.unwrap_or_default();
/// ```
impl Lint for UnwrapOrElseWithDefault {
    fn allowed_name(&self) -> &'static str {
        "unwrap_or_else_with_default"
    }

    fn diagnostic_message(&self) -> &'static str {
        "`unwrap_or_else` with a closure returning `Default::default()` detected. Consider using `unwrap_or_default()` instead."
    }

    fn kind(&self) -> CairoLintKind {
        CairoLintKind::UnwrapOrElseWithDefault
    }

    fn has_fixer(&self) -> bool {
        true
    }

    fn fix<'db>(&self, db: &'db dyn Database, node: SyntaxNode<'db>) -> Option<InternalFix<'db>> {
        fix_unwrap_or_else_with_default(db, node)
    }

    fn fix_message(&self) -> Option<&'static str> {
        Some("Use `unwrap_or_default()` instead of `unwrap_or_else()`")
    }
}

#[tracing::instrument(skip_all, level = "trace")]
pub fn check_unwrap_or_else_with_default<'db>(
    db: &'db dyn Database,
    item: &ModuleItemId<'db>,
    diagnostics: &mut Vec<PluginDiagnostic<'db>>,
) {
    for function_body in get_all_function_bodies(db, item) {
        let arenas = &function_body.arenas;

        for function_call in get_all_function_calls(function_body) {
            if !is_unwrap_or_else_call(db, &function_call) {
                continue;
            }

            let Some(ExprFunctionCallArg::Value(closure_expr_id)) = function_call.args.get(1)
            else {
                continue;
            };

            let Expr::ExprClosure(closure) = &arenas.exprs[*closure_expr_id] else {
                continue;
            };

            if returns_only_default(db, closure.body, arenas) {
                diagnostics.push(PluginDiagnostic {
                    stable_ptr: function_call.stable_ptr.untyped(),
                    message: UnwrapOrElseWithDefault.diagnostic_message().to_owned(),
                    severity: Severity::Warning,
                    inner_span: None,
                    error_code: None,
                });
            }
        }
    }
}

/// Checks if the call is `OptionTrait::unwrap_or_else` or `ResultTrait::unwrap_or_else`.
fn is_unwrap_or_else_call<'db>(
    db: &'db dyn Database,
    function_call: &ExprFunctionCall<'db>,
) -> bool {
    let GenericFunctionId::Impl(impl_function) =
        function_call.function.get_concrete(db).generic_function
    else {
        return false;
    };

    if impl_function.function.name(db).long(db) != "unwrap_or_else" {
        return false;
    }

    let Ok(concrete_trait) = db.impl_concrete_trait(impl_function.impl_id) else {
        return false;
    };

    let corelib_context = db.corelib_context();
    let trait_id = concrete_trait.trait_id(db);
    trait_id == corelib_context.get_option_trait(db)
        || trait_id == corelib_context.get_result_trait(db)
}

/// Checks if the closure body is exactly a call to `Default::default()`,
/// optionally wrapped in a block without statements, e.g. `{ Default::default() }`.
fn returns_only_default<'db>(db: &'db dyn Database, body: ExprId, arenas: &Arenas<'db>) -> bool {
    match &arenas.exprs[body] {
        Expr::FunctionCall(function_call) => is_default_call(db, function_call),
        Expr::Block(block) if block.statements.is_empty() => block
            .tail
            .is_some_and(|tail| returns_only_default(db, tail, arenas)),
        _ => false,
    }
}

/// Checks if the call resolves to `core::traits::Default::default`,
/// no matter how it is spelled (`Default::default()`, `Default::<T>::default()`, etc.).
fn is_default_call<'db>(db: &'db dyn Database, function_call: &ExprFunctionCall<'db>) -> bool {
    let GenericFunctionId::Impl(impl_function) =
        function_call.function.get_concrete(db).generic_function
    else {
        return false;
    };

    impl_function.function == db.corelib_context().get_default_trait_function_id()
}

#[tracing::instrument(skip_all, level = "trace")]
fn fix_unwrap_or_else_with_default<'db>(
    db: &'db dyn Database,
    node: SyntaxNode<'db>,
) -> Option<InternalFix<'db>> {
    let suggestion = match ast::Expr::cast(db, node)? {
        // Method call syntax, e.g. `x.unwrap_or_else(|| Default::default())`.
        ast::Expr::Binary(method_call) => {
            let ast::Expr::FunctionCall(_) = method_call.rhs(db) else {
                return None;
            };

            format!(
                "{}{}unwrap_or_default()",
                method_call.lhs(db).as_syntax_node().get_text(db),
                method_call.op(db).as_syntax_node().get_text(db),
            )
        }

        // Function call syntax, e.g. `OptionTrait::unwrap_or_else(x, || Default::default())`.
        ast::Expr::FunctionCall(function_call) => {
            let path = function_call.path(db);
            let path_text = path.as_syntax_node().get_text_without_trivia(db);
            let path_text = path_text.to_string(db);

            let ast::PathSegment::Simple(last_segment) = path.segments(db).elements(db).last()?
            else {
                return None;
            };
            let last_segment_text = last_segment.as_syntax_node().get_text_without_trivia(db);
            let path_prefix = path_text.strip_suffix(last_segment_text.to_string(db).as_str())?;

            let receiver = function_call
                .arguments(db)
                .arguments(db)
                .elements(db)
                .next()?;

            format!(
                "{path_prefix}unwrap_or_default({})",
                receiver
                    .as_syntax_node()
                    .get_text_without_trivia(db)
                    .to_string(db)
            )
        }

        _ => return None,
    };

    Some(InternalFix {
        node,
        suggestion,
        description: UnwrapOrElseWithDefault.fix_message().unwrap().to_string(),
        import_addition_paths: None,
    })
}
