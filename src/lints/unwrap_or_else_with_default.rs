use cairo_lang_defs::ids::{
    FunctionWithBodyId, ImplItemId, LookupItemId, ModuleItemId, NamedLanguageElementId, TraitItemId,
};
use cairo_lang_defs::plugin::PluginDiagnostic;
use cairo_lang_diagnostics::Severity;
use cairo_lang_filesystem::span::TextSpan;
use cairo_lang_semantic::db::SemanticGroup;
use cairo_lang_semantic::items::functions::GenericFunctionId;
use cairo_lang_semantic::items::imp::ImplSemantic;
use cairo_lang_semantic::resolve::ResolvedConcreteItem;
use cairo_lang_semantic::{Arenas, Expr, ExprFunctionCall, ExprFunctionCallArg, ExprId};
use cairo_lang_syntax::node::helpers::PathSegmentEx;
use cairo_lang_syntax::node::kind::SyntaxKind;
use cairo_lang_syntax::node::{SyntaxNode, TypedStablePtr, TypedSyntaxNode, ast};
use salsa::Database;

use crate::LinterGroup;
use crate::context::{CairoLintKind, Lint};
use crate::fixer::InternalFix;
use crate::queries::{get_all_function_bodies_with_ids, get_all_function_calls};

pub struct UnwrapOrElseWithDefault;

/// ## What it does
///
/// Finds calls of `Option::unwrap_or_else` or `Result::unwrap_or_else` whose closure
/// only returns `Default::default()`. Such calls can be replaced with `unwrap_or_default()`.
///
/// Only calls written through the `Default` trait are matched. A call through a named impl,
/// like `MyImpl::default()`, is left alone, as `unwrap_or_default()` could pick a different impl.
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
    for (function_id, function_body) in get_all_function_bodies_with_ids(db, item) {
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

            if returns_only_default(db, function_id, closure.body, arenas) {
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
fn returns_only_default<'db>(
    db: &'db dyn Database,
    function_id: FunctionWithBodyId<'db>,
    body: ExprId,
    arenas: &Arenas<'db>,
) -> bool {
    match &arenas.exprs[body] {
        Expr::FunctionCall(function_call) => is_default_call(db, function_id, function_call),
        Expr::Block(block) if block.statements.is_empty() => block
            .tail
            .is_some_and(|tail| returns_only_default(db, function_id, tail, arenas)),
        _ => false,
    }
}

/// Checks if the call resolves to `core::traits::Default::default` and is written through the
/// `Default` trait, e.g. `Default::default()`, `Default::<T>::default()` or
/// `core::traits::Default::default()`.
///
/// A call through a named impl, like `MyImpl::default()`, resolves to the same trait function,
/// but `unwrap_or_default()` would use the impl picked by inference instead, so it is not matched.
fn is_default_call<'db>(
    db: &'db dyn Database,
    function_id: FunctionWithBodyId<'db>,
    function_call: &ExprFunctionCall<'db>,
) -> bool {
    let GenericFunctionId::Impl(impl_function) =
        function_call.function.get_concrete(db).generic_function
    else {
        return false;
    };

    let default_function = db.corelib_context().get_default_trait_function_id();
    if impl_function.function != default_function {
        return false;
    }

    let ast::Expr::FunctionCall(call_syntax) = function_call.stable_ptr.lookup(db) else {
        return false;
    };
    let segments: Vec<_> = call_syntax.path(db).segments(db).elements(db).collect();
    let [.., trait_segment, _] = segments.as_slice() else {
        return false;
    };

    let lookup_item_id = match function_id {
        FunctionWithBodyId::Free(id) => LookupItemId::ModuleItem(ModuleItemId::FreeFunction(id)),
        FunctionWithBodyId::Impl(id) => LookupItemId::ImplItem(ImplItemId::Function(id)),
        FunctionWithBodyId::Trait(id) => LookupItemId::TraitItem(TraitItemId::Function(id)),
    };
    let trait_identifier = trait_segment.identifier_ast(db).stable_ptr(db);

    matches!(
        db.lookup_resolved_concrete_item_by_ptr(lookup_item_id, trait_identifier),
        Some(ResolvedConcreteItem::Trait(concrete_trait))
            if concrete_trait.trait_id(db) == default_function.trait_id(db)
    )
}

#[tracing::instrument(skip_all, level = "trace")]
fn fix_unwrap_or_else_with_default<'db>(
    db: &'db dyn Database,
    node: SyntaxNode<'db>,
) -> Option<InternalFix<'db>> {
    let node_span = node.span(db);
    let code_span = node.span_without_trivia(db);
    let text_of = |span: TextSpan| node.get_text_of_span(db, span);

    // Spans of the code reused in the replacement. Comments inside them are kept.
    let (replacement, kept) = match ast::Expr::cast(db, node)? {
        // Method call syntax, e.g. `x.unwrap_or_else(|| Default::default())`.
        ast::Expr::Binary(method_call) => {
            let ast::Expr::FunctionCall(_) = method_call.rhs(db) else {
                return None;
            };

            // The receiver and the `.` operator, with any comments between them.
            let receiver_span = TextSpan::new(
                code_span.start,
                method_call.op(db).as_syntax_node().span(db).end,
            );

            (
                format!("{}unwrap_or_default()", text_of(receiver_span)),
                vec![receiver_span],
            )
        }

        // Function call syntax, e.g. `OptionTrait::unwrap_or_else(x, || Default::default())`.
        ast::Expr::FunctionCall(function_call) => {
            let last_segment = function_call.path(db).segments(db).elements(db).last()?;
            let path_prefix_span = TextSpan::new(
                code_span.start,
                last_segment.as_syntax_node().span_without_trivia(db).start,
            );

            let receiver_span = function_call
                .arguments(db)
                .arguments(db)
                .elements(db)
                .next()?
                .as_syntax_node()
                .span_without_trivia(db);

            (
                format!(
                    "{}unwrap_or_default({})",
                    text_of(path_prefix_span),
                    text_of(receiver_span)
                ),
                vec![path_prefix_span, receiver_span],
            )
        }

        _ => return None,
    };

    // A comment in the removed closure has no place to go, so leave the code as it is.
    if has_comments_outside(db, node, code_span, &kept) {
        return None;
    }

    // Keep the comments and whitespace around the call as they were.
    let leading_trivia = text_of(TextSpan::new(node_span.start, code_span.start));
    let trailing_trivia = text_of(TextSpan::new(code_span.end, node_span.end));

    Some(InternalFix {
        node,
        suggestion: format!("{leading_trivia}{replacement}{trailing_trivia}"),
        description: UnwrapOrElseWithDefault.fix_message().unwrap().to_string(),
        import_addition_paths: None,
    })
}

/// Checks if `node` has a comment within `span` that is not inside any of the `kept` spans.
fn has_comments_outside<'db>(
    db: &'db dyn Database,
    node: SyntaxNode<'db>,
    span: TextSpan,
    kept: &[TextSpan],
) -> bool {
    node.descendants(db).any(|descendant| {
        let descendant_span = descendant.span(db);
        matches!(
            descendant.kind(db),
            SyntaxKind::TokenSingleLineComment
                | SyntaxKind::TokenSingleLineDocComment
                | SyntaxKind::TokenSingleLineInnerComment
        ) && span.contains(descendant_span)
            && !kept.iter().any(|kept| kept.contains(descendant_span))
    })
}
